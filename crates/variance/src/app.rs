//! Main application state and frame loop.

#[cfg(target_arch = "wasm32")]
use crate::web::rfd;

use crate::commands::Cmd;
use crate::dialogs::{Dialog, WhichTest};
use crate::i18n::tr;
use crate::icons::{self, Icon};
use crate::objects::{ObjectOp, TextStyle};
use crate::views::gallery::GalleryScope;
use crate::views::graph::GraphUi;
use crate::views::info::InfoUi;
use crate::views::table::TableUi;
use crate::views::{
    gallery, graph as graph_view, info as info_view, notes, results as results_view,
    table as table_view,
};
use crate::{inspector, menus, navigator, prefs_store, ribbon, theme};
use eframe::egui;
use std::path::PathBuf;
use std::time::Duration;
use variance_engine::Session;
use variance_engine::core::graph::Annotation;
use variance_engine::core::prefs::{Preferences, Theme};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::Tag;
use web_time::Instant;

/// How the central area is divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitMode {
    /// One sheet.
    #[default]
    Single,
    /// Two sheets side by side.
    SideBySide,
    /// Two sheets one above the other.
    Stacked,
}

/// UI state that is not part of the project.
pub struct UiState {
    /// Audio note being recorded.
    pub recorder: Option<crate::audio::Recorder>,
    /// Show the navigator (left panel).
    pub show_navigator: bool,
    /// Show the inspector (right panel).
    pub show_inspector: bool,
    /// Show the main toolbar.
    pub show_toolbar: bool,
    /// Show the bottom bar.
    pub show_status: bool,
    /// Zoom of graph and layout views.
    pub zoom: f32,
    /// Data table editor state.
    pub table: TableUi,
    /// Keystrokes and clicks that a data table handles at the next frames, to keep their order,
    /// with the Shift, Ctrl and Alt keys held when they came.
    pub late_events: Vec<(egui::Event, egui::Modifiers)>,
    /// Info sheet editor state.
    pub info: InfoUi,
    /// Graph view state.
    pub graph: GraphUi,
    /// Selected results tab.
    pub results_tab: usize,
    /// Selected results cell (row, column) for cell colors.
    pub results_cursor: (usize, usize),
    /// Open dialog.
    pub dialog: Dialog,
    /// Status message.
    pub status: String,
    /// Commands queued by widgets, executed at the end of the frame.
    pub pending: Vec<Cmd>,
    /// Time of the last automatic backup.
    pub last_autosave: Instant,
    /// Time of the last check of the files linked to data tables.
    pub last_link_check: Instant,
    /// Sheet shown at the previous frame (backup on sheet change).
    pub last_sheet: Option<SheetId>,
    /// The user confirmed quitting.
    pub quit_confirmed: bool,
    /// The user allowed the automatic scripts of the open project.
    pub scripts_allowed: bool,
    /// Gallery view instead of the sheet.
    pub gallery: Option<GalleryScope>,
    /// Division of the central area.
    pub split: SplitMode,
    /// Sheet of the second pane.
    pub split_sheet: Option<SheetId>,
    /// Rulers around graphs and layouts.
    pub rulers: bool,
    /// Alignment grid on graphs and layouts.
    pub grids: bool,
    /// Objects copied from a graph or layout.
    pub object_clipboard: Vec<Annotation>,
    /// Size of the central area at the previous frame.
    pub central_size: egui::Vec2,
    /// Expand (`true`) or collapse every navigator folder at the next frame.
    pub folders_open: Option<bool>,
    /// "Add object" commands place the object at once instead of starting a drawing tool
    /// (headless tests).
    pub place_objects_directly: bool,
    /// Text searched in the navigator.
    pub nav_search: String,
    /// Sheets selected in the navigator besides the current one (Ctrl+click, Shift+click).
    pub nav_selected: Vec<SheetId>,
    /// Number of the dialog shown, increased whenever another dialog opens.
    pub dialog_serial: u64,
    /// Kind of the dialog shown at the previous frame.
    pub last_dialog: Option<std::mem::Discriminant<Dialog>>,
    /// Answers given in "Which Test?".
    pub which_test: WhichTest,
}

/// The application.
pub struct App {
    /// Engine session.
    pub session: Session,
    /// UI state.
    pub ui: UiState,
    /// Last theme applied to the `egui::Context` so theme changes re-apply once.
    applied_theme: Option<Theme>,
    /// Window title last sent to the platform (sent again only when it changes).
    window_title: String,
    /// Screenshot requested on the command line (documentation and visual checks).
    pub capture: Option<Capture>,
}

/// A screenshot of the window, written once the interface has settled, after which the
/// application closes (`variance --screenshot file.png`).
pub struct Capture {
    /// PNG file to write.
    pub path: PathBuf,
    /// Frames drawn so far.
    pub frames: u32,
    /// The screenshot was requested.
    pub requested: bool,
}

/// Whether the user is typing in a text field, which then owns the keyboard. egui counts
/// any focused widget as wanting the keyboard, buttons included (Tab focuses them), which
/// would block the shortcuts and the typing in tables.
pub fn typing(ctx: &egui::Context) -> bool {
    ctx.memory(eframe::egui::Memory::focused)
        .is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some())
}

/// Normalizes line endings for the platform clipboard: CRLF (`\r\n`) on Windows so
/// spreadsheets and Win32 grids split pasted rows properly, and LF elsewhere.
pub fn clipboard_newlines(text: &str) -> String {
    if cfg!(windows) { format_newlines(text, "\r\n") } else { text.to_string() }
}

/// Joins lines of `text` with `eol`, stripping any existing `\r` before `\n`.
fn format_newlines(text: &str, eol: &str) -> String {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect::<Vec<_>>()
        .join(eol)
}

/// Text copied to the clipboard with the preferred decimal separator and platform line
/// endings: with a decimal comma, every numeric cell (including excluded cells ending in `*`)
/// gets a comma instead of a point.
pub fn decimal_text(text: &str, comma: bool) -> String {
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    format_decimal_text(text, comma, eol)
}

/// Formats tab-separated clipboard text with optional decimal comma and explicit line endings.
fn format_decimal_text(text: &str, comma: bool, eol: &str) -> String {
    if !comma {
        return format_newlines(text, eol);
    }
    text.split('\n')
        .map(|raw| {
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            line.split('\t')
                .map(|f| {
                    let t = f.trim();
                    let num = t.strip_suffix('*').unwrap_or(t);
                    if f.contains('.') && num.parse::<f64>().is_ok() {
                        f.replace('.', ",")
                    } else {
                        f.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join(eol)
}

/// File dialog opening in a folder of the preferences (File Locations) when it is set and
/// exists, where the system would open it otherwise.
pub fn file_dialog(folder: &str) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new();
    let path = std::path::Path::new(folder.trim());
    if !folder.trim().is_empty() && path.is_dir() { dialog.set_directory(path) } else { dialog }
}

/// Whether the file that the button of a dialog asked for has arrived, so that the dialog asks
/// for it again. Only in the browser (see `web::files`): on the desktop, the file dialogs
/// answer at once.
pub fn file_arrived() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::files::arrived_for_dialog()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// File dropped onto the window, if any.
fn dropped_file(ctx: &egui::Context) -> Option<PathBuf> {
    // The browser gives the contents of the file, not its path.
    #[cfg(target_arch = "wasm32")]
    {
        let (name, bytes) = ctx.input(|i| {
            i.raw.dropped_files.iter().find_map(|f| Some((f.name.clone(), f.bytes.clone()?)))
        })?;
        let path = PathBuf::from(name);
        variance_engine::io::fs::insert(path.clone(), bytes.to_vec());
        Some(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()))
    }
}

/// Double-click on `resp`: its second click within half a second of a click at the same place
/// (as Windows does). egui counts the clicks wherever they are made, so that a click followed
/// by a double-click elsewhere counts as a triple click and the double-click is missed.
pub fn double_clicked(resp: &egui::Response) -> bool {
    if !resp.clicked() {
        return false;
    }
    let Some(p) = resp.interact_pointer_pos() else { return false };
    let now = resp.ctx.input(|i| i.time);
    let key = egui::Id::new("variance_last_click");
    let last: Option<(f64, egui::Pos2)> = resp.ctx.data(|d| d.get_temp(key)).flatten();
    let double = last.is_some_and(|(t, q)| now - t <= 0.5 && (p - q).length() <= 6.0);
    let next: Option<(f64, egui::Pos2)> = if double { None } else { Some((now, p)) };
    resp.ctx.data_mut(|d| d.insert_temp(key, next));
    double
}

/// Automatic backups left by a previous session.
fn leftover_backups() -> Vec<PathBuf> {
    std::fs::read_dir(prefs_store::autosave_dir())
        .map(|d| {
            d.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.to_string_lossy().ends_with(".autosave.var"))
                .collect()
        })
        .unwrap_or_default()
}

impl App {
    /// Creates the application, optionally opening a file.
    pub fn new(ctx: &egui::Context, prefs: Preferences, file: Option<PathBuf>) -> Self {
        let recover = prefs.recover_unsaved;
        let show_inspector = prefs.show_inspector;
        theme::install_fonts(ctx);
        let mut app = Self {
            session: Session::new(prefs),
            ui: UiState {
                recorder: None,
                show_navigator: true,
                show_inspector,
                show_toolbar: true,
                show_status: true,
                zoom: 1.0,
                table: TableUi::default(),
                late_events: Vec::new(),
                info: InfoUi::default(),
                graph: GraphUi::default(),
                results_tab: 0,
                results_cursor: (0, 0),
                dialog: Dialog::Welcome(Box::default()),
                status: "Ready".into(),
                pending: Vec::new(),
                last_autosave: Instant::now(),
                last_link_check: Instant::now(),
                last_sheet: None,
                quit_confirmed: false,
                scripts_allowed: false,
                gallery: None,
                split: SplitMode::Single,
                split_sheet: None,
                rulers: false,
                grids: false,
                object_clipboard: Vec::new(),
                central_size: egui::vec2(1000.0, 700.0),
                folders_open: None,
                place_objects_directly: false,
                nav_search: String::new(),
                nav_selected: Vec::new(),
                dialog_serial: 0,
                last_dialog: None,
                which_test: WhichTest::default(),
            },
            applied_theme: None,
            window_title: String::new(),
            capture: None,
        };
        if let Some(f) = file {
            app.ui.pending.push(Cmd::OpenPath(f));
            app.ui.dialog = Dialog::None;
        } else if recover {
            let backups = leftover_backups();
            if !backups.is_empty() {
                app.ui.dialog = Dialog::Recovery(backups);
            }
        }
        app.apply_theme(ctx);
        crate::i18n::sync(&app.session.prefs);
        app
    }

    /// Applies the user's preferred theme whenever it differs from the currently active theme.
    fn apply_theme(&mut self, ctx: &egui::Context) {
        let theme = self.session.prefs.theme;
        if self.applied_theme == Some(theme) {
            return;
        }
        theme::apply(ctx, theme);
        self.applied_theme = Some(theme);
    }

    /// Takes the screenshot requested on the command line, then closes the window.
    fn capture(&mut self, ctx: &egui::Context) {
        let Some(c) = self.capture.as_mut() else { return };
        c.frames += 1;
        // egui only redraws on input: keep drawing until the screenshot arrives, otherwise
        // a window that receives no event (hidden, unfocused) never reaches the capture.
        ctx.request_repaint();
        // Let fonts, layout and textures settle before the screenshot.
        if c.frames == 15 && !c.requested {
            c.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            let rgba: Vec<u8> = image
                .pixels
                .iter()
                .flat_map(eframe::egui::Color32::to_srgba_unmultiplied)
                .collect();
            let [w, h] = image.size;
            match variance_engine::render::picture::encode_png_rgba(w as u32, h as u32, &rgba) {
                Some(png) => {
                    if let Err(e) = std::fs::write(&c.path, png) {
                        eprintln!("cannot write {}: {e}", c.path.display());
                    }
                }
                None => eprintln!("cannot encode the screenshot"),
            }
            self.ui.quit_confirmed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Active sheet and its kind.
    pub fn current(&self) -> Option<(SheetId, SheetKind)> {
        let id = self.session.current?;
        Some((id, self.session.project.sheet(id)?.kind()))
    }

    /// Sheets selected in the navigator: the current sheet and those added to it.
    pub fn selected_sheets(&self) -> Vec<SheetId> {
        let mut v: Vec<SheetId> = self.session.current.into_iter().collect();
        for id in &self.ui.nav_selected {
            if !v.contains(id) && self.session.project.sheet(*id).is_some() {
                v.push(*id);
            }
        }
        v
    }

    /// Queues a command to be executed at the end of the current frame.
    pub fn cmd(&mut self, c: Cmd) {
        self.ui.pending.push(c);
    }

    /// Shows a message in the status bar (and in the log file with the extended log).
    ///
    /// A fixed English message is shown in the interface language; a message built from parts
    /// is translated by its caller with [`crate::i18n::tr_args`].
    pub fn status(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.ui.status = tr(&msg).into_owned();
        if self.session.prefs.extended_log {
            prefs_store::log(&self.ui.status);
        }
    }

    /// Path of the automatic backup of the current project.
    fn backup_path(&self) -> PathBuf {
        let name = self
            .session
            .path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map_or_else(|| "Untitled".to_string(), |s| s.to_string_lossy().to_string());
        prefs_store::autosave_dir().join(format!("{name}.autosave.var"))
    }

    /// Deletes the automatic backup of the current project (saved or closed).
    pub fn discard_backup(&self) {
        let _ = std::fs::remove_file(self.backup_path());
    }

    /// Runs the "on close" scripts of the project about to be closed, if the user allowed
    /// its scripts when it was opened, and deletes its automatic backup.
    pub fn before_close(&mut self) {
        if std::mem::take(&mut self.ui.scripts_allowed) {
            self.run_project_scripts(variance_engine::ScriptTrigger::Close);
        }
        self.discard_backup();
        self.ui.graph.reset();
        self.ui.gallery = None;
    }

    /// Runs the automatic scripts of the project and shows the outcome of the last one.
    pub fn run_project_scripts(&mut self, trigger: variance_engine::ScriptTrigger) {
        let Some((name, outcome)) = self.session.run_automatic_scripts(trigger).pop() else {
            return;
        };
        let outcome = match outcome {
            Ok(report) => crate::i18n::tr_args("{}: {} command(s)", &[&name, &report.commands]),
            Err(e) => crate::i18n::tr_args("{}: error: {}", &[&name, &e]),
        };
        self.status(crate::i18n::tr_args("Project scripts: {}", &[&outcome]));
    }

    /// Returns whether at least one canvas annotation is currently selected on a graph or layout.
    fn selected_annotation(&self) -> bool {
        matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout)))
            && crate::objects::selection(self).iter().any(|t| matches!(t, Tag::Annotation(_)))
    }

    /// Processes keyboard shortcuts and clipboard events for the active sheet.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = typing(ctx);
        let mut list = Self::base_shortcuts();
        self.append_context_shortcuts(&mut list, typing);
        // egui matches shortcuts ignoring extra Shift and Alt keys: the most specific ones
        // are tried first, or Ctrl+Shift+S would save, Ctrl+Shift+W close the project…
        list.sort_by_key(|(k, _)| {
            std::cmp::Reverse(u8::from(k.modifiers.shift) + u8::from(k.modifiers.alt))
        });
        for (k, c) in list {
            if ctx.input_mut(|i| i.consume_shortcut(&k)) {
                self.cmd(c);
            }
        }
        if !typing {
            self.clipboard_events(ctx);
        }
    }

    /// Global keyboard shortcuts that stay active regardless of text-field focus.
    fn base_shortcuts() -> Vec<(egui::KeyboardShortcut, Cmd)> {
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        let ctrl_shift = M::COMMAND | M::SHIFT;
        vec![
            (K::new(M::COMMAND, Key::N), Cmd::NewProject),
            (K::new(M::COMMAND, Key::O), Cmd::Open),
            (K::new(M::COMMAND, Key::S), Cmd::Save),
            (K::new(ctrl_shift, Key::S), Cmd::SaveAs),
            (K::new(M::COMMAND, Key::W), Cmd::CloseProject),
            (K::new(M::COMMAND, Key::F4), Cmd::CloseProject),
            (K::new(M::COMMAND, Key::P), Cmd::Print),
            (K::new(ctrl_shift, Key::E), Cmd::Export),
            (K::new(M::COMMAND, Key::Q), Cmd::Quit),
            (K::new(ctrl_shift, Key::P), Cmd::SendToPowerPoint),
            (K::new(ctrl_shift, Key::W), Cmd::SendToWord),
            (K::new(ctrl_shift, Key::A), Cmd::ChangeParams),
            (K::new(M::NONE, Key::F9), Cmd::RecalcAll),
            (K::new(M::SHIFT, Key::F9), Cmd::SimulateAgain),
            (K::new(M::NONE, Key::F1), Cmd::Guide(crate::dialogs::Guide::User)),
            (K::new(M::COMMAND, Key::F), Cmd::Find),
            (K::new(M::COMMAND, Key::K), Cmd::CommandPalette),
            (K::new(M::COMMAND, Key::PageUp), Cmd::PrevSheet),
            (K::new(M::COMMAND, Key::PageDown), Cmd::NextSheet),
            (K::new(M::ALT, Key::Num1), Cmd::GotoSection(SheetKind::Data)),
            (K::new(M::ALT, Key::Num2), Cmd::GotoSection(SheetKind::Info)),
            (K::new(M::ALT, Key::Num3), Cmd::GotoSection(SheetKind::Results)),
            (K::new(M::ALT, Key::Num4), Cmd::GotoSection(SheetKind::Graph)),
            (K::new(M::ALT, Key::Num5), Cmd::GotoSection(SheetKind::Layout)),
            (K::new(M::COMMAND, Key::Minus), Cmd::ZoomOut),
            (K::new(M::COMMAND, Key::Plus), Cmd::ZoomIn),
            (K::new(M::COMMAND, Key::D), Cmd::Object(ObjectOp::Duplicate)),
            (K::new(M::COMMAND, Key::G), Cmd::Object(ObjectOp::Group)),
            (K::new(ctrl_shift, Key::G), Cmd::Object(ObjectOp::Ungroup)),
            (K::new(ctrl_shift, Key::Comma), Cmd::FontSize(-1.0)),
            (K::new(ctrl_shift, Key::Period), Cmd::FontSize(1.0)),
            (K::new(M::COMMAND, Key::Tab), Cmd::NextResultsTab(1)),
            (K::new(ctrl_shift, Key::Tab), Cmd::NextResultsTab(-1)),
        ]
    }

    /// Appends sheet- and focus-dependent keyboard shortcuts to `list`.
    fn append_context_shortcuts(
        &self,
        list: &mut Vec<(egui::KeyboardShortcut, Cmd)>,
        typing: bool,
    ) {
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        let ctrl_shift = M::COMMAND | M::SHIFT;
        let on_table = matches!(self.current(), Some((_, SheetKind::Data)));
        let on_notes = matches!(self.current(), Some((_, SheetKind::Info)));
        let on_results = matches!(self.current(), Some((_, SheetKind::Results)));
        // Ctrl+= is the subscript of the notes; elsewhere it zooms in.
        if !on_notes {
            list.push((K::new(M::COMMAND, Key::Equals), Cmd::ZoomIn));
        }
        if on_results {
            for (k, key) in [Key::Num1, Key::Num2, Key::Num3].into_iter().enumerate() {
                list.push((K::new(M::COMMAND, key), Cmd::GotoResultsTab(k)));
            }
        }
        list.push((K::new(M::COMMAND, Key::Num0), Cmd::Zoom(1.0)));
        if !typing {
            list.extend([
                (K::new(M::COMMAND, Key::Z), Cmd::Undo),
                (K::new(M::COMMAND, Key::Y), Cmd::Redo),
                (K::new(ctrl_shift, Key::Z), Cmd::Redo),
                (K::new(M::ALT, Key::Backspace), Cmd::Undo),
                (K::new(ctrl_shift, Key::D), Cmd::ExcludeValues),
                (K::new(M::COMMAND, Key::A), Cmd::SelectAll),
                (K::new(ctrl_shift, Key::V), Cmd::PasteSpecial),
                (K::new(M::COMMAND, Key::Space), Cmd::SelectColumn),
                (K::new(M::SHIFT, Key::Space), Cmd::SelectRow),
                (K::new(M::SHIFT, Key::Delete), Cmd::Cut),
                (K::new(M::COMMAND, Key::Insert), Cmd::Copy),
                (K::new(M::SHIFT, Key::Insert), Cmd::Paste),
            ]);
            if self.selected_annotation() {
                list.extend([
                    (
                        K::new(M::COMMAND, Key::B),
                        Cmd::Object(ObjectOp::ToggleStyle(TextStyle::Bold)),
                    ),
                    (
                        K::new(M::COMMAND, Key::I),
                        Cmd::Object(ObjectOp::ToggleStyle(TextStyle::Italic)),
                    ),
                    (
                        K::new(M::COMMAND, Key::U),
                        Cmd::Object(ObjectOp::ToggleStyle(TextStyle::Underline)),
                    ),
                ]);
            }
        }
        // F2 edits the cell of a table (as in a spreadsheet); elsewhere it renames the sheet.
        if !typing && !on_table {
            list.push((K::new(M::NONE, Key::F2), Cmd::RenameSheet));
        }
    }

    /// Dispatches OS clipboard events (`Copy`, `Cut`, `Paste`) for results, graph, and layout views.
    fn clipboard_events(&mut self, ctx: &egui::Context) {
        // Copy, cut and paste arrive as events; tables handle their own.
        if matches!(self.current(), Some((_, SheetKind::Results)))
            && ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)))
        {
            self.cmd(Cmd::Copy);
        }
        if matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout))) {
            let events = ctx.input(|i| i.events.clone());
            for e in events {
                match e {
                    egui::Event::Copy => self.cmd(Cmd::Copy),
                    egui::Event::Cut => self.cmd(Cmd::Cut),
                    egui::Event::Paste(_) => self.cmd(Cmd::Paste),
                    _ => {}
                }
            }
        }
    }

    /// Writes a periodic or sheet-change crash-recovery backup when the project is dirty.
    fn autosave(&mut self) {
        // The browser has no folder for it: it asks before closing the page instead.
        if cfg!(target_arch = "wasm32") {
            return;
        }
        let minutes = self.session.prefs.autosave_minutes;
        let sheet_changed = self.session.prefs.autosave_on_sheet_change
            && self.ui.last_sheet != self.session.current;
        self.ui.last_sheet = self.session.current;
        let due =
            minutes > 0 && self.ui.last_autosave.elapsed().as_secs() >= u64::from(minutes) * 60;
        if !self.session.dirty || !(due || sheet_changed) {
            return;
        }
        self.ui.last_autosave = Instant::now();
        match self.session.autosave(&prefs_store::autosave_dir()) {
            Ok(p) => self.status(crate::i18n::tr_args("Backup saved: {}", &[&p.display()])),
            Err(e) => self.status(crate::i18n::tr_args("Automatic backup failed: {}", &[&e])),
        }
    }

    /// Polls linked external data files at most once every two seconds and refreshes changes.
    fn check_links(&mut self) {
        if self.ui.last_link_check.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.ui.last_link_check = Instant::now();
        let messages = self.session.refresh_links();
        if !messages.is_empty() {
            self.status(messages.join(" · "));
        }
    }

    /// Draws one sheet in `ui`.
    fn show_sheet(&mut self, ui: &mut egui::Ui, sheet: Option<SheetId>) {
        let kind = sheet
            .and_then(|id| self.session.project.sheet(id))
            .map(variance_engine::core::Sheet::kind);
        match (sheet, kind) {
            (Some(id), Some(SheetKind::Data)) => table_view::show(ui, self, id),
            (Some(id), Some(SheetKind::Results)) => results_view::show(ui, self, id),
            (Some(id), Some(SheetKind::Graph | SheetKind::Layout)) => {
                graph_view::show(ui, self, id);
            }
            (Some(id), Some(SheetKind::Info)) => info_view::show(ui, self, id),
            _ => {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("Variance");
                        ui.label(tr("Biostatistics and scientific graphing"));
                        ui.add_space(12.0);
                        if ui.button(tr("New table…")).clicked() {
                            self.cmd(Cmd::NewTableDialog);
                        }
                        if ui.button(tr("Open a project…")).clicked() {
                            self.cmd(Cmd::Open);
                        }
                        if ui.button(tr("Open the demonstration project")).clicked() {
                            self.cmd(Cmd::DemoProject);
                        }
                    });
                });
            }
        }
    }

    /// Status bar: sheet navigation, position in the sheet, state badges, messages, zoom.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = theme::ui_palette(ui);
        // The zoom takes its place on the right first: a long message is cut before it (and
        // shown whole in a tooltip).
        let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            self.status_zoom(ui, p);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                self.status_navigation(ui, p);
                self.status_sheet_summary(ui, p);
                if !self.ui.status.is_empty() {
                    ui.label(egui::RichText::new("│").size(11.5).color(p.border_strong));
                    let message = egui::RichText::new(tr(&self.ui.status).as_ref());
                    ui.add(egui::Label::new(message.size(11.5).color(p.text_weak)).truncate());
                }
            });
        });
    }

    /// Small clickable icon button inside the status bar.
    fn status_icon_button(
        ui: &mut egui::Ui,
        p: &'static theme::Palette,
        icon: Icon,
        tip: &str,
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, 18.0), egui::Sense::click());
        let bg = if resp.hovered() {
            ui.painter().rect_filled(rect, 3.0, p.hover);
            p.hover
        } else {
            p.chrome
        };
        icon.paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0)),
            p,
            bg,
            true,
        );
        resp.on_hover_text(tip).clicked()
    }

    /// Sheet-navigation buttons, section jump icons, sheet chooser, and linked-sheet menu.
    fn status_navigation(&mut self, ui: &mut egui::Ui, p: &'static theme::Palette) {
        if Self::status_icon_button(
            ui,
            p,
            Icon::ChevronLeft,
            tr("Previous sheet (Ctrl+PgUp)").as_ref(),
        ) {
            self.cmd(Cmd::PrevSheet);
        }
        if Self::status_icon_button(
            ui,
            p,
            Icon::ChevronRight,
            tr("Next sheet (Ctrl+PgDn)").as_ref(),
        ) {
            self.cmd(Cmd::NextSheet);
        }
        ui.label(egui::RichText::new("│").size(11.5).color(p.border_strong));
        // One button per section: goes to its first sheet (the active section is marked).
        let current_kind = self.current().map(|(_, k)| k);
        for kind in SheetKind::ALL {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 18.0), egui::Sense::click());
            let on = current_kind == Some(kind);
            let bg = if on {
                ui.painter().rect_filled(rect, 3.0, p.selection);
                p.selection
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, 3.0, p.hover);
                p.hover
            } else {
                p.chrome
            };
            icons::sheet_icon(kind).paint(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0)),
                p,
                bg,
                !self.session.sheets(kind).is_empty(),
            );
            let tip =
                crate::i18n::tr_args("Go to the {} section", &[&crate::i18n::section_name(kind)]);
            if resp.on_hover_text(tip).clicked() {
                self.cmd(Cmd::GotoSection(kind));
            }
        }
        // Sheet chooser of the active section, and the sheets linked to the active one.
        let Some((id, kind)) = self.current() else { return };
        let name = self.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
        let mut goto = None;
        theme::combo_box("status_sheet")
            .selected_text(egui::RichText::new(name).size(11.5))
            .width(170.0)
            .show_ui(ui, |ui| {
                for s in self.session.sheets(kind) {
                    let n =
                        self.session.project.sheet(s).map_or_else(String::new, |x| x.name.clone());
                    if ui.selectable_label(s == id, n).clicked() {
                        goto = Some(s);
                    }
                }
            });
        let links = navigator::linked(self, id);
        if let Some(g) = self.status_linked_menu(ui, p, &links).or(goto) {
            self.cmd(Cmd::Goto(g));
        }
    }

    /// Linked-sheets popup button in the status bar; returns the chosen target sheet, if any.
    fn status_linked_menu(
        &self,
        ui: &mut egui::Ui,
        p: &'static theme::Palette,
        links: &[SheetId],
    ) -> Option<SheetId> {
        let mut goto = None;
        let r = ui
            .add_enabled_ui(!links.is_empty(), |ui| {
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(22.0, 18.0), egui::Sense::click());
                let bg = if resp.hovered() {
                    ui.painter().rect_filled(rect, 3.0, p.hover);
                    p.hover
                } else {
                    p.chrome
                };
                Icon::OpenLink.paint(
                    ui.painter(),
                    egui::Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0)),
                    p,
                    bg,
                    ui.is_enabled(),
                );
                resp
            })
            .inner
            .on_hover_text(
                tr("Go to a linked sheet (its data, analyses, graphs, layouts)").as_ref(),
            );
        egui::Popup::menu(&r).show(|ui| {
            menus::widgets::style_menu(ui);
            for l in links {
                if let Some(s) = self.session.project.sheet(*l)
                    && menus::widgets::action_row(
                        ui,
                        true,
                        menus::widgets::Leading::Icon(icons::sheet_icon(s.kind())),
                        &format!("{} - {}", crate::i18n::section_name(s.kind()), s.name),
                        "",
                    )
                {
                    goto = Some(*l);
                }
            }
        });
        goto
    }

    /// Active sheet icon, cursor coordinates, status badges, and attachment shortcut.
    fn status_sheet_summary(&mut self, ui: &mut egui::Ui, p: &'static theme::Palette) {
        let Some((id, kind)) = self.current() else { return };
        let small = |t: String| egui::RichText::new(t).size(11.5);
        let badge = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
            ui.label(egui::RichText::new(text).size(11.0).color(color).strong());
        };
        let sheet = self.session.project.sheet(id);
        icons::show(ui, icons::sheet_icon(kind), 14.0);
        let name = sheet.map_or_else(String::new, |s| s.name.clone());
        ui.label(small(format!("{}  ·  {name}", crate::i18n::section_name(kind))).color(p.text));
        if let Some(t) = sheet.and_then(|s| s.as_table()) {
            let rows_txt = crate::i18n::tr_args(
                "{}  ·  {} rows used",
                &[&table_view::cursor_label(self, t), &t.used_rows()],
            );
            ui.label(small(rows_txt).color(p.text_weak));
            if t.link.is_some() {
                badge(ui, tr("LINKED").as_ref(), p.green);
            }
        }
        if sheet.is_some_and(|s| s.frozen) {
            badge(ui, tr("LOCKED").as_ref(), p.blue);
        }
        if sheet.and_then(|s| s.as_results()).is_some_and(|r| r.orphaned) {
            badge(ui, tr("ORPHANED").as_ref(), p.orange);
        }
        let attached = self.session.project.attachments.iter().filter(|a| a.sheet == id).count();
        if attached > 0 {
            let r = icons::show(ui, Icon::Attach, 14.0).interact(egui::Sense::click());
            let tip = crate::i18n::tr_args("{} attached file(s) and voice memo(s)", &[&attached]);
            if r.on_hover_text(tip).clicked() {
                self.cmd(Cmd::AttachFile);
            }
        }
    }

    /// Zoom percentage, slider, and +/- buttons for graph and layout views, from right to left.
    fn status_zoom(&mut self, ui: &mut egui::Ui, p: &'static theme::Palette) {
        let canvas = matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout)));
        ui.add_enabled_ui(canvas, |ui| {
            ui.label(
                egui::RichText::new(format!("{:.0} %", self.ui.zoom * 100.0))
                    .size(11.5)
                    .color(p.text_weak),
            );
            if Self::status_icon_button(ui, p, Icon::ZoomIn, tr("Zoom in (Ctrl+=)").as_ref()) {
                self.cmd(Cmd::ZoomIn);
            }
            let mut pct = self.ui.zoom * 100.0;
            ui.spacing_mut().slider_width = 110.0;
            if ui
                .add(egui::Slider::new(&mut pct, 10.0..=400.0).logarithmic(true).show_value(false))
                .on_hover_text("Zoom")
                .changed()
            {
                self.ui.zoom = pct / 100.0;
            }
            if Self::status_icon_button(ui, p, Icon::ZoomOut, tr("Zoom out (Ctrl+-)").as_ref()) {
                self.cmd(Cmd::ZoomOut);
            }
        });
    }

    /// Sheet chooser of the second pane.
    fn second_pane(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let name = self
                .ui
                .split_sheet
                .and_then(|id| self.session.project.sheet(id))
                .map_or_else(|| tr("Choose a sheet").into_owned(), |s| s.name.clone());
            theme::combo_box("split_sheet").selected_text(name).width(220.0).show_ui(ui, |ui| {
                for s in &self.session.project.sheets {
                    ui.selectable_value(
                        &mut self.ui.split_sheet,
                        Some(s.id),
                        format!("{} - {}", crate::i18n::section_name(s.kind()), s.name),
                    );
                }
            });
            if ui.small_button("✖").on_hover_text(tr("Back to a single sheet").as_ref()).clicked()
            {
                self.ui.split = SplitMode::Single;
            }
        });
        let second = self.ui.split_sheet;
        ui.push_id("second_pane", |ui| self.show_sheet(ui, second));
    }

    /// Applies preferences, handles close requests, and lays out the outer chrome panels.
    fn show_chrome(&mut self, ctx: &egui::Context, p: &'static theme::Palette) {
        let chrome = egui::Frame::new().fill(p.chrome);
        egui::TopBottomPanel::top("menu_bar")
            .frame(chrome.inner_margin(egui::Margin { left: 8, right: 8, top: 3, bottom: 0 }))
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    menus::show(ui, self);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ribbon::corner(ui, self);
                    });
                });
            });
        if self.ui.show_toolbar {
            egui::TopBottomPanel::top("ribbon")
                .frame(chrome.inner_margin(egui::Margin { left: 8, right: 8, top: 2, bottom: 3 }))
                .show(ctx, |ui| ribbon::show(ui, self));
        }
        if self.ui.show_status {
            egui::TopBottomPanel::bottom("status")
                .frame(chrome.inner_margin(egui::Margin::symmetric(8, 2)))
                .show(ctx, |ui| self.status_bar(ui));
        }
        let side = egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(8, 8));
        if self.ui.show_navigator {
            egui::SidePanel::left("navigator")
                .resizable(true)
                .default_width(236.0)
                .frame(side)
                .show(ctx, |ui| navigator::show(ui, self));
        }
        if self.ui.show_inspector {
            egui::SidePanel::right("inspector")
                .resizable(true)
                .default_width(300.0)
                .frame(side.inner_margin(egui::Margin::symmetric(10, 8)))
                .show(ctx, |ui| inspector::show(ui, self));
        }
    }

    /// Renders the central gallery, single sheet, or split view and returns its bounding rectangle.
    fn show_central_panel(
        &mut self,
        ctx: &egui::Context,
        p: &'static theme::Palette,
    ) -> egui::Rect {
        let mut central = egui::Rect::NOTHING;
        // Graphs and layouts lie on a light gray desk; tables, results and notes on white.
        let desk = matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout)))
            || self.ui.gallery.is_some();
        let fill = if desk {
            if p.dark {
                egui::Color32::from_rgb(18, 20, 23)
            } else {
                egui::Color32::from_rgb(236, 238, 241)
            }
        } else {
            p.surface
        };
        let flush_table = self.ui.gallery.is_none()
            && self.ui.split == SplitMode::Single
            && matches!(self.current(), Some((_, SheetKind::Data)));
        let margin = if flush_table { egui::Margin::ZERO } else { egui::Margin::same(6) };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(fill).inner_margin(margin))
            .show(ctx, |ui| {
                self.ui.central_size = ui.available_size();
                central = ui.max_rect();
                if let Some(scope) = self.ui.gallery {
                    gallery::show(ui, self, scope);
                    return;
                }
                let current = self.session.current;
                match self.ui.split {
                    SplitMode::Single => self.show_sheet(ui, current),
                    SplitMode::SideBySide => {
                        ui.columns(2, |cols| {
                            cols[0].push_id("first_pane", |ui| self.show_sheet(ui, current));
                            self.second_pane(&mut cols[1]);
                        });
                    }
                    SplitMode::Stacked => {
                        let h = ui.available_height() / 2.0 - 4.0;
                        ui.allocate_ui(egui::vec2(ui.available_width(), h), |ui| {
                            ui.set_min_height(h);
                            ui.push_id("first_pane", |ui| self.show_sheet(ui, current));
                        });
                        ui.separator();
                        self.second_pane(ui);
                    }
                }
            });
        central
    }

    /// Shows a translucent hint while files are dragged over the window and opens dropped files.
    fn handle_file_drop(&mut self, ctx: &egui::Context, p: &'static theme::Palette) {
        let can_accept = matches!(self.ui.dialog, Dialog::None | Dialog::Welcome(_));
        if !can_accept {
            return;
        }
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering {
            let rect = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("file_drop_overlay"),
            ));
            painter.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(110));
            let box_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(380.0, 84.0));
            painter.rect(
                box_rect,
                6.0,
                p.panel,
                egui::Stroke::new(1.5, p.accent),
                egui::StrokeKind::Inside,
            );
            painter.text(
                box_rect.center(),
                egui::Align2::CENTER_CENTER,
                tr("Drop file to open or import"),
                theme::semibold(15.0),
                p.text,
            );
        }
        if let Some(path) = dropped_file(ctx) {
            ctx.request_repaint();
            self.handle_dropped_file(path);
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        table_view::keep_order(self, ctx, raw);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::i18n::sync(&self.session.prefs);
        self.apply_theme(ctx);
        theme::remember_screen(ctx);
        // Tooltips can be turned off (View preferences).
        let delay = if self.session.prefs.tooltips {
            egui::style::Interaction::default().tooltip_delay
        } else {
            f32::INFINITY
        };
        if ctx.style().interaction.tooltip_delay != delay {
            ctx.style_mut(|s| s.interaction.tooltip_delay = delay);
        }
        variance_engine::core::table::MONTH_FIRST.store(
            self.session.prefs.date_order == variance_engine::core::prefs::DateOrder::MonthDay,
            std::sync::atomic::Ordering::Relaxed,
        );
        #[cfg(target_arch = "wasm32")]
        crate::web::files::receive(self, ctx);
        self.shortcuts(ctx);
        // Window close request with unsaved changes.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.session.dirty && !self.ui.quit_confirmed {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.ui.dialog = Dialog::confirm_quit();
            } else {
                self.before_close();
            }
        }
        let p = theme::palette(ctx);
        self.show_chrome(ctx, p);
        let central = self.show_central_panel(ctx, p);
        if self.ui.gallery.is_none() {
            notes::show(ctx, self, central);
        }
        crate::dialogs::show(ctx, self);
        self.handle_file_drop(ctx, p);
        let pending = std::mem::take(&mut self.ui.pending);
        for c in pending {
            self.exec(ctx, c);
        }
        self.check_links();
        self.autosave();
        #[cfg(target_arch = "wasm32")]
        crate::web::files::deliver(self, ctx);
        self.capture(ctx);
        let title = format!("{} - Variance", self.session.title());
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_text_formats_numbers_excluded_and_crlf() {
        let input = "-9\t4.292\t2.886*\n-8.5\t1.5e-3\tControl v1.2";
        assert_eq!(
            format_decimal_text(input, true, "\r\n"),
            "-9\t4,292\t2,886*\r\n-8,5\t1,5e-3\tControl v1.2"
        );
        assert_eq!(
            format_decimal_text(input, false, "\r\n"),
            "-9\t4.292\t2.886*\r\n-8.5\t1.5e-3\tControl v1.2"
        );
        // Existing CRLF is not doubled to \r\r\n.
        assert_eq!(format_newlines("a\r\nb\nc", "\r\n"), "a\r\nb\r\nc");
    }
}
