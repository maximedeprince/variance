//! Project-level dialogs: Export, Print, Preferences, Script editor, Links, Attachments and
//! Voice Memos, and Unsaved Work Recovery.

#[cfg(target_arch = "wasm32")]
use crate::web::rfd;

use super::window;
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use std::path::PathBuf;
use variance_engine::core::prefs::{
    DateOrder, DecimalSeparator, Language, Preferences, Theme, Units,
};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::io::import::ImportOptions;
use variance_engine::render::{ColorMode, ExportFormat, ExportSettings, TiffCompression};
use variance_engine::run_script;

/// Export dialog state.
pub struct ExportState {
    /// Graph or layout sheet targeted for export.
    sheet: SheetId,
    /// Output image or vector file format.
    format: ExportFormat,
    /// Rasterization resolution in dots per inch.
    dpi: f32,
    /// Export with a transparent background instead of opaque white.
    transparent: bool,
    /// Output color model (RGB, CMYK, or grayscale).
    color: ColorMode,
    /// Compression algorithm used for TIFF exports.
    compression: TiffCompression,
    /// Export every graph and layout of the family (one file each) into a folder.
    family: bool,
}

impl ExportState {
    /// Dialog for a graph or layout.
    pub fn new(sheet: SheetId) -> Self {
        Self {
            sheet,
            format: ExportFormat::Pdf,
            dpi: 300.0,
            transparent: false,
            color: ColorMode::default(),
            compression: TiffCompression::default(),
            family: false,
        }
    }
}

/// Sheets printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintWhat {
    /// The current sheet.
    Sheet,
    /// The sheet and its linked sheets.
    LinkedSheets,
    /// Every graph and layout.
    Graphs,
    /// Every sheet of the project.
    Project,
    /// The sheets selected in the navigator.
    Selection,
}

/// Print dialog state.
pub struct PrintState {
    /// Sheets printed.
    pub what: PrintWhat,
    /// Saved as a PDF file instead of sent to the printer.
    pub pdf: bool,
}

/// Script editor state.
#[derive(Default)]
pub struct ScriptState {
    /// Editable Variance script source text.
    source: String,
    /// Output lines recorded from the most recent script run or store action.
    log: Vec<String>,
    /// File path on disk if the script was opened from or saved to a file.
    path: Option<PathBuf>,
    /// A script stored in the project runs when the project is opened.
    run_on_open: bool,
    /// A script stored in the project runs when the project is closed.
    run_on_close: bool,
    /// Name of the project script loaded in the editor (updated by "Update in Project").
    stored: Option<String>,
}

impl ScriptState {
    /// Editor opened on a script.
    pub fn with_source(source: String, path: Option<PathBuf>) -> Self {
        Self { source, path, ..Self::default() }
    }
}

/// Shows the Export dialog for a graph or layout; returns `false` once closed.
pub(super) fn export(ctx: &egui::Context, app: &mut App, st: &mut ExportState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Export").open(&mut open).show(ctx, |ui| {
        export_options_ui(ui, st);
        let settings = ExportSettings {
            dpi: st.dpi,
            transparent: st.transparent,
            color: st.color,
            tiff_compression: st.compression,
        };
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "Export…").clicked() {
                    close = if st.family {
                        export_family(app, st, settings)
                    } else {
                        export_single(app, st, settings)
                    };
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Format, resolution, color model, TIFF compression, transparency, and family toggle.
fn export_options_ui(ui: &mut egui::Ui, st: &mut ExportState) {
    crate::theme::combo_box_label(tr("Format"))
        .selected_text(st.format.extension().to_uppercase())
        .show_ui(ui, |ui| {
            for f in ExportFormat::ALL {
                let label = match f {
                    ExportFormat::Pdf => "PDF - vector, for publications",
                    ExportFormat::Svg => "SVG - vector, for the web and editing",
                    ExportFormat::Eps => "EPS - vector, PostScript",
                    ExportFormat::Emf => "EMF - vector, Microsoft Office",
                    ExportFormat::Wmf => "WMF - vector, older Windows programs",
                    ExportFormat::Png => "PNG - raster, lossless",
                    ExportFormat::Tiff => "TIFF - raster, for journals",
                    ExportFormat::Jpeg => "JPEG - raster, photos",
                    ExportFormat::Bmp => "BMP - raster, Windows bitmap",
                    ExportFormat::Pcx => "PCX - raster, legacy",
                };
                ui.selectable_value(&mut st.format, f, tr(label));
            }
        });
    if st.format.is_raster() {
        ui.horizontal(|ui| {
            ui.label(tr("Resolution (dpi):"));
            for d in [72.0, 150.0, 300.0, 600.0, 1200.0] {
                ui.selectable_value(&mut st.dpi, d, format!("{d:.0}"));
            }
            ui.add(egui::DragValue::new(&mut st.dpi).range(36.0..=2400.0));
        });
    }
    crate::theme::combo_box_label(tr("Color model")).selected_text(tr(st.color.label())).show_ui(
        ui,
        |ui| {
            for m in ColorMode::ALL {
                ui.selectable_value(&mut st.color, m, tr(m.label()));
            }
        },
    );
    if st.format == ExportFormat::Tiff {
        crate::theme::combo_box_label(tr("TIFF compression"))
            .selected_text(tr(st.compression.label()))
            .show_ui(ui, |ui| {
                for c in TiffCompression::ALL {
                    ui.selectable_value(&mut st.compression, c, tr(c.label()));
                }
            });
    }
    if matches!(
        st.format,
        ExportFormat::Png | ExportFormat::Tiff | ExportFormat::Svg | ExportFormat::Pdf
    ) {
        ui.checkbox(&mut st.transparent, tr("Transparent background"));
    }
    ui.checkbox(
        &mut st.family,
        tr("Export every graph and layout of the linked sheets (one file each)"),
    );
}

/// Batch-exports every graph and layout in `st.sheet`'s linked family into a chosen folder.
fn export_family(app: &mut App, st: &ExportState, settings: ExportSettings) -> bool {
    let Some(folder) = crate::app::file_dialog(&app.session.prefs.export_folder).pick_folder()
    else {
        return false;
    };
    let fam = app.session.project.family(st.sheet);
    let ids: Vec<SheetId> = app
        .session
        .project
        .sheets
        .iter()
        .filter(|s| fam.contains(&s.id) && matches!(s.kind(), SheetKind::Graph | SheetKind::Layout))
        .map(|s| s.id)
        .collect();
    let mut n = 0;
    let mut used: Vec<String> = Vec::new();
    for id in ids {
        let mut name = app
            .session
            .project
            .sheet(id)
            .map_or_else(|| "graph".into(), |s| variance_engine::safe_file_name(&s.name));
        // Two sheets of the same name: the second gets its number.
        if used.iter().any(|u| u.eq_ignore_ascii_case(&name)) {
            name = format!("{name}_{}", id.0);
        }
        used.push(name.clone());
        let target = folder.join(format!("{name}.{}", st.format.extension()));
        if app.session.export_sheet(id, &target, st.format, settings).is_ok() {
            n += 1;
        }
    }
    app.status(crate::i18n::tr_args("{} file(s) exported to {}", &[&n, &folder.display()]));
    true
}

/// Exports a single graph or layout to a user-chosen file path.
fn export_single(app: &mut App, st: &ExportState, settings: ExportSettings) -> bool {
    let name = app
        .session
        .project
        .sheet(st.sheet)
        .map_or_else(|| "graph".into(), |s| variance_engine::safe_file_name(&s.name));
    let Some(p) = crate::app::file_dialog(&app.session.prefs.export_folder)
        .add_filter(st.format.extension().to_uppercase(), &[st.format.extension()])
        .set_file_name(format!("{name}.{}", st.format.extension()))
        .save_file()
    else {
        return false;
    };
    match app.session.export_sheet(st.sheet, &p, st.format, settings) {
        Ok(()) => {
            app.status(crate::i18n::tr_args("Exported {}", &[&p.display()]));
            true
        }
        Err(e) => {
            app.status(e.to_string());
            false
        }
    }
}

/// Shows the Print / Save PDF dialog; returns `false` once closed.
pub(super) fn print(ctx: &egui::Context, app: &mut App, st: &mut PrintState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Print").default_width(380.0).resizable(false).open(&mut open).show(ctx, |ui| {
        let has_sheet = app.session.current.is_some();
        ui.label(egui::RichText::new(tr("Print:")).strong());
        ui.add_enabled_ui(has_sheet, |ui| {
            ui.radio_value(&mut st.what, PrintWhat::Sheet, tr("The current sheet"));
            ui.radio_value(
                &mut st.what,
                PrintWhat::LinkedSheets,
                tr("The sheet and its linked sheets"),
            );
        });
        let selection = app.selected_sheets();
        if selection.len() > 1 {
            ui.radio_value(
                &mut st.what,
                PrintWhat::Selection,
                crate::i18n::tr_args(
                    "The {} sheets selected in the navigator",
                    &[&selection.len()],
                ),
            );
        }
        ui.radio_value(&mut st.what, PrintWhat::Graphs, tr("Every graph and layout"));
        ui.radio_value(&mut st.what, PrintWhat::Project, tr("The whole project"));
        let ids: Vec<SheetId> = match st.what {
            PrintWhat::Selection => selection,
            PrintWhat::Sheet => app.session.current.into_iter().collect(),
            PrintWhat::LinkedSheets => app.linked_sheets(),
            PrintWhat::Graphs => app
                .session
                .project
                .sheets
                .iter()
                .filter(|s| matches!(s.kind(), SheetKind::Graph | SheetKind::Layout))
                .map(|s| s.id)
                .collect(),
            PrintWhat::Project => app.session.project.sheets.iter().map(|s| s.id).collect(),
        };
        ui.label(egui::RichText::new(crate::i18n::tr_args("{} sheet(s)", &[&ids.len()])).weak());
        ui.add_space(6.0);
        ui.label(egui::RichText::new(tr("To:")).strong());
        ui.radio_value(&mut st.pdf, false, tr("The printer"));
        ui.radio_value(&mut st.pdf, true, tr("A PDF file"));
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(tr("Printer…")).clicked()
                && let Err(e) = variance_engine::system::printer_settings()
            {
                app.status(e.to_string());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if st.pdf { "Save PDF…" } else { "Print" };
                let go = ui
                    .add_enabled(
                        !ids.is_empty(),
                        egui::Button::new(tr(label)).min_size(egui::vec2(80.0, 24.0)),
                    )
                    .clicked();
                if ui
                    .add(egui::Button::new(tr("Cancel")).min_size(egui::vec2(80.0, 24.0)))
                    .clicked()
                {
                    close = true;
                }
                if go && st.pdf {
                    let name = app
                        .session
                        .project
                        .sheet(ids[0])
                        .filter(|_| ids.len() == 1)
                        .map_or_else(|| "Variance".to_string(), |s| s.name.clone());
                    if let Some(path) = crate::app::file_dialog(&app.session.prefs.export_folder)
                        .add_filter("PDF", &["pdf"])
                        .set_file_name(format!("{name}.pdf"))
                        .save_file()
                    {
                        match variance_engine::io::fs::write(&path, app.session.document_pdf(&ids))
                        {
                            Ok(()) => app
                                .status(crate::i18n::tr_args("PDF saved: {}", &[&path.display()])),
                            Err(e) => app.status(e.to_string()),
                        }
                        close = true;
                    }
                } else if go {
                    match app.session.print(&ids) {
                        Ok(p) => app.status(crate::i18n::tr_args(
                            "Sent to the printer ({})",
                            &[&p.display()],
                        )),
                        Err(e) => app.status(e.to_string()),
                    }
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Folder path editor row with a browse button.
fn folder_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.label(tr(label));
        ui.add(egui::TextEdit::singleline(value).desired_width(240.0).hint_text(tr("(last used)")));
        if ui.small_button("…").clicked()
            && let Some(f) = rfd::FileDialog::new().pick_folder()
        {
            *value = f.display().to_string();
        }
    });
}

/// Shows the Preferences dialog; returns `false` once closed.
pub(super) fn preferences(ctx: &egui::Context, app: &mut App, p: &mut Preferences) -> bool {
    let mut open = true;
    let mut close = false;
    window("Preferences").default_width(560.0).default_height(620.0).open(&mut open).show(
        ctx,
        |ui| {
            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                prefs_view_and_saving(ui, p);
                prefs_graph_defaults(ui, p);
                prefs_analysis_and_notes(ui, p);
                prefs_folders_and_services(ui, p);
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(tr("OK").as_ref()).clicked() {
                    let prev_lang = app.session.prefs.language;
                    app.session.prefs = p.clone();
                    app.session.render_options.true_minus = p.true_minus;
                    crate::i18n::sync(&app.session.prefs);
                    if app.session.prefs.language != prev_lang {
                        app.session.prefs.guide_english = !crate::i18n::is_french();
                    }
                    crate::prefs_store::save(&app.session.prefs);
                    close = true;
                }
                if ui.button(tr("Cancel").as_ref()).clicked() {
                    close = true;
                }
                if ui.button(tr("Restore defaults").as_ref()).clicked() {
                    *p = Preferences { recent_files: p.recent_files.clone(), ..Default::default() };
                }
            });
        },
    );
    open && !close
}

/// View and Saving/Printing collapsible sections of Preferences.
fn prefs_view_and_saving(ui: &mut egui::Ui, p: &mut Preferences) {
    egui::CollapsingHeader::new(tr("View").as_ref()).default_open(true).show(ui, |ui| {
        let lang_label = |l: Language| match l {
            Language::System => tr("System (auto)").into_owned(),
            Language::English => "English".into(),
            Language::French => "Français".into(),
        };
        crate::theme::combo_box_label(tr("Language").as_ref())
            .selected_text(lang_label(p.language))
            .show_ui(ui, |ui| {
                for l in [Language::System, Language::English, Language::French] {
                    ui.selectable_value(&mut p.language, l, lang_label(l));
                }
            });
        let theme_label = |t: Theme| match t {
            Theme::System => tr("Same as System").into_owned(),
            Theme::Light => tr("Light").into_owned(),
            Theme::Dark => tr("Dark").into_owned(),
        };
        crate::theme::combo_box_label(tr("Theme").as_ref())
            .selected_text(theme_label(p.theme))
            .show_ui(ui, |ui| {
                for t in [Theme::System, Theme::Light, Theme::Dark] {
                    ui.selectable_value(&mut p.theme, t, theme_label(t));
                }
            });
        ui.horizontal(|ui| {
            ui.label(tr("Units").as_ref());
            ui.selectable_value(&mut p.units, Units::Centimeters, tr("Centimeters").as_ref());
            ui.selectable_value(&mut p.units, Units::Inches, tr("Inches").as_ref());
        });
        ui.horizontal(|ui| {
            ui.label(tr("Read 1-2-2030 as").as_ref());
            ui.selectable_value(&mut p.date_order, DateOrder::DayMonth, tr("1 February").as_ref());
            ui.selectable_value(&mut p.date_order, DateOrder::MonthDay, tr("2 January").as_ref());
        });
        ui.horizontal(|ui| {
            ui.label(tr("Table font size").as_ref());
            ui.add(egui::DragValue::new(&mut p.table_font_size).range(8.0..=24.0));
        });
        ui.checkbox(
            &mut p.true_minus,
            tr("Use a true minus sign (−) instead of a hyphen in graphs").as_ref(),
        );
        ui.checkbox(&mut p.tooltips, tr("Show tooltips").as_ref());
        ui.checkbox(&mut p.autocomplete, tr("Autocomplete titles").as_ref());
        ui.checkbox(
            &mut p.combined_folder,
            tr("Show data tables together with their results in the navigator").as_ref(),
        );
    });
    egui::CollapsingHeader::new(tr("Saving and Printing").as_ref()).default_open(true).show(
        ui,
        |ui| {
            ui.horizontal(|ui| {
                ui.label(tr("Automatic backup every (minutes, 0 = never)").as_ref());
                ui.add(egui::DragValue::new(&mut p.autosave_minutes).range(0..=120));
            });
            ui.checkbox(
                &mut p.autosave_on_sheet_change,
                tr("Also back up when going to another sheet").as_ref(),
            );
            ui.checkbox(
                &mut p.recover_unsaved,
                tr("Offer to recover unsaved work at startup").as_ref(),
            );
            let sys_label =
                if variance_engine::system::decimal_comma() { "System (,)" } else { "System (.)" };
            let dec_label = |d: DecimalSeparator| match d {
                DecimalSeparator::System => tr(sys_label),
                DecimalSeparator::Point => tr("Point (.)"),
                DecimalSeparator::Comma => tr("Comma (,)"),
            };
            crate::theme::combo_box_label(tr("Decimal separator (copy and export)").as_ref())
                .selected_text(dec_label(p.decimal_separator).as_ref())
                .show_ui(ui, |ui| {
                    for d in
                        [DecimalSeparator::System, DecimalSeparator::Point, DecimalSeparator::Comma]
                    {
                        ui.selectable_value(&mut p.decimal_separator, d, dec_label(d).as_ref());
                    }
                });
        },
    );
}

/// Graph Defaults collapsible section of Preferences.
fn prefs_graph_defaults(ui: &mut egui::Ui, p: &mut Preferences) {
    use variance_engine::core::graph::{ErrorKind, ScatterStyle};
    egui::CollapsingHeader::new(tr("Graph Defaults").as_ref()).default_open(false).show(ui, |ui| {
        crate::theme::combo_box_label(tr("Default palette").as_ref())
            .selected_text(tr(&p.color_scheme).into_owned())
            .show_ui(ui, |ui| {
                for s in variance_engine::core::style::builtin_schemes() {
                    let n = s.name.clone();
                    ui.selectable_value(&mut p.color_scheme, n.clone(), tr(&n));
                }
            });
        ui.horizontal(|ui| {
            ui.label(tr("Plot area (pt)").as_ref());
            ui.add(egui::DragValue::new(&mut p.graph_width).range(40.0..=1000.0));
            ui.add(egui::DragValue::new(&mut p.graph_height).range(40.0..=1000.0));
        });
        crate::theme::combo_box_label(tr("Font").as_ref()).selected_text(&p.font_family).show_ui(
            ui,
            |ui| {
                for &f in variance_engine::render::metrics::GRAPH_FONTS {
                    ui.selectable_value(&mut p.font_family, f.to_string(), f);
                }
            },
        );
        crate::theme::combo_box_label(tr("Error bars").as_ref())
            .selected_text(tr(p.error_kind.label()))
            .show_ui(ui, |ui| {
                for k in ErrorKind::ALL {
                    ui.selectable_value(&mut p.error_kind, k, tr(k.label()));
                }
            });
        crate::theme::combo_box_label(tr("Scatter plots").as_ref())
            .selected_text(tr(p.scatter_style.label()))
            .show_ui(ui, |ui| {
                for k in ScatterStyle::ALL {
                    ui.selectable_value(&mut p.scatter_style, k, tr(k.label()));
                }
            });
        ui.horizontal(|ui| {
            ui.label(tr("Symbol size").as_ref());
            ui.add(egui::DragValue::new(&mut p.symbol_size).range(1.0..=30.0));
            ui.label(tr("Line width").as_ref());
            ui.add(egui::DragValue::new(&mut p.line_width).range(0.25..=10.0).speed(0.05));
        });
    });
}

/// Analysis and Notes Sheet collapsible sections of Preferences.
fn prefs_analysis_and_notes(ui: &mut egui::Ui, p: &mut Preferences) {
    egui::CollapsingHeader::new(tr("Analysis").as_ref()).default_open(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Significant digits").as_ref());
            ui.add(egui::DragValue::new(&mut p.digits).range(1..=15));
        });
        crate::theme::combo_box_label(tr("P value format").as_ref())
            .selected_text(tr(p.p_style.label()))
            .show_ui(ui, |ui| {
                for st in variance_engine::core::format::PValueStyle::ALL {
                    ui.selectable_value(&mut p.p_style, st, tr(st.label()));
                }
            });
    });
    egui::CollapsingHeader::new(tr("Notes Sheet").as_ref()).default_open(false).show(ui, |ui| {
        ui.checkbox(
            &mut p.auto_info_sheet,
            tr("Create a notes sheet with each new table").as_ref(),
        );
        ui.label(tr("Default constants:").as_ref());
        let mut remove = None;
        for (i, c) in p.default_constants.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(150.0));
                ui.add(egui::TextEdit::singleline(&mut c.value).desired_width(200.0));
                if ui.small_button("✖").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            p.default_constants.remove(i);
        }
        if ui.small_button(tr("+ Add constant").as_ref()).clicked() {
            p.default_constants.push(variance_engine::core::info::InfoConstant {
                name: "Name".into(),
                value: String::new(),
            });
        }
    });
}

/// Folders and Services collapsible sections of Preferences.
fn prefs_folders_and_services(ui: &mut egui::Ui, p: &mut Preferences) {
    egui::CollapsingHeader::new(tr("Folders").as_ref()).default_open(false).show(ui, |ui| {
        folder_row(ui, tr("Projects").as_ref(), &mut p.project_folder);
        folder_row(ui, tr("Exports").as_ref(), &mut p.export_folder);
        folder_row(ui, tr("Scripts").as_ref(), &mut p.script_folder);
        folder_row(ui, tr("Templates and examples").as_ref(), &mut p.template_folder);
    });
    egui::CollapsingHeader::new(tr("Services").as_ref()).default_open(false).show(ui, |ui| {
        ui.checkbox(&mut p.extended_log, tr("Extended diagnostic log").as_ref());
        ui.horizontal(|ui| {
            if ui.button(tr("Open the log folder").as_ref()).clicked() {
                let _ = variance_engine::system::open_path(&crate::prefs_store::config_dir());
            }
            if ui.button(tr("Show hidden warnings again").as_ref()).clicked() {
                p.suppressed_alerts.clear();
            }
        });
    });
}

/// Shows the Script editor dialog; returns `false` once closed.
pub(super) fn script(ctx: &egui::Context, app: &mut App, st: &mut ScriptState) -> bool {
    let mut open = true;
    window("Script").default_width(640.0).default_height(520.0).open(&mut open).show(ctx, |ui| {
        script_toolbar(ui, app, st);
        ui.horizontal(|ui| {
            ui.label(tr("When stored in the project, run automatically:"));
            ui.checkbox(&mut st.run_on_open, tr("when the project opens"));
            ui.checkbox(&mut st.run_on_close, tr("when it closes"));
        });
        ui.add(
            egui::TextEdit::multiline(&mut st.source)
                .code_editor()
                .desired_rows(16)
                .desired_width(f32::INFINITY),
        );
        ui.separator();
        ui.strong(tr("Log"));
        egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
            for l in &st.log {
                ui.label(l);
            }
        });
    });
    open
}

/// Stores or updates a script inside the active project and appends a log entry.
fn store_project_script(app: &mut App, st: &mut ScriptState, target: Option<&str>) {
    let src = st.source.clone();
    let (run_on_open, run_on_close) = (st.run_on_open, st.run_on_close);
    let mut stored_name = String::new();
    let _ = app.session.modify("Store script", &[], |p| {
        if let Some(s) = target.and_then(|n| p.scripts.iter_mut().find(|s| s.name == n)) {
            s.source = src;
            s.run_on_open = run_on_open;
            s.run_on_close = run_on_close;
            stored_name = s.name.clone();
        } else {
            let mut k = p.scripts.len() + 1;
            while p.scripts.iter().any(|s| s.name == format!("Script {k}")) {
                k += 1;
            }
            stored_name = format!("Script {k}");
            p.scripts.push(variance_engine::core::project::ProjectScript {
                name: stored_name.clone(),
                source: src,
                run_on_open,
                run_on_close,
            });
        }
        Ok(())
    });
    st.log.push(crate::i18n::tr_args("Script stored in the project as \"{}\"", &[&stored_name]));
    st.stored = Some(stored_name);
}

/// Top action strip of the Script editor: Run, Open, Save, Project scripts, and Examples.
fn script_toolbar(ui: &mut egui::Ui, app: &mut App, st: &mut ScriptState) {
    ui.horizontal(|ui| {
        if ui.button(tr("▶ Run")).clicked() {
            let folder = st
                .path
                .as_ref()
                .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
                .or_else(|| {
                    app.session
                        .path
                        .as_ref()
                        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
                })
                .unwrap_or_else(variance_engine::system::script_folder);
            match run_script(&mut app.session, &st.source, &folder) {
                Ok(r) => {
                    st.log = r.log;
                    st.log.push(crate::i18n::tr_args("Done: {} command(s)", &[&r.commands]));
                }
                Err(e) => st.log.push(crate::i18n::tr_args("Error: {}", &[&e])),
            }
        }
        if (ui.button(tr("Open…")).clicked() || crate::app::file_arrived())
            && let Some(p) = crate::app::file_dialog(&app.session.prefs.script_folder)
                .add_filter(tr("Variance script"), &["vrs", "txt"])
                .pick_file()
        {
            st.source = variance_engine::io::fs::read_to_string(&p).unwrap_or_default();
            st.path = Some(p);
        }
        if ui.button(tr("Save…")).clicked()
            && let Some(p) = crate::app::file_dialog(&app.session.prefs.script_folder)
                .add_filter(tr("Variance script"), &["vrs"])
                .set_file_name("script.vrs")
                .save_file()
        {
            let _ = variance_engine::io::fs::write(&p, &st.source);
            st.path = Some(p);
        }
        // The script loaded from the project is updated; "Store as New" adds another one.
        let loaded =
            st.stored.clone().filter(|n| app.session.project.scripts.iter().any(|s| s.name == *n));
        let label = if loaded.is_some() { "Update in Project" } else { "Store in Project" };
        if ui
            .button(tr(label))
            .on_hover_text(tr("Keep this script in the project (saved with it)"))
            .clicked()
        {
            store_project_script(app, st, loaded.as_deref());
        }
        if loaded.is_some() && ui.button(tr("Store as New")).clicked() {
            store_project_script(app, st, None);
        }
        ui.menu_button(tr("Project scripts"), |ui| {
            let scripts = app.session.project.scripts.clone();
            if scripts.is_empty() {
                ui.label(tr("No script stored in this project"));
            }
            for (i, sc) in scripts.iter().enumerate() {
                let when = match (sc.run_on_open, sc.run_on_close) {
                    (true, true) => tr(" (on open and close)"),
                    (true, false) => tr(" (on open)"),
                    (false, true) => tr(" (on close)"),
                    _ => std::borrow::Cow::Borrowed(""),
                };
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{}{when}", sc.name))
                        .on_hover_text(tr("Load into the editor"))
                        .clicked()
                    {
                        st.source = sc.source.clone();
                        st.run_on_open = sc.run_on_open;
                        st.run_on_close = sc.run_on_close;
                        st.stored = Some(sc.name.clone());
                        ui.close();
                    }
                    if ui.small_button("✖").on_hover_text(tr("Remove from the project")).clicked() {
                        let _ = app.session.modify("Remove script", &[], |p| {
                            if i < p.scripts.len() {
                                p.scripts.remove(i);
                            }
                            Ok(())
                        });
                        ui.close();
                    }
                });
            }
        });
        ui.menu_button(tr("Examples"), |ui| {
            if ui.button(tr("Monte Carlo simulation")).clicked() {
                st.source = "// Re-simulate the first results sheet and tabulate a value of the second\nTable Variance\nForEach 100\n  GoTo R 1\n  Regenerate\n  GoTo R 2\n  WTable \"Value\", 3, 1\nNext\n".into();
                ui.close();
            }
            if ui.button(tr("Repeatedly import files")).clicked() {
                st.source = "SetPath \"C:\\data\"\nOpenOutput results.txt\nTable Text\nForEach *.txt\n  GoTo D 1\n  ClearTable\n  Import\n  WTable \"File\", %F\n  GoTo R 1\n  WTable \"Result\", 3, 1\nNext\n".into();
                ui.close();
            }
        });
    });
}

/// Shows the external file links manager dialog; returns `false` once closed.
pub(super) fn links(ctx: &egui::Context, app: &mut App) -> bool {
    let mut open = true;
    let mut close = false;
    window("Links").default_width(560.0).open(&mut open).show(ctx, |ui| {
        let linked: Vec<(SheetId, String, String)> = app
            .session
            .project
            .sheets
            .iter()
            .filter_map(|s| Some((s.id, s.name.clone(), s.as_table()?.link.as_ref()?.path.clone())))
            .collect();
        if linked.is_empty() {
            ui.label(tr("No data table is linked to a file. Use \"Import and link a file\" to create one: the table is then imported again whenever the file changes."));
        }
        let mut action: Option<(SheetId, bool)> = None;
        egui::Grid::new("links").num_columns(3).striped(true).show(ui, |ui| {
            for (id, name, path) in &linked {
                ui.label(name);
                ui.label(egui::RichText::new(path).small());
                ui.horizontal(|ui| {
                    if ui.button(tr("Update now")).clicked() {
                        action = Some((*id, true));
                    }
                    if ui.button(tr("Break link")).clicked() {
                        action = Some((*id, false));
                    }
                });
                ui.end_row();
            }
        });
        if let Some((id, update)) = action {
            let r = if update { app.session.update_link(id) } else { app.session.break_link(id) };
            if let Err(e) = r {
                app.status(e.to_string());
            }
        }
        ui.separator();
        ui.horizontal(|ui| {
            let table = app.current().filter(|(_, k)| *k == SheetKind::Data).map(|(i, _)| i);
            let clicked = ui
                .add_enabled(
                    table.is_some(),
                    egui::Button::new(tr("Import and link a file into the current table…")),
                )
                .clicked();
            if (clicked || crate::app::file_arrived())
                && let (Some(t), Some(p)) = (
                    table,
                    crate::app::file_dialog(&app.session.prefs.project_folder)
                        .add_filter(tr("Data files"), &["csv", "txt", "tsv", "xlsx", "xls"])
                        .pick_file(),
                )
            {
                // Grid column 1: X for XY tables, the first data set otherwise.
                if let Err(e) = app.session.import_linked(t, &p, 0, 1, &ImportOptions::default()) {
                    app.status(e.to_string());
                }
            }
            close = ui.button(tr("Close")).clicked();
        });
    });
    open && !close
}

/// Shows the Attachments and Voice Memos dialog; returns `false` once closed.
pub(super) fn attachments(ctx: &egui::Context, app: &mut App) -> bool {
    let mut open = true;
    let mut close = false;
    window("Attachments and Voice Memos").default_width(420.0).open(&mut open).show(ctx, |ui| {
        let Some(sheet) = app.session.current else {
            ui.label(tr("Select a sheet first."));
            return;
        };
        attachments_list(ui, app, sheet);
        ui.separator();
        voice_memo_controls(ui, ctx, app, sheet);
        ui.horizontal(|ui| {
            let clicked = ui.button(tr("Attach a file (voice memo, document…)")).clicked();
            if (clicked || crate::app::file_arrived())
                && let Some(p) = crate::app::file_dialog(&app.session.prefs.project_folder)
                    .add_filter("Audio", &["wav", "mp3", "m4a", "ogg", "flac"])
                    .add_filter(tr("All files"), &["*"])
                    .pick_file()
                && let Err(e) = app.session.attach_file(sheet, &p)
            {
                app.status(e.to_string());
            }
            close = ui.button(tr("Close")).clicked();
        });
    });
    // Closing the window discards a recording in progress.
    if (!open || close) && app.ui.recorder.is_some() {
        app.ui.recorder = None;
        app.status("Voice memo discarded");
    }
    open && !close
}

/// Renders the existing attached files for `sheet` with Open/Play and Remove actions.
fn attachments_list(ui: &mut egui::Ui, app: &mut App, sheet: SheetId) {
    let list: Vec<(usize, String, usize)> = app
        .session
        .project
        .attachments
        .iter()
        .enumerate()
        .filter(|(_, a)| a.sheet == sheet)
        .map(|(i, a)| (i, a.name.clone(), a.data.len()))
        .collect();
    if list.is_empty() {
        ui.label(tr("No file is attached to this sheet."));
    }
    let mut action: Option<(usize, bool)> = None;
    for (i, name, size) in &list {
        ui.horizontal(|ui| {
            let kb = format!("{:.1}", *size as f64 / 1024.0);
            ui.label(crate::i18n::tr_args("{} ({} kB)", &[name, &kb]));
            if ui.button(tr("Open / Play")).clicked() {
                action = Some((*i, true));
            }
            if ui.button(tr("Remove")).clicked() {
                action = Some((*i, false));
            }
        });
    }
    if let Some((i, play)) = action {
        if play {
            let attachment = &app.session.project.attachments[i];
            match variance_engine::project_files::attachment_type(attachment) {
                Ok(ext) => {
                    app.ui.dialog = super::Dialog::Confirm(super::ConfirmState {
                        title: "Open attachment".into(),
                        message: crate::i18n::tr_args(
                            if cfg!(target_arch = "wasm32") {
                                "Download the attached {} file?\n{}"
                            } else {
                                "Open the attached {} file with its default application?\n{}"
                            },
                            &[&ext.to_ascii_uppercase(), &attachment.name],
                        ),
                        on_yes: vec![crate::commands::Cmd::OpenConfirmedAttachment(
                            attachment.clone(),
                        )],
                    });
                }
                Err(e) => app.status(e.to_string()),
            }
        } else if let Err(e) = app.session.remove_attachment(i) {
            app.status(e.to_string());
        }
    }
}

/// Microphone recording controls inside the Attachments dialog.
fn voice_memo_controls(ui: &mut egui::Ui, ctx: &egui::Context, app: &mut App, sheet: SheetId) {
    let mut record = false;
    let mut finish = None;
    match app.ui.recorder.as_ref() {
        Some(rec) if rec.sheet == sheet => {
            let secs = rec.elapsed().as_secs();
            ui.horizontal(|ui| {
                ui.colored_label(crate::theme::ui_palette(ui).red, tr("● Recording"));
                ui.label(format!("{:02}:{:02}", secs / 60, secs % 60));
                ui.add(egui::ProgressBar::new(rec.level()).desired_width(140.0));
            });
            ui.horizontal(|ui| {
                if ui.button(tr("Stop and attach")).clicked() {
                    finish = Some(true);
                }
                if ui.button(tr("Cancel")).clicked() {
                    finish = Some(false);
                }
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        _ => {
            record = ui
                .button(tr("Record a voice memo"))
                .on_hover_text(tr("Records from the microphone (the default input device)"))
                .clicked();
        }
    }
    if record {
        match crate::audio::Recorder::start(sheet) {
            Ok(r) => app.ui.recorder = Some(r),
            Err(e) => app.status(crate::i18n::tr_args("Voice memo: {}", &[&e])),
        }
    }
    match finish {
        Some(true) => {
            if let Some(rec) = app.ui.recorder.take() {
                let wav = rec.stop();
                let n = app
                    .session
                    .project
                    .attachments
                    .iter()
                    .filter(|a| a.sheet == sheet && a.name.starts_with("Voice memo"))
                    .count();
                let name = format!("Voice memo {}.wav", n + 1);
                match app.session.attach_bytes(sheet, name.clone(), wav) {
                    Ok(()) => {
                        app.status(crate::i18n::tr_args("{} attached to the sheet", &[&name]));
                    }
                    Err(e) => app.status(e.to_string()),
                }
            }
        }
        Some(false) => app.ui.recorder = None,
        None => {}
    }
}

/// Shows the Unsaved Work Recovery dialog listing available autosave backups.
pub(super) fn recovery(ctx: &egui::Context, app: &mut App, files: &mut Vec<PathBuf>) -> bool {
    let mut open = true;
    let mut close = false;
    window("Recover Unsaved Work").default_width(480.0).open(&mut open).show(ctx, |ui| {
        ui.label(tr("Variance closed while these projects had unsaved changes. Automatic backups were kept:"));
        let mut remove: Option<usize> = None;
        for (i, f) in files.iter().enumerate() {
            let when = std::fs::metadata(f)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map_or_else(String::new, |d| {
                    let m = d.as_secs() / 60;
                    if m < 60 {
                        crate::i18n::tr_args("{} min ago", &[&m])
                    } else if m < 48 * 60 {
                        crate::i18n::tr_args("{} h ago", &[&(m / 60)])
                    } else {
                        crate::i18n::tr_args("{} days ago", &[&(m / 1440)])
                    }
                });
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} - {when}",
                    f.file_name().map_or_else(String::new, |n| n.to_string_lossy().to_string())
                ));
                if ui.button(tr("Recover")).clicked() {
                    app.cmd(crate::commands::Cmd::Recover(f.clone()));
                    remove = Some(i);
                    close = true;
                }
                if ui.button(tr("Delete")).clicked() {
                    let _ = std::fs::remove_file(f);
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = remove {
            files.remove(i);
        }
        ui.separator();
        if ui.button(tr("Close")).clicked() || files.is_empty() {
            close = true;
        }
    });
    open && !close
}
