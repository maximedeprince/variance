//! Main menu bar: File, Edit, View, Sheet, Analysis, Format (according to the sheet),
//! Objects, Tools, Help.

pub(crate) mod widgets;

use crate::app::{App, SplitMode};
use crate::commands::Cmd;
use crate::dialogs::{CharSet, Guide};
use crate::icons::{self, Icon};
use crate::objects::{AlignKind, ObjectOp};
use eframe::egui;
use variance_engine::analysis::{Family, find, registry};
use variance_engine::core::SheetKind;
use variance_engine::core::graph::GraphKind;
use variance_engine::core::style::{Color, Highlight, builtin_schemes};
use variance_engine::render::Tag;
use widgets::{
    Leading, check, empty_hint, graph_item, item, item_if, palette_item, plain, plain_if, sep,
    submenu, swatch_item, top_menu,
};

/// Renders the sheet color-tag submenu for either the selected sheet(s) or the whole family.
fn color_tag_menu(ui: &mut egui::Ui, app: &mut App, linked: bool) {
    for h in Highlight::SHEET {
        let cmd = if linked { Cmd::TagLinkedSheets(h) } else { Cmd::Highlight(h) };
        swatch_item(ui, app, h.color(), h.label(), cmd);
    }
}

/// Renders the color palette submenu listing custom project schemes and built-in schemes.
fn palette_menu(ui: &mut egui::Ui, app: &mut App) {
    let custom: Vec<(String, Vec<Color>)> = app
        .session
        .project
        .color_schemes
        .iter()
        .map(|s| (s.name.clone(), s.colors.clone()))
        .collect();
    if !custom.is_empty() {
        submenu(ui, true, Leading::Icon(Icon::Palette), "My Palettes", |ui| {
            for (name, colors) in custom {
                palette_item(ui, app, &colors, &name, Cmd::ColorScheme(name.clone()));
            }
        });
        sep(ui);
    }
    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            for s in builtin_schemes() {
                palette_item(ui, app, &s.colors, &s.name, Cmd::ColorScheme(s.name.clone()));
            }
        });
    });
}

/// Icon representing an analysis [`Family`] in the Analysis menu.
pub(crate) fn family_icon(fam: Family) -> Icon {
    match fam {
        Family::DataProcessing => Icon::Sort,
        Family::Exploration => Icon::BoxPlot,
        Family::Regression => Icon::FitCurve,
        Family::GroupComparison => Icon::Anova,
        Family::AgreementDiagnostics => Icon::LinearFit,
        Family::Survival => Icon::Survival,
        Family::Clustering => Icon::Points,
        Family::Simulation => Icon::Dice,
    }
}

/// Active-sheet capabilities queried while building the menu bar.
#[derive(Clone, Copy)]
struct MenuContext {
    /// Kind of the active sheet, if any.
    kind: Option<SheetKind>,
    /// Whether at least one annotation or layout item is selected.
    objects: bool,
}

impl MenuContext {
    /// Returns whether any sheet is open.
    fn has_sheet(self) -> bool {
        self.kind.is_some()
    }

    /// Returns whether the active sheet is a data table.
    fn is_table(self) -> bool {
        self.kind == Some(SheetKind::Data)
    }

    /// Returns whether the active sheet is a graph.
    fn is_graph(self) -> bool {
        self.kind == Some(SheetKind::Graph)
    }

    /// Returns whether the active sheet is a page layout.
    fn is_layout(self) -> bool {
        self.kind == Some(SheetKind::Layout)
    }

    /// Returns whether the active sheet is a results sheet.
    fn is_results(self) -> bool {
        self.kind == Some(SheetKind::Results)
    }

    /// Returns whether the active sheet is an info/notes sheet.
    fn is_notes(self) -> bool {
        self.kind == Some(SheetKind::Info)
    }

    /// Returns whether the active sheet is a drawing canvas (graph or layout).
    fn canvas(self) -> bool {
        self.is_graph() || self.is_layout()
    }
}

/// Draws the menu bar.
pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let selection = crate::objects::selection(app);
    let ctx = MenuContext {
        kind: app.current().map(|(_, k)| k),
        objects: selection.iter().any(|t| matches!(t, Tag::Annotation(_) | Tag::LayoutItem(_))),
    };
    egui::MenuBar::new().style(widgets::bar_style).ui(ui, |ui| {
        file_menu(ui, app, ctx.has_sheet());
        edit_menu(ui, app, ctx);
        view_menu(ui, app, ctx.canvas());
        sheet_menu(ui, app, ctx.has_sheet(), ctx.is_table() || ctx.is_results() || ctx.is_graph());
        analysis_menu(ui, app, ctx.is_results() || ctx.is_graph());
        format_menu(ui, app, ctx.kind);
        objects_menu(ui, app, ctx);
        tools_menu(ui, app);
        help_menu(ui, app);
    });
}

/// Renders the File top-level menu (project I/O, import/export, print, Office, mail, quit).
fn file_menu(ui: &mut egui::Ui, app: &mut App, has_sheet: bool) {
    top_menu(ui, "File", |ui| {
        item(ui, app, Icon::NewFile, "New Project", "Ctrl+N", Cmd::NewProject);
        item(ui, app, Icon::DataSheet, "New Table…", "", Cmd::NewTableDialog);
        sep(ui);
        item(ui, app, Icon::Open, "Open…", "Ctrl+O", Cmd::Open);
        let recent = app.session.prefs.recent_files.clone();
        submenu(ui, true, Leading::Icon(Icon::Recent), "Recent Files", |ui| {
            if recent.is_empty() {
                empty_hint(ui, "(none)");
            }
            for f in recent {
                let path = f.clone().into();
                item(ui, app, Icon::File, &f, "", Cmd::OpenPath(path));
            }
        });
        item(ui, app, Icon::NewSheet, "Add Sheets from a File…", "", Cmd::Merge);
        sep(ui);
        item(ui, app, Icon::Save, "Save", "Ctrl+S", Cmd::Save);
        item(ui, app, Icon::SaveAs, "Save As…", "Ctrl+Shift+S", Cmd::SaveAs);
        file_save_other_submenu(ui, app, has_sheet);
        sep(ui);
        item(ui, app, Icon::Import, "Import Data…", "", Cmd::Import);
        file_export_submenu(ui, app, has_sheet);
        submenu(ui, true, Leading::Icon(Icon::Mail), "Email", |ui| {
            item(ui, app, Icon::Mail, "Project", "", Cmd::MailProject);
            item_if(
                ui,
                app,
                has_sheet,
                Icon::LinkedSheets,
                "Linked Sheets",
                "",
                Cmd::MailLinkedSheets,
            );
            item_if(ui, app, has_sheet, Icon::Export, "Current Sheet", "", Cmd::MailSheet);
        });
        sep(ui);
        item_if(ui, app, has_sheet, Icon::Print, "Print…", "Ctrl+P", Cmd::Print);
        item(ui, app, Icon::Export, "Print to PDF…", "", Cmd::PrintToPdf);
        item(ui, app, Icon::PageSetup, "Printer…", "", Cmd::PrinterSetup);
        sep(ui);
        item(ui, app, Icon::Close, "Close", "Ctrl+W", Cmd::CloseProject);
        plain(ui, app, "Close All", "", Cmd::CloseAll);
        item(ui, app, Icon::Quit, "Quit", "Ctrl+Q", Cmd::Quit);
    });
}

/// Renders the File → Save Other submenu.
fn file_save_other_submenu(ui: &mut egui::Ui, app: &mut App, has_sheet: bool) {
    submenu(ui, true, Leading::Icon(Icon::Duplicate), "Save Other", |ui| {
        item(ui, app, Icon::Duplicate, "Copy of the Project…", "", Cmd::SaveCopy);
        item(ui, app, Icon::SaveAs, "As a Template…", "", Cmd::SaveTemplate);
        item(ui, app, Icon::Demo, "As an Example…", "", Cmd::SaveExample);
        item_if(
            ui,
            app,
            has_sheet,
            Icon::LinkedSheets,
            "Linked Sheets as a Project…",
            "",
            Cmd::SaveLinkedSheets,
        );
        item_if(
            ui,
            app,
            has_sheet,
            Icon::RepeatOnTable,
            "Linked Sheets as a Method…",
            "",
            Cmd::SaveLinkedSheetsMethod,
        );
        sep(ui);
        item(ui, app, Icon::Text, "Rename File…", "", Cmd::RenameFile);
    });
}

/// Renders the File → Export submenu.
fn file_export_submenu(ui: &mut egui::Ui, app: &mut App, has_sheet: bool) {
    submenu(ui, true, Leading::Icon(Icon::Export), "Export", |ui| {
        item_if(ui, app, has_sheet, Icon::Export, "This Sheet…", "Ctrl+Shift+E", Cmd::Export);
        item(ui, app, Icon::GraphSheet, "All Graphs…", "", Cmd::ExportAllGraphs);
        item(ui, app, Icon::LayoutSheet, "All Layouts…", "", Cmd::ExportAllLayouts);
        sep(ui);
        item_if(
            ui,
            app,
            has_sheet,
            Icon::PowerPoint,
            "To PowerPoint",
            "Ctrl+Shift+P",
            Cmd::SendToPowerPoint,
        );
        item_if(ui, app, has_sheet, Icon::Word, "To Word", "Ctrl+Shift+W", Cmd::SendToWord);
    });
}

/// Draws the Edit menu.
fn edit_menu(ui: &mut egui::Ui, app: &mut App, ctx: MenuContext) {
    let (is_table, is_results, is_notes, canvas, objects) =
        (ctx.is_table(), ctx.is_results(), ctx.is_notes(), ctx.canvas(), ctx.objects);
    top_menu(ui, "Edit", |ui| {
        let ul =
            app.session.undo.undo_label().map_or_else(|| "Undo".into(), |l| format!("Undo {l}"));
        let rl =
            app.session.undo.redo_label().map_or_else(|| "Redo".into(), |l| format!("Redo {l}"));
        item_if(ui, app, app.session.undo.can_undo(), Icon::Undo, &ul, "Ctrl+Z", Cmd::Undo);
        item_if(ui, app, app.session.undo.can_redo(), Icon::Redo, &rl, "Ctrl+Y", Cmd::Redo);
        sep(ui);
        item_if(ui, app, is_table || objects || is_notes, Icon::Cut, "Cut", "Ctrl+X", Cmd::Cut);
        item_if(
            ui,
            app,
            is_table || is_results || canvas || is_notes,
            Icon::Copy,
            "Copy",
            "Ctrl+C",
            Cmd::Copy,
        );
        item_if(
            ui,
            app,
            is_table || canvas || is_notes,
            Icon::Paste,
            "Paste",
            "Ctrl+V",
            Cmd::Paste,
        );
        item_if(
            ui,
            app,
            is_table || is_notes,
            Icon::PasteSpecial,
            "Paste Transposed",
            "",
            Cmd::PasteTranspose,
        );
        item_if(
            ui,
            app,
            is_table,
            Icon::PasteSpecial,
            "Paste Special…",
            "Ctrl+Shift+V",
            Cmd::PasteSpecial,
        );
        sep(ui);
        submenu(ui, true, Leading::Icon(Icon::Table), "Select", |ui| {
            plain(ui, app, "All", "Ctrl+A", Cmd::SelectAll);
            plain_if(ui, app, is_table, "Column", "Ctrl+Space", Cmd::SelectColumn);
            plain_if(ui, app, is_table, "Row", "Shift+Space", Cmd::SelectRow);
        });
        item(ui, app, Icon::Find, "Find…", "Ctrl+F", Cmd::Find);
        sep(ui);
        item_if(
            ui,
            app,
            is_table || is_results,
            Icon::Exclude,
            "Exclude or Include Values",
            "Ctrl+Shift+D",
            Cmd::ExcludeValues,
        );
        item_if(ui, app, is_table, Icon::Delete, "Clear", "Del", Cmd::ClearCells);
        submenu(ui, is_table, Leading::Icon(Icon::Sort), "Rows and Columns", |ui| {
            item(ui, app, Icon::NewSheet, "Insert Rows or Columns…", "", Cmd::InsertDialog);
            item(ui, app, Icon::Delete, "Delete Rows or Columns…", "", Cmd::DeleteDialog);
            item(ui, app, Icon::NumberFormat, "Fill with a Series…", "", Cmd::CreateSeries);
            sep(ui);
            item(ui, app, Icon::Sort, "Sort by X", "", Cmd::SortByX);
            item(ui, app, Icon::Sort, "Sort by Row Label", "", Cmd::SortByRowTitle);
            plain(ui, app, "Reverse Rows", "", Cmd::ReverseRows);
            sep(ui);
            item(ui, app, Icon::Text, "Column Names…", "", Cmd::ColumnTitlesDialog);
            item(ui, app, Icon::NewSheet, "Add a Subcolumn", "", Cmd::OneMoreSubcolumn);
            item(ui, app, Icon::Delete, "Remove Data Set", "", Cmd::DeleteDataSet);
        });
    });
}

/// Renders the View top-level menu (theme, zoom, panels, split mode, gallery, navigation).
fn view_menu(ui: &mut egui::Ui, app: &mut App, canvas: bool) {
    top_menu(ui, "View", |ui| {
        let theme_icon = if ui.visuals().dark_mode { Icon::Moon } else { Icon::Sun };
        submenu(ui, true, Leading::Icon(theme_icon), "Theme", |ui| {
            use variance_engine::core::prefs::Theme;
            let current = app.session.prefs.theme;
            for (label, t) in
                [("Light", Theme::Light), ("Dark", Theme::Dark), ("Same as System", Theme::System)]
            {
                check(ui, app, current == t, label, "", Cmd::SetTheme(t));
            }
        });
        submenu(ui, true, Leading::Icon(Icon::Text), "Language", |ui| {
            use variance_engine::core::prefs::Language;
            let current = app.session.prefs.language;
            for (label, lang) in [
                ("System (auto)", Language::System),
                ("English", Language::English),
                ("Français", Language::French),
            ] {
                check(ui, app, current == lang, label, "", Cmd::SetLanguage(lang));
            }
        });
        submenu(ui, true, Leading::Icon(Icon::ZoomIn), "Zoom", |ui| {
            item(ui, app, Icon::ZoomIn, "Zoom In", "Ctrl+=", Cmd::ZoomIn);
            item(ui, app, Icon::ZoomOut, "Zoom Out", "Ctrl+-", Cmd::ZoomOut);
            item(ui, app, Icon::ZoomFit, "Actual Size (100%)", "Ctrl+0", Cmd::Zoom(1.0));
            item_if(ui, app, canvas, Icon::ZoomFit, "Fit Page", "", Cmd::ZoomFit);
            sep(ui);
            for z in [0.1, 0.5, 0.75, 1.5, 2.0, 4.0, 6.0, 8.0, 10.0] {
                plain(ui, app, &format!("{:.0}%", z * 100.0), "", Cmd::Zoom(z));
            }
        });
        sep(ui);
        let gallery = app.ui.gallery.is_some();
        check(
            ui,
            app,
            !gallery,
            "Single Sheet",
            "",
            if gallery { Cmd::Gallery } else { Cmd::Zoom(app.ui.zoom) },
        );
        check(ui, app, gallery, "Gallery", "", Cmd::Gallery);
        submenu(ui, true, Leading::Icon(Icon::SplitView), "Split View", |ui| {
            for (label, mode) in [
                ("One Sheet", SplitMode::Single),
                ("Two Sheets, One Above the Other", SplitMode::Stacked),
                ("Two Sheets Side by Side", SplitMode::SideBySide),
            ] {
                check(ui, app, app.ui.split == mode, label, "", Cmd::Split(mode));
            }
        });
        sep(ui);
        check(ui, app, app.ui.show_toolbar, "Ribbon", "", Cmd::ToggleToolbar);
        check(ui, app, app.ui.show_navigator, "Navigator", "", Cmd::ToggleNavigator);
        check(ui, app, app.ui.show_inspector, "Inspector", "", Cmd::ToggleInspector);
        check(ui, app, app.ui.show_status, "Status Bar", "", Cmd::ToggleStatus);
        sep(ui);
        check(ui, app, app.ui.rulers, "Rulers", "", Cmd::ToggleRulers);
        check(ui, app, app.ui.grids, "Grid", "", Cmd::ToggleGrids);
        check(ui, app, !app.ui.table.hide_row_titles, "Row Labels", "", Cmd::ToggleRowTitles);
        sep(ui);
        view_goto_submenu(ui, app);
        view_results_tab_submenu(ui, app);
        sep(ui);
        item(ui, app, Icon::Info, "Show Hidden Warnings Again", "", Cmd::RestoreAlerts);
    });
}

/// Renders the View → Go To navigation submenu.
fn view_goto_submenu(ui: &mut egui::Ui, app: &mut App) {
    submenu(ui, true, Leading::Icon(Icon::OpenLink), "Go To", |ui| {
        for (k, sc) in SheetKind::ALL.into_iter().zip(SECTION_KEYS) {
            item(ui, app, icons::sheet_icon(k), k.section(), sc, Cmd::GotoSection(k));
        }
        sep(ui);
        item(ui, app, Icon::ChevronLeft, "Previous Sheet", "Ctrl+PgUp", Cmd::PrevSheet);
        item(ui, app, Icon::ChevronRight, "Next Sheet", "Ctrl+PgDn", Cmd::NextSheet);
        sep(ui);
        let sheets: Vec<(variance_engine::core::SheetId, SheetKind, String)> = app
            .session
            .project
            .sheets
            .iter()
            .map(|s| (s.id, s.kind(), format!("{} - {}", s.kind().section(), s.name)))
            .collect();
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                for (id, kind, name) in sheets {
                    item(ui, app, icons::sheet_icon(kind), &name, "", Cmd::Goto(id));
                }
            });
        });
    });
}

/// Renders the View → Results Tab submenu for the active results sheet.
fn view_results_tab_submenu(ui: &mut egui::Ui, app: &mut App) {
    let tabs: Vec<String> = app
        .current()
        .and_then(|(id, _)| {
            app.session
                .project
                .sheet(id)?
                .as_results()?
                .book
                .as_ref()
                .map(|b| b.tabs.iter().map(|t| t.name.clone()).collect())
        })
        .unwrap_or_default();
    submenu(ui, !tabs.is_empty(), Leading::Icon(Icon::ResultsSheet), "Results Tab", |ui| {
        for (i, t) in tabs.iter().enumerate() {
            let sc = if i < 3 { format!("Ctrl+{}", i + 1) } else { String::new() };
            plain(ui, app, t, &sc, Cmd::GotoResultsTab(i));
        }
    });
}

/// Shortcuts of the sections, in the order of [`SheetKind::ALL`].
const SECTION_KEYS: [&str; 5] = ["Alt+1", "Alt+2", "Alt+3", "Alt+4", "Alt+5"];

/// Renders the Sheet top-level menu (new sheets, sheet management, and linked-family actions).
fn sheet_menu(ui: &mut egui::Ui, app: &mut App, has_sheet: bool, graphable: bool) {
    top_menu(ui, "Sheet", |ui| {
        item(ui, app, Icon::DataSheet, "New Table…", "", Cmd::NewTableDialog);
        item(ui, app, Icon::DataSheet, "New Table, No Graph…", "", Cmd::NewTableNoGraph);
        item(ui, app, Icon::InfoSheet, "New Notes", "", Cmd::NewInfo);
        item_if(ui, app, has_sheet, Icon::Analyze, "New Analysis…", "", Cmd::AnalyzeDialog);
        item_if(ui, app, graphable, Icon::GraphSheet, "New Graph…", "", Cmd::NewGraph);
        let has_tables = !app.session.sheets(SheetKind::Data).is_empty();
        item_if(
            ui,
            app,
            has_tables,
            Icon::GraphSheet,
            "Graphs for Tables…",
            "",
            Cmd::BatchGraphsDialog,
        );
        item(ui, app, Icon::LayoutSheet, "New Layout…", "", Cmd::NewLayoutDialog);
        sep(ui);
        item_if(ui, app, has_sheet, Icon::Duplicate, "Duplicate Sheet", "", Cmd::DuplicateSheet);
        item_if(ui, app, has_sheet, Icon::Text, "Rename…", "F2", Cmd::RenameSheet);
        item_if(ui, app, has_sheet, Icon::Delete, "Delete…", "", Cmd::DeleteSheet);
        item(ui, app, Icon::Sort, "Sort Sheets…", "", Cmd::ReorderSheets);
        item_if(ui, app, has_sheet, Icon::Freeze, "Lock Sheet", "", Cmd::FreezeSheet);
        submenu(ui, has_sheet, Leading::Icon(Icon::Highlight), "Color Tag", |ui| {
            color_tag_menu(ui, app, false);
        });
        item(ui, app, Icon::OpenLink, "Links Between Sheets…", "", Cmd::Links);
        sep(ui);
        linked_sheets_submenu(ui, app, has_sheet);
    });
}

/// Renders the Sheet → Linked Sheets family submenu.
fn linked_sheets_submenu(ui: &mut egui::Ui, app: &mut App, has_sheet: bool) {
    submenu(ui, has_sheet, Leading::Icon(Icon::LinkedSheets), "Linked Sheets", |ui| {
        item(ui, app, Icon::Gallery, "Gallery of Linked Sheets", "", Cmd::LinkedSheetsGallery);
        item(ui, app, Icon::Duplicate, "Duplicate Linked Sheets…", "", Cmd::DuplicateLinkedSheets);
        item(
            ui,
            app,
            Icon::Copy,
            "Copy Linked Sheets with an Empty Table…",
            "",
            Cmd::CopyLinkedSheets,
        );
        item(
            ui,
            app,
            Icon::RepeatOnTable,
            "Reuse the Analyses and Graphs of Another Table…",
            "",
            Cmd::RepeatOnTable,
        );
        submenu(ui, true, Leading::Icon(Icon::Highlight), "Color Tag for All", |ui| {
            color_tag_menu(ui, app, true);
        });
        sep(ui);
        item(ui, app, Icon::Save, "Save as a Project…", "", Cmd::SaveLinkedSheets);
        item(ui, app, Icon::SaveAs, "Save as a Method…", "", Cmd::SaveLinkedSheetsMethod);
        item(ui, app, Icon::Print, "Print", "", Cmd::PrintLinkedSheets);
        item(ui, app, Icon::Mail, "Email", "", Cmd::MailLinkedSheets);
        sep(ui);
        item(ui, app, Icon::Delete, "Delete Linked Sheets…", "", Cmd::DeleteLinkedSheets);
    });
}

/// Renders the Analysis top-level menu (catalog by family, recent analyses, recalculation).
fn analysis_menu(ui: &mut egui::Ui, app: &mut App, settings: bool) {
    top_menu(ui, "Analysis", |ui| {
        let table_kind = app.current().and_then(|(id, k)| match k {
            SheetKind::Data => app.session.project.table(id, None).map(|t| t.kind),
            SheetKind::Results => app.session.project.table(id, Some(0)).map(|t| t.kind),
            SheetKind::Graph => app
                .session
                .project
                .sheet(id)
                .and_then(|s| s.as_graph())
                .and_then(|g| app.session.project.table(g.source, g.source_output))
                .map(|t| t.kind),
            _ => None,
        });
        item_if(
            ui,
            app,
            table_kind.is_some(),
            Icon::Analyze,
            "Choose an Analysis…",
            "",
            Cmd::AnalyzeDialog,
        );
        let recent = app.session.prefs.recent_analyses.clone();
        submenu(ui, true, Leading::Icon(Icon::Recalc), "Recent", |ui| {
            if recent.is_empty() {
                empty_hint(ui, "(none)");
            }
            for id in recent {
                if let Some(d) = find(&id) {
                    let ok = table_kind.is_some_and(|k| d.accepts(k));
                    item_if(ui, app, ok, family_icon(d.family), d.name, "", Cmd::RunAnalysis(d.id));
                }
            }
        });
        sep(ui);
        for fam in Family::ALL {
            submenu(ui, true, Leading::Icon(family_icon(fam)), fam.label(), |ui| {
                for d in registry().iter().filter(|d| d.family == fam) {
                    let ok = table_kind.is_some_and(|k| d.accepts(k));
                    plain_if(ui, app, ok, d.name, "", Cmd::RunAnalysis(d.id));
                }
            });
        }
        sep(ui);
        item_if(
            ui,
            app,
            settings,
            Icon::Params,
            "Analysis Settings…",
            "Ctrl+Shift+A",
            Cmd::ChangeParams,
        );
        item(ui, app, Icon::Recalc, "Recalculate All", "F9", Cmd::RecalcAll);
        item_if(
            ui,
            app,
            settings,
            Icon::Dice,
            "Run Simulation Again",
            "Shift+F9",
            Cmd::SimulateAgain,
        );
        sep(ui);
        item(ui, app, Icon::Equation, "Custom Equations…", "", Cmd::EquationsDialog);
    });
}

/// Renders the context-sensitive Format top-level menu for the active sheet kind.
fn format_menu(ui: &mut egui::Ui, app: &mut App, kind: Option<SheetKind>) {
    top_menu(ui, "Format", |ui| match kind {
        Some(SheetKind::Data) => {
            item(ui, app, Icon::DataSheet, "Table Type and Format…", "", Cmd::FormatTable);
            item(ui, app, Icon::NumberFormat, "Number Format…", "", Cmd::NumberFormatDialog);
            item(ui, app, Icon::Table, "Column Width…", "", Cmd::ColumnWidthDialog);
            item(ui, app, Icon::Points, "Point Style…", "", Cmd::FormatPointsDialog);
            submenu(ui, true, Leading::Icon(Icon::Highlight), "Cell Color", |ui| {
                for h in Highlight::CELL {
                    swatch_item(ui, app, h.color(), h.label(), Cmd::CellColor(h));
                }
            });
            sep(ui);
            item(ui, app, Icon::FontLarger, "Larger Text", "Ctrl+Shift+.", Cmd::FontSize(1.0));
            item(ui, app, Icon::FontSmaller, "Smaller Text", "Ctrl+Shift+,", Cmd::FontSize(-1.0));
        }
        Some(SheetKind::Results) => {
            item(ui, app, Icon::Params, "Analysis Settings…", "Ctrl+Shift+A", Cmd::ChangeParams);
            item(ui, app, Icon::DataSheet, "Analyzed Data…", "", Cmd::DataAnalyzedDialog);
            item(ui, app, Icon::NumberFormat, "Decimal Places…", "", Cmd::DecimalFormatDialog);
            item(ui, app, Icon::Points, "Point Style…", "", Cmd::FormatPointsDialog);
            submenu(ui, true, Leading::Icon(Icon::Highlight), "Cell Color", |ui| {
                for h in Highlight::CELL {
                    swatch_item(ui, app, h.color(), h.label(), Cmd::ResultsCellColor(h));
                }
            });
        }
        Some(SheetKind::Graph) => graph_format(ui, app),
        Some(SheetKind::Layout) => {
            item(ui, app, Icon::Grid, "Graph Grid…", "", Cmd::ArrangeLayoutDialog);
            item(ui, app, Icon::PageSetup, "Page Size…", "", Cmd::PageSizeDialog);
            item(ui, app, Icon::LayoutSheet, "Portrait / Landscape", "", Cmd::Landscape);
            item(ui, app, Icon::Highlight, "Background Color…", "", Cmd::BackgroundColor);
        }
        Some(SheetKind::Info) => notes_format(ui, app),
        None => empty_hint(ui, "Select a sheet"),
    });
}

/// Renders the Format menu entries specific to notes/info sheets.
fn notes_format(ui: &mut egui::Ui, app: &mut App) {
    use crate::views::info::NotesMark as N;
    item(ui, app, Icon::LinkedSheets, "Attach to a Table…", "", Cmd::LinkInfoDialog);
    item(ui, app, Icon::Text, "Text Font…", "", Cmd::NotesFontDialog);
    item(ui, app, Icon::AlignLeft, "Text Format…", "", Cmd::NotesFormatDialog);
    submenu(ui, true, Leading::Icon(Icon::Bold), "Selected Text", |ui| {
        item(ui, app, Icon::Bold, "Bold", "Ctrl+B", Cmd::NotesMark(N::Bold));
        item(ui, app, Icon::Italic, "Italic", "Ctrl+I", Cmd::NotesMark(N::Italic));
        item(ui, app, Icon::Underline, "Underline", "Ctrl+U", Cmd::NotesMark(N::Underline));
        item(
            ui,
            app,
            Icon::Superscript,
            "Superscript",
            "Ctrl+Shift+=",
            Cmd::NotesMark(N::Superscript),
        );
        item(ui, app, Icon::Subscript, "Subscript", "Ctrl+=", Cmd::NotesMark(N::Subscript));
        item(ui, app, Icon::Script, "Fixed-Width Font", "", Cmd::NotesMark(N::Monospace));
    });
    sep(ui);
    item(ui, app, Icon::FontLarger, "Larger Text", "Ctrl+Shift+.", Cmd::FontSize(1.0));
    item(ui, app, Icon::FontSmaller, "Smaller Text", "Ctrl+Shift+,", Cmd::FontSize(-1.0));
    sep(ui);
    item(ui, app, Icon::Import, "Import Text…", "", Cmd::ImportNotes);
}

/// The commands that reorder or turn a graph, with their labels.
pub(crate) const GRAPH_ORDER: [(&str, Cmd); 5] = [
    ("Reverse Data Sets", Cmd::ReverseDataSets),
    ("Reverse Legend", Cmd::ReverseLegend),
    ("Reverse Rows", Cmd::ReverseGraphRows),
    ("Swap Rows and Columns", Cmd::TransposeGraph),
    ("Horizontal / Vertical Bars", Cmd::RotateBars),
];

/// Renders the Format menu entries specific to graph sheets.
fn graph_format(ui: &mut egui::Ui, app: &mut App) {
    use crate::format::axes::AxesTab as A;
    use crate::views::graph::FormatFocus as F;
    let graph = app.current().and_then(|(id, _)| app.session.project.sheet(id));
    let graph = graph.and_then(|s| s.as_graph());
    let kind = graph.map(|g| g.kind);
    let has_table =
        graph.is_some_and(|g| app.session.project.table(g.source, g.source_output).is_some());
    item(ui, app, Icon::GraphType, "Graph Type…", "", Cmd::ChangeGraphTypeDialog);
    submenu(ui, has_table, Leading::Icon(Icon::GraphSheet), "Graph Type", |ui| {
        for &f in GraphKind::all_families() {
            submenu(ui, true, Leading::None, &format!("For {} tables", f.label()), |ui| {
                for &g in GraphKind::for_table(f) {
                    plain(ui, app, g.label(), "", Cmd::GraphType(g));
                }
            });
        }
    });
    graph_item(ui, app, Some(Icon::Table), "Plotted Data Sets…", Cmd::DataSetsDialog);
    // A pie or a bubble plot is formatted as a whole.
    let whole = kind.is_some_and(crate::format::graph::own::has_own_settings);
    let style = if whole { "Format Graph…" } else { "Data Set Style…" };
    item(ui, app, Icon::FormatGraph, style, "", Cmd::FormatGraphAt(F::DataSet(0)));
    sep(ui);
    if kind.is_none_or(GraphKind::has_axes) {
        submenu(ui, true, Leading::Icon(Icon::Rulers), "Axes", |ui| {
            for (label, tab) in [
                ("Frame and Crossing…", A::Frame),
                ("X Axis…", A::X),
                ("Y Axis…", A::Y),
                ("Second Y Axis…", A::Y2),
                ("Axis Titles…", A::Titles),
            ] {
                graph_item(ui, app, None, label, Cmd::FormatAxes(Some(tab)));
            }
        });
    } else {
        item(ui, app, Icon::Rulers, "Size and Text…", "", Cmd::FormatAxes(None));
    }
    submenu(ui, true, Leading::Icon(Icon::Palette), "Palette", |ui| {
        item(ui, app, Icon::ChevronRight, "Next Palette", "", Cmd::CycleScheme(1));
        item(ui, app, Icon::ChevronLeft, "Previous Palette", "", Cmd::CycleScheme(-1));
        sep(ui);
        palette_menu(ui, app);
    });
    item(ui, app, Icon::Palette, "Edit Palettes…", "", Cmd::DefineColorScheme);
    item(ui, app, Icon::Highlight, "Background Color…", "", Cmd::BackgroundColor);
    item(ui, app, Icon::Highlight, "Plot Area Color…", "", Cmd::PlotAreaColor);
    item(ui, app, Icon::MatchGraphs, "Match Graphs to an Example…", "", Cmd::MatchGraphs);
    sep(ui);
    let turned = GRAPH_ORDER.iter().any(|(_, cmd)| app.acts_on_graph(cmd));
    submenu(ui, turned, Leading::Icon(Icon::Sort), "Order and Orientation", |ui| {
        for (label, cmd) in GRAPH_ORDER {
            graph_item(ui, app, None, label, cmd);
        }
    });
    graph_item(ui, app, Some(Icon::NumberFormat), "Value Labels on Bars", Cmd::ToggleBarLabels);
    graph_item(ui, app, Some(Icon::LinearFit), "Y = X Line", Cmd::ToggleIdentityLine);
    submenu(ui, true, Leading::Icon(Icon::ZoomFit), "Graph Size", |ui| {
        item(ui, app, Icon::ZoomOut, "Smaller", "", Cmd::ResizeGraph(1.0 / 1.1));
        item(ui, app, Icon::ZoomIn, "Larger", "", Cmd::ResizeGraph(1.1));
        item(ui, app, Icon::Rulers, "Exact Size…", "", Cmd::ResizeDialog);
    });
    sep(ui);
    item(ui, app, Icon::Params, "Analysis Settings…", "Ctrl+Shift+A", Cmd::ChangeParams);
    item(ui, app, Icon::Dice, "Run Simulation Again", "Shift+F9", Cmd::SimulateAgain);
}

/// Draws the Objects menu.
fn objects_menu(ui: &mut egui::Ui, app: &mut App, ctx: MenuContext) {
    top_menu(ui, "Objects", |ui| {
        objects_insert_section(ui, app, ctx);
        sep(ui);
        objects_arrange_section(ui, app, ctx);
    });
}

/// Top half of the Objects menu: drawing insertions, statistical marks, sticky notes, attachments.
fn objects_insert_section(ui: &mut egui::Ui, app: &mut App, ctx: MenuContext) {
    let (has_sheet, is_layout, canvas) = (ctx.has_sheet(), ctx.is_layout(), ctx.canvas());
    submenu(ui, canvas, Leading::Icon(Icon::NewSheet), "Insert", |ui| {
        item(ui, app, Icon::Text, "Text", "", Cmd::AddText);
        item(ui, app, Icon::TextBox, "Text Box", "", Cmd::AddTextBox);
        item(ui, app, Icon::Line, "Line", "", Cmd::AddLine);
        item(ui, app, Icon::Arrow, "Arrow", "", Cmd::AddArrow);
        item(ui, app, Icon::LineText, "Labeled Line", "", Cmd::AddLineText);
        item(ui, app, Icon::Rect, "Rectangle", "", Cmd::AddRect);
        item(ui, app, Icon::Ellipse, "Ellipse", "", Cmd::AddEllipse);
        item(ui, app, Icon::Arc, "Arc", "", Cmd::AddArc);
        item(ui, app, Icon::Equation, "Equation (LaTeX text)", "", Cmd::AddText);
    });
    item_if(ui, app, canvas, Icon::Picture, "Picture…", "", Cmd::ImportPicture);
    item_if(ui, app, canvas, Icon::Table, "Embedded Table…", "", Cmd::EmbeddedTableDialog);
    item_if(
        ui,
        app,
        canvas,
        Icon::Info,
        "Value from Notes or Results…",
        "",
        Cmd::InsertConstantDialog,
    );
    item_if(ui, app, is_layout, Icon::GraphSheet, "Add a Graph…", "", Cmd::PlaceGraphDialog);
    submenu(ui, true, Leading::Icon(Icon::Greek), "Special Character", |ui| {
        for set in [CharSet::Greek, CharSet::Math, CharSet::European, CharSet::Symbols] {
            plain(ui, app, set.label(), "", Cmd::CharMap(set));
        }
        sep(ui);
        plain(ui, app, CharSet::Unicode.label(), "", Cmd::CharMap(CharSet::Unicode));
    });
    sep(ui);
    graph_item(ui, app, Some(Icon::Pairwise), "Significance Brackets…", Cmd::Pairwise);
    graph_item(ui, app, Some(Icon::Text), "Compact Letter Display…", Cmd::Letters);
    graph_item(ui, app, Some(Icon::Survival), "Number-at-Risk Table", Cmd::RiskTable);
    sep(ui);
    submenu(ui, has_sheet, Leading::Icon(Icon::Note), "Sticky Note", |ui| {
        for (label, h) in [
            ("Yellow", Highlight::Yellow),
            ("Red", Highlight::Red),
            ("Blue", Highlight::Blue),
            ("Green", Highlight::Green),
            ("Purple", Highlight::Purple),
            ("Orange", Highlight::Orange),
        ] {
            swatch_item(ui, app, h.color(), label, Cmd::FloatingNote(h));
        }
    });
    item_if(ui, app, has_sheet, Icon::Attach, "Attachments and Voice Memos…", "", Cmd::AttachFile);
}

/// Bottom half of the Objects menu: alignment, layout arrangement, z-order, grouping, and nudging.
fn objects_arrange_section(ui: &mut egui::Ui, app: &mut App, ctx: MenuContext) {
    let (is_layout, canvas, objects) = (ctx.is_layout(), ctx.canvas(), ctx.objects);
    submenu(ui, canvas, Leading::Icon(Icon::Align), "Align", |ui| {
        for (k, a) in AlignKind::ALL.into_iter().enumerate() {
            if k == 3 {
                sep(ui);
            }
            plain_if(ui, app, objects, a.label(), "", Cmd::Object(ObjectOp::Align(a)));
        }
    });
    submenu(ui, canvas, Leading::Icon(Icon::Grid), "Distribute", |ui| {
        plain_if(ui, app, objects, "Horizontally", "", Cmd::Object(ObjectOp::Distribute(true)));
        plain_if(ui, app, objects, "Vertically", "", Cmd::Object(ObjectOp::Distribute(false)));
    });
    item_if(
        ui,
        app,
        is_layout,
        Icon::Align,
        "Line Up X Axes",
        "",
        Cmd::Object(ObjectOp::AlignAxes(true)),
    );
    item_if(
        ui,
        app,
        is_layout,
        Icon::Align,
        "Line Up Y Axes",
        "",
        Cmd::Object(ObjectOp::AlignAxes(false)),
    );
    item_if(
        ui,
        app,
        is_layout,
        Icon::ZoomFit,
        "Center on the Page",
        "",
        Cmd::Object(ObjectOp::CenterOnPage),
    );
    item_if(
        ui,
        app,
        is_layout,
        Icon::Grid,
        "Same Size for All Graphs",
        "",
        Cmd::Object(ObjectOp::EqualizeSizes),
    );
    sep(ui);
    item_if(
        ui,
        app,
        objects,
        Icon::BringFront,
        "Bring to Front",
        "",
        Cmd::Object(ObjectOp::ToFront),
    );
    item_if(ui, app, objects, Icon::SendBack, "Send to Back", "", Cmd::Object(ObjectOp::ToBack));
    item_if(ui, app, objects, Icon::Group, "Group", "Ctrl+G", Cmd::Object(ObjectOp::Group));
    item_if(
        ui,
        app,
        objects,
        Icon::Group,
        "Ungroup",
        "Ctrl+Shift+G",
        Cmd::Object(ObjectOp::Ungroup),
    );
    item_if(ui, app, objects, Icon::Freeze, "Lock / Unlock", "", Cmd::Object(ObjectOp::Lock));
    item_if(
        ui,
        app,
        objects,
        Icon::Duplicate,
        "Duplicate",
        "Ctrl+D",
        Cmd::Object(ObjectOp::Duplicate),
    );
    item_if(ui, app, objects, Icon::Delete, "Delete", "Del", Cmd::Object(ObjectOp::Delete));
    item_if(ui, app, objects, Icon::Rulers, "Position and Size…", "", Cmd::PositionDialog);
    submenu(ui, objects, Leading::Icon(Icon::Arrow), "Move by One Step", |ui| {
        for (label, dx, dy) in
            [("Left", -1.0, 0.0), ("Right", 1.0, 0.0), ("Up", 0.0, -1.0), ("Down", 0.0, 1.0)]
        {
            plain(ui, app, label, "", Cmd::Object(ObjectOp::Nudge(dx, dy)));
        }
    });
}

/// Renders the Tools top-level menu (command palette, calculators, scripts, XML compatibility, preferences).
fn tools_menu(ui: &mut egui::Ui, app: &mut App) {
    top_menu(ui, "Tools", |ui| {
        item(ui, app, Icon::Find, "Command Palette…", "Ctrl+K", Cmd::CommandPalette);
        sep(ui);
        item(ui, app, Icon::Calculator, "Calculators…", "", Cmd::Calculators);
        submenu(ui, true, Leading::Icon(Icon::Script), "Scripts", |ui| {
            item(ui, app, Icon::Script, "Script Editor…", "", Cmd::ScriptEditor);
            item(ui, app, Icon::Open, "Run a Script File…", "", Cmd::OpenScriptFile);
        });
        item(ui, app, Icon::Find, "Check the XML Export…", "", Cmd::CheckCompatibility);
        sep(ui);
        item(ui, app, Icon::OpenLink, "Associate .var Files", "", Cmd::RegisterExtension);
        item(ui, app, Icon::Preferences, "Preferences…", "", Cmd::Preferences);
    });
}

/// Renders the Help top-level menu (guides, shortcuts, demo project, citation, updates, and about).
fn help_menu(ui: &mut egui::Ui, app: &mut App) {
    top_menu(ui, "Help", |ui| {
        item(ui, app, Icon::Help, "User Guide", "F1", Cmd::Guide(Guide::User));
        item(ui, app, Icon::BoxPlot, "Statistics Tutorial", "", Cmd::Guide(Guide::Statistics));
        item(ui, app, Icon::FitCurve, "Fitting Curves", "", Cmd::Guide(Guide::CurveFitting));
        item(ui, app, Icon::Info, "Tips", "", Cmd::Guide(Guide::Tips));
        item(ui, app, Icon::Keyboard, "Keyboard Shortcuts", "", Cmd::Shortcuts);
        sep(ui);
        item(ui, app, Icon::Demo, "Open the Demo Project", "", Cmd::DemoProject);
        sep(ui);
        item(ui, app, Icon::Text, "Citing Variance", "", Cmd::Guide(Guide::Cite));
        item(ui, app, Icon::Recalc, "Check for Updates…", "", Cmd::CheckUpdates);
        item(ui, app, Icon::InfoSheet, "About Variance", "", Cmd::About);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_engine::core::prefs::{Preferences, Theme};

    /// Renders every dropdown menu body (with icons, checkmarks, swatches, and palettes)
    /// across both themes without panicking.
    #[test]
    fn menu_widgets_render_in_both_themes() {
        for theme in [Theme::Light, Theme::Dark] {
            let ctx = egui::Context::default();
            let prefs = Preferences { theme, ..Preferences::default() };
            let mut app = App::new(&ctx, prefs, None);
            let _ = app.session.load_demo();
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                crate::theme::apply(ctx, theme);
                egui::TopBottomPanel::top("test_menu_bar").show(ctx, |ui| {
                    show(ui, &mut app);
                });
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                        item(ui, &mut app, Icon::Save, "Save", "Ctrl+S", Cmd::Save);
                        plain(ui, &mut app, "Plain item", "", Cmd::CloseAll);
                        check(ui, &mut app, true, "Checked item", "", Cmd::ToggleRulers);
                        check(ui, &mut app, false, "Unchecked item", "", Cmd::ToggleGrids);
                        color_tag_menu(ui, &mut app, false);
                        sep(ui);
                        palette_menu(ui, &mut app);
                        empty_hint(ui, "(none)");
                    });
                });
            });
        }
    }
}
