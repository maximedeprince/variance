//! File, project lifecycle, import/export, printing, Office, mail, and script commands.

#[cfg(target_arch = "wasm32")]
use crate::web::rfd;

use super::Cmd;
use crate::app::App;
use crate::dialogs::{
    self, CheckInPythonState, CheckInRState, Dialog, PrintState, PrintWhat, ScriptState,
    WelcomeState,
};
use eframe::egui;
use variance_engine::OfficeKind;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::{ExportFormat, ExportSettings};

/// Question asked before running the automatic scripts of a project being opened.
const ALLOW_SCRIPTS: &str = "This project contains scripts that run automatically when it is \
    opened or closed. A script can modify the project and write files. Allow these scripts to run?";

/// Extensions opened as project or Prism/XML exchange files.
const PROJECT_EXTS: &[&str] = &["var", "vart", "prism", "prismt", "pzfx", "xml"];
/// Extensions opened in the delimited text / spreadsheet import wizard.
const DATA_EXTS: &[&str] = &["csv", "txt", "tsv", "dat", "prn", "xlsx", "xls", "xlsb", "ods"];

/// Adds project and exchange file filters to a native file dialog (all supported formats first).
fn project_filter(d: rfd::FileDialog) -> rfd::FileDialog {
    d.add_filter(
        crate::i18n::tr("All supported projects (.var, .prism, .pzfx, .xml)"),
        PROJECT_EXTS,
    )
    .add_filter(crate::i18n::tr("Variance project (.var)"), &["var"])
    .add_filter(crate::i18n::tr("Template (.vart)"), &["vart"])
    .add_filter(crate::i18n::tr("Prism project data (.prism, .prismt)"), &["prism", "prismt"])
    .add_filter(crate::i18n::tr("XML exchange files (.pzfx, .xml)"), &["pzfx", "xml"])
    .add_filter(crate::i18n::tr("All files"), &["*"])
}

/// Whether `path` has a project or Prism/XML exchange extension.
fn is_project_or_prism_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| PROJECT_EXTS.iter().any(|k| ext.eq_ignore_ascii_case(k)))
}

/// Whether `path` has a delimited text or spreadsheet extension.
fn is_tabular_data_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| DATA_EXTS.iter().any(|k| ext.eq_ignore_ascii_case(k)))
}

/// Folder of user examples and templates.
pub fn examples_folder(app: &App) -> std::path::PathBuf {
    if app.session.prefs.template_folder.trim().is_empty() {
        crate::prefs_store::config_dir().join("Examples")
    } else {
        std::path::PathBuf::from(&app.session.prefs.template_folder)
    }
}

impl App {
    /// Handles File menu and project-level commands; returns `Some(cmd)` if unhandled.
    pub(super) fn exec_file(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        let cmd = self.exec_project_io(ctx, cmd)?;
        let cmd = self.exec_export_print(ctx, cmd)?;
        self.exec_file_tools(ctx, cmd)
    }

    /// Handles project creation, opening, saving, merging, recovery, demo loading, and quitting.
    fn exec_project_io(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::NewProject => {
                if self.session.dirty {
                    self.ui.dialog = Dialog::confirm_discard(Cmd::NewProject);
                    return None;
                }
                self.before_close();
                self.session.new_project();
                self.ui.dialog = Dialog::Welcome(Box::default());
            }
            Cmd::CloseProject | Cmd::CloseAll => {
                if self.session.dirty {
                    self.ui.dialog = Dialog::confirm_discard(Cmd::CloseProject);
                    return None;
                }
                self.before_close();
                self.session.new_project();
                self.ui.dialog = Dialog::None;
                self.status("Project closed");
            }
            Cmd::NewTableDialog => {
                self.ui.dialog = Dialog::Welcome(Box::default());
            }
            Cmd::NewTableNoGraph => {
                self.ui.dialog = Dialog::Welcome(Box::new(WelcomeState::without_graph()));
            }
            Cmd::Open => {
                if let Some(p) =
                    project_filter(crate::app::file_dialog(&self.session.prefs.project_folder))
                        .pick_file()
                {
                    self.exec(ctx, Cmd::OpenPath(p));
                }
            }
            Cmd::OpenPath(p) => self.open_project_path(p),
            Cmd::OpenConfirmedDocument(path) => {
                if let Err(e) = variance_engine::project_files::open_document(&path) {
                    self.ui.dialog = Dialog::Message("Open document".into(), e.to_string());
                }
            }
            Cmd::OpenConfirmedAttachment(attachment) => {
                self.ui.dialog = Dialog::Attachments;
                if let Err(e) = variance_engine::project_files::open_attachment(&attachment) {
                    self.status(e.to_string());
                }
            }
            Cmd::AllowProjectScripts => {
                self.ui.scripts_allowed = true;
                self.run_project_scripts(variance_engine::ScriptTrigger::Open);
            }
            Cmd::Save => {
                if self.session.path.is_none() {
                    self.exec(ctx, Cmd::SaveAs);
                    return None;
                }
                let r = self.session.save(None);
                if self.report(r).is_some() {
                    self.discard_backup();
                    self.status("Saved");
                }
            }
            Cmd::SaveAs | Cmd::SaveTemplate => self.save_as_dialog(cmd == Cmd::SaveTemplate),
            Cmd::SaveCopy => self.save_copy_dialog(),
            Cmd::RenameFile => self.rename_file_dialog(ctx),
            Cmd::SaveLinkedSheets | Cmd::SaveLinkedSheetsMethod => {
                self.save_linked_sheets_dialog(cmd == Cmd::SaveLinkedSheetsMethod);
            }
            Cmd::SaveExample => self.save_example_dialog(),
            Cmd::Merge => self.merge_project_dialog(),
            Cmd::Recover(p) => self.recover_backup(p),
            Cmd::DemoProject => self.load_demo_project(),
            Cmd::Quit => {
                if self.session.dirty && !self.ui.quit_confirmed {
                    self.ui.dialog = Dialog::confirm_quit();
                } else {
                    self.before_close();
                    crate::prefs_store::save(&self.session.prefs);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            other => return Some(other),
        }
        None
    }

    /// Opens `path`, prompting to discard unsaved edits and warning about automatic scripts.
    fn open_project_path(&mut self, p: std::path::PathBuf) {
        if self.session.dirty {
            self.ui.dialog = Dialog::confirm_discard(Cmd::OpenPath(p));
            return;
        }
        self.before_close();
        let r = self.session.open_with_report(&p);
        if let Some(notice) = self.report(r) {
            self.ui.dialog = Dialog::None;
            self.status(crate::i18n::tr_args("Opened {}", &[&p.display()]));
            crate::prefs_store::save(&self.session.prefs);
            if self.session.has_automatic_scripts() {
                self.ui.dialog = Dialog::Confirm(dialogs::ConfirmState {
                    title: "Project scripts".into(),
                    message: ALLOW_SCRIPTS.into(),
                    on_yes: vec![Cmd::AllowProjectScripts],
                });
            } else if let Some(notice) = notice {
                let message = crate::i18n::tr_args(
                    "{}\n\nSave this project as a Variance (.var) file.",
                    &[&notice],
                );
                let tables = self.session.sheets(SheetKind::Data);
                self.ui.dialog = Dialog::ImportSummary(dialogs::ImportSummaryState {
                    title: "Prism import".into(),
                    message,
                    tables,
                });
            }
        }
    }

    /// Prompts for a project or template path and saves the project there.
    fn save_as_dialog(&mut self, template: bool) {
        let dlg = crate::app::file_dialog(&self.session.prefs.project_folder)
            .add_filter(
                crate::i18n::tr(if template { "Template" } else { "Variance project" }),
                &[if template { "vart" } else { "var" }],
            )
            .set_file_name(if template { "Template.vart" } else { "Project.var" });
        if let Some(p) = dlg.save_file() {
            let r = self.session.save(Some(&p));
            if self.report(r).is_some() {
                self.status(crate::i18n::tr_args("Saved {}", &[&p.display()]));
                crate::prefs_store::save(&self.session.prefs);
            }
        }
    }

    /// Prompts for a path and writes an independent copy of the project.
    fn save_copy_dialog(&mut self) {
        if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
            .add_filter(crate::i18n::tr("Variance project"), &["var"])
            .set_file_name("Copy.var")
            .save_file()
        {
            let r = self.session.save_copy(&p);
            self.done(r, |()| crate::i18n::tr_args("Copy saved: {}", &[&p.display()]));
        }
    }

    /// Prompts to rename the on-disk project file, or falls back to Save As when unsaved.
    fn rename_file_dialog(&mut self, ctx: &egui::Context) {
        let Some(old) = self.session.path.clone() else {
            self.exec(ctx, Cmd::SaveAs);
            return;
        };
        if let Some(p) = rfd::FileDialog::new()
            .add_filter(crate::i18n::tr("Variance project"), &["var"])
            .set_directory(old.parent().unwrap_or(std::path::Path::new(".")))
            .set_file_name(
                old.file_name().map_or_else(String::new, |n| n.to_string_lossy().to_string()),
            )
            .save_file()
        {
            let r = self.session.rename_file(&p);
            self.done(r, |()| crate::i18n::tr_args("Renamed to {}", &[&p.display()]));
        }
    }

    /// Saves the active sheet's linked family as a `.var` project or `.vart` template.
    fn save_linked_sheets_dialog(&mut self, template: bool) {
        let Some(id) = self.session.current else { return };
        let ext = if template { "vart" } else { "var" };
        let name = self
            .session
            .project
            .sheet(id)
            .map_or_else(|| "Linked sheets".into(), |s| variance_engine::safe_file_name(&s.name));
        if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
            .add_filter(
                crate::i18n::tr(if template { "Template" } else { "Variance project" }),
                &[ext],
            )
            .set_file_name(format!("{name}.{ext}"))
            .save_file()
        {
            let r = self.session.save_family(id, &p, template);
            self.done(r, |()| crate::i18n::tr_args("Linked sheets saved: {}", &[&p.display()]));
        }
    }

    /// Saves the current project as a user example template shown in the Start window.
    fn save_example_dialog(&mut self) {
        let folder = examples_folder(self);
        let _ = std::fs::create_dir_all(&folder);
        if let Some(p) = rfd::FileDialog::new()
            .add_filter(crate::i18n::tr("Template"), &["vart"])
            .set_directory(&folder)
            .set_file_name("Example.vart")
            .save_file()
        {
            let r = variance_engine::io::project::save(&self.session.project, &p)
                .map_err(variance_engine::EngineError::from);
            self.done(r, |()| "Example saved: it is offered in the Start window".into());
        }
    }

    /// Merges sheets from another project or Prism/XML file, letting the user pick sheets when
    /// the file holds more than one.
    fn merge_project_dialog(&mut self) {
        if let Some(p) =
            project_filter(crate::app::file_dialog(&self.session.prefs.project_folder)).pick_file()
        {
            self.import_sheets_from_path(&p);
        }
    }

    /// Reads `p` and either merges its single sheet directly or opens the sheet chooser dialog.
    pub(crate) fn import_sheets_from_path(&mut self, p: &std::path::Path) {
        let opened = match variance_engine::io::project::open_with_report(p) {
            Ok(o) => o,
            Err(e) => {
                self.status(e.to_string());
                return;
            }
        };
        let file_name = p
            .file_name()
            .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().to_string());
        if opened.project.sheets.len() <= 1 {
            let ids: Vec<_> = opened.project.sheets.iter().map(|s| s.id).collect();
            let r = self.session.merge_selected(&opened.project, &ids);
            if let Some(created) = self.report(r) {
                self.status(crate::i18n::tr_args(
                    dialogs::import_sheets::imported_sheets_template(created.len()),
                    &[&created.len(), &file_name],
                ));
                if let Some(notice) = opened.import_notice {
                    let tables: Vec<_> = created
                        .iter()
                        .copied()
                        .filter(|&id| {
                            self.session
                                .project
                                .sheet(id)
                                .is_some_and(|s| s.kind() == SheetKind::Data)
                        })
                        .collect();
                    self.ui.dialog = Dialog::ImportSummary(dialogs::ImportSummaryState {
                        title: "Prism import".into(),
                        message: notice,
                        tables,
                    });
                }
            }
        } else {
            self.ui.dialog =
                Dialog::ImportSheets(Box::new(dialogs::ImportSheetsState::new(file_name, opened)));
        }
    }

    /// Opens the spreadsheet/text import wizard for `p`.
    pub(crate) fn open_tabular_import(&mut self, p: std::path::PathBuf) {
        let at = self
            .current_table()
            .and_then(|t| self.session.project.sheet(t))
            .and_then(|s| s.as_table())
            .map_or(self.ui.table.cursor, |t| crate::views::table::grid_cursor(self, t));
        self.ui.dialog =
            Dialog::Import(Box::new(dialogs::ImportState::new(p, self.current_table(), at)));
    }

    /// Handles a file dropped onto the application window.
    pub(crate) fn handle_dropped_file(&mut self, p: std::path::PathBuf) {
        if p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pzf") || e.eq_ignore_ascii_case("pzt"))
        {
            self.ui.dialog = Dialog::Message(
                "Legacy Prism file".into(),
                "Legacy binary .pzf/.pzt Prism files cannot be read directly.\n\n\
                 In GraphPad Prism, save a copy as .pzfx or .prism first."
                    .into(),
            );
        } else if is_project_or_prism_file(&p) {
            self.cmd(Cmd::OpenPath(p));
        } else if is_tabular_data_file(&p) {
            self.open_tabular_import(p);
        } else {
            let name = p
                .file_name()
                .map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().to_string());
            self.status(crate::i18n::tr_args("Unsupported file type: {}", &[&name]));
        }
    }

    /// Opens an autosave backup as an unsaved project.
    fn recover_backup(&mut self, p: std::path::PathBuf) {
        if self.session.dirty {
            self.ui.dialog = Dialog::confirm_discard(Cmd::Recover(p));
            return;
        }
        match self.session.open(&p) {
            Ok(()) => {
                // The backup is not the project file: it must be saved again.
                self.session.path = None;
                self.session.dirty = true;
                self.status("Recovered: choose File › Save As to keep this project");
            }
            Err(e) => self.ui.dialog = Dialog::Message("Recovery".into(), e.to_string()),
        }
    }

    /// Replaces the current project with the built-in demonstration project.
    fn load_demo_project(&mut self) {
        if self.session.dirty {
            self.ui.dialog = Dialog::confirm_discard(Cmd::DemoProject);
            return;
        }
        self.before_close();
        self.session.new_project();
        match self.session.load_demo() {
            Ok(()) => {
                self.ui.dialog = Dialog::None;
                self.status("Demonstration project loaded: browse the navigator to see every table type, analysis and graph");
            }
            Err(e) => {
                self.ui.dialog = Dialog::Message("Demo project".into(), e.to_string());
            }
        }
    }

    /// Handles data import, sheet/table/R/batch export, printing, Office, and mail commands.
    fn exec_export_print(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::Import => self.import_data_dialog(),
            Cmd::Export => self.export_current(ctx),
            Cmd::ExportTable => self.export_table_dialog(),
            Cmd::CheckInR => self.check_in_r_dialog(),
            Cmd::CheckInPython => self.check_in_python_dialog(),
            Cmd::ExportAllGraphs => self.export_all_graphs(),
            Cmd::ExportAllLayouts => self.export_all_layouts(),
            Cmd::Print | Cmd::PrintLinkedSheets | Cmd::PrintToPdf => {
                let what = if cmd == Cmd::PrintLinkedSheets {
                    PrintWhat::LinkedSheets
                } else {
                    PrintWhat::Sheet
                };
                let what = if self.session.current.is_none() {
                    PrintWhat::Project
                } else if self.selected_sheets().len() > 1 && cmd != Cmd::PrintLinkedSheets {
                    PrintWhat::Selection
                } else {
                    what
                };
                self.ui.dialog = Dialog::Print(PrintState { what, pdf: cmd == Cmd::PrintToPdf });
            }
            Cmd::PrinterSetup => {
                if let Err(e) = variance_engine::system::printer_settings() {
                    self.status(e.to_string());
                }
            }
            Cmd::SendToWord | Cmd::SendToPowerPoint => {
                let kind =
                    if cmd == Cmd::SendToWord { OfficeKind::Word } else { OfficeKind::PowerPoint };
                self.ui.dialog =
                    Dialog::ExportOffice(Box::new(dialogs::ExportOfficeState::new(self, kind)));
            }
            Cmd::CopySheet => self.copy_sheet(),
            Cmd::MailSheet | Cmd::MailLinkedSheets | Cmd::MailProject => {
                let (ids, project) = match cmd {
                    Cmd::MailSheet => (self.session.current.into_iter().collect::<Vec<_>>(), false),
                    Cmd::MailLinkedSheets => (self.linked_sheets(), true),
                    _ => (self.session.project.sheets.iter().map(|s| s.id).collect(), true),
                };
                if ids.is_empty() {
                    return None;
                }
                let r = self.session.send_mail(&ids, project);
                self.done(r, |p| {
                    crate::i18n::tr_args("New message started: attach {}", &[&p.display()])
                });
            }
            other => return Some(other),
        }
        None
    }

    /// Prompts for a delimited text, spreadsheet, Prism, XML or Variance file to import.
    fn import_data_dialog(&mut self) {
        let all_supported: Vec<&str> =
            DATA_EXTS.iter().chain(PROJECT_EXTS.iter()).copied().collect();
        if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
            .add_filter(crate::i18n::tr("All supported data and Prism files"), &all_supported)
            .add_filter(
                crate::i18n::tr("Text and spreadsheets (.csv, .tsv, .txt, .xlsx, .ods)"),
                DATA_EXTS,
            )
            .add_filter(
                crate::i18n::tr("Prism, XML and Variance files (.prism, .pzfx, .var)"),
                PROJECT_EXTS,
            )
            .add_filter(crate::i18n::tr("All files"), &["*"])
            .pick_file()
        {
            if is_project_or_prism_file(&p) {
                self.import_sheets_from_path(&p);
            } else {
                self.open_tabular_import(p);
            }
        }
    }

    /// Dispatches Export according to the active sheet kind.
    fn export_current(&mut self, ctx: &egui::Context) {
        match self.current() {
            Some((id, SheetKind::Graph | SheetKind::Layout)) => {
                self.ui.dialog = Dialog::Export(dialogs::ExportState::new(id));
            }
            Some((_, SheetKind::Data | SheetKind::Results)) => self.exec(ctx, Cmd::ExportTable),
            Some((id, SheetKind::Info)) => {
                let name = self
                    .session
                    .project
                    .sheet(id)
                    .map_or_else(|| "Notes".to_string(), |s| s.name.clone());
                if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
                    .add_filter(crate::i18n::tr("Text with <Info> and <Notes> sections"), &["txt"])
                    .add_filter("PDF", &["pdf"])
                    .add_filter(crate::i18n::tr("Word document"), &["docx"])
                    .set_file_name(format!("{}.txt", variance_engine::safe_file_name(&name)))
                    .save_file()
                {
                    let r = self.session.export_info(id, &p);
                    if self.report(r).is_some() {
                        self.status(crate::i18n::tr_args("Exported {}", &[&p.display()]));
                    }
                }
            }
            _ => self.status("Select a graph, layout or table to export"),
        }
    }

    /// Opens the Table Export Options dialog for the active data or results table.
    fn export_table_dialog(&mut self) {
        if let Some((id, SheetKind::Data | SheetKind::Results)) = self.current() {
            self.ui.dialog =
                Dialog::ExportTable(Box::new(dialogs::ExportTableState::new(self, id)));
        } else {
            self.status("Select a data table or results sheet to export");
        }
    }

    /// Opens the Check in R dialog for the active results sheet (run in R, open in `RStudio`, or
    /// save the script and CSV data), or explains why the sheet is not covered.
    fn check_in_r_dialog(&mut self) {
        if let Some((id, SheetKind::Results)) = self.current() {
            match CheckInRState::prepare(&self.session, id) {
                Ok(state) => self.ui.dialog = Dialog::CheckInR(Box::new(state)),
                Err(e) => self.ui.dialog = Dialog::Message("Check in R".into(), e.to_string()),
            }
        }
    }

    /// Opens the Check in Python dialog for the active results sheet.
    fn check_in_python_dialog(&mut self) {
        if let Some((id, SheetKind::Results)) = self.current() {
            match CheckInPythonState::prepare(&self.session, id) {
                Ok(state) => self.ui.dialog = Dialog::CheckInPython(Box::new(state)),
                Err(e) => self.ui.dialog = Dialog::Message("Check in Python".into(), e.to_string()),
            }
        }
    }

    /// Batch-exports all graphs and layouts (or the linked family) as PDFs into a folder.
    fn export_all_graphs(&mut self) {
        if let Some(folder) =
            crate::app::file_dialog(&self.session.prefs.export_folder).pick_folder()
        {
            let mut n = 0;
            // The graphs and layouts linked to the current sheet,
            // or of the whole project when no sheet is open.
            let fam = self.linked_sheets();
            let all: Vec<SheetId> = self
                .session
                .sheets(SheetKind::Graph)
                .into_iter()
                .chain(self.session.sheets(SheetKind::Layout))
                .filter(|id| fam.is_empty() || fam.contains(id))
                .collect();
            for id in all {
                let name = self.session.project.sheet(id).map_or_else(
                    || "graph".into(),
                    |s| s.name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_"),
                );
                let target = folder.join(format!("{name}_{}.pdf", id.0));
                if self
                    .session
                    .export_sheet(id, &target, ExportFormat::Pdf, ExportSettings::default())
                    .is_ok()
                {
                    n += 1;
                }
            }
            self.status(crate::i18n::tr_args(
                "{} graph(s) exported to {}",
                &[&n, &folder.display()],
            ));
        }
    }

    /// Batch-exports all layouts (or the linked family's layouts) as PDFs into a folder.
    fn export_all_layouts(&mut self) {
        if let Some(folder) =
            crate::app::file_dialog(&self.session.prefs.export_folder).pick_folder()
        {
            let mut n = 0;
            let fam = self.linked_sheets();
            let layouts: Vec<SheetId> = self
                .session
                .sheets(SheetKind::Layout)
                .into_iter()
                .filter(|id| fam.is_empty() || fam.contains(id))
                .collect();
            for id in layouts {
                let name = self
                    .session
                    .project
                    .sheet(id)
                    .map_or_else(|| "layout".into(), |s| variance_engine::safe_file_name(&s.name));
                if self
                    .session
                    .export_sheet(
                        id,
                        &folder.join(format!("{name}_{}.pdf", id.0)),
                        ExportFormat::Pdf,
                        ExportSettings::default(),
                    )
                    .is_ok()
                {
                    n += 1;
                }
            }
            self.status(crate::i18n::tr_args(
                "{} layout(s) exported to {}",
                &[&n, &folder.display()],
            ));
        }
    }

    /// Handles compatibility checks, scripts, and OS file-association registration.
    fn exec_file_tools(&mut self, _ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::CheckCompatibility => {
                let report = self.session.compatibility_report();
                let text = if report.is_empty() {
                    "Everything in this project can be exported to the XML exchange format."
                        .to_string()
                } else {
                    let lost: Vec<String> = report
                        .iter()
                        .map(|(template, counts)| {
                            let counts: Vec<&dyn std::fmt::Display> =
                                counts.iter().map(|n| n as &dyn std::fmt::Display).collect();
                            crate::i18n::tr_args(template, &counts)
                        })
                        .collect();
                    crate::i18n::tr_args(
                        "The XML exchange format keeps the data tables and the notes, but not:\n\n• {}",
                        &[&lost.join("\n• ")],
                    )
                };
                self.ui.dialog = Dialog::Message("XML Export Check".into(), text);
            }
            Cmd::ScriptEditor => {
                self.ui.dialog = Dialog::Script(Box::default());
            }
            Cmd::OpenScriptFile => {
                if let Some(p) = crate::app::file_dialog(&self.session.prefs.script_folder)
                    .add_filter(crate::i18n::tr("Variance script"), &["vrs", "txt"])
                    .pick_file()
                {
                    match variance_engine::io::fs::read_to_string(&p) {
                        Ok(src) => {
                            self.ui.dialog =
                                Dialog::Script(Box::new(ScriptState::with_source(src, Some(p))));
                        }
                        Err(e) => self.status(e.to_string()),
                    }
                }
            }
            Cmd::RegisterExtension => match variance_engine::system::register_extension() {
                Ok(()) => {
                    self.ui.dialog = Dialog::Message(
                        "File association".into(),
                        ".var projects and .vart templates now open with Variance.".into(),
                    );
                }
                Err(e) => {
                    self.ui.dialog = Dialog::Message("File association".into(), e.to_string());
                }
            },
            other => return Some(other),
        }
        None
    }
}
