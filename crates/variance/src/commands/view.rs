//! View, navigation, theme, gallery, tools, and help commands.

use super::Cmd;
use crate::app::{App, SplitMode};
use crate::dialogs::{self, CharMap, Dialog, Guide};
use crate::views::gallery::GalleryScope;
use eframe::egui;
use variance_engine::core::SheetKind;

impl App {
    /// Handles View, navigation, appearance, tool, and help commands; returns `Some(cmd)` if unhandled.
    pub(super) fn exec_view(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        let cmd = self.exec_view_panels(ctx, cmd)?;
        self.exec_tools_help(ctx, cmd)
    }

    /// Handles zoom, panels, rulers/grids, gallery, split view, and sheet/tab navigation.
    fn exec_view_panels(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::ZoomIn => self.ui.zoom = (self.ui.zoom * 1.25).min(10.0),
            Cmd::ZoomOut => self.ui.zoom = (self.ui.zoom / 1.25).max(0.1),
            Cmd::Zoom(z) => self.ui.zoom = z,
            Cmd::ZoomFit => {
                if let Some(dl) = self.session.current.and_then(|id| self.session.render(id)) {
                    let kind = self.current().map(|(_, k)| k);
                    let (sheet, _) = crate::views::graph::sheet_of(self, &dl, kind);
                    let avail = self.ui.central_size;
                    let z = ((avail.x - 60.0) / sheet.x).min((avail.y - 80.0) / sheet.y);
                    self.ui.zoom = z.clamp(0.1, 10.0);
                }
            }
            Cmd::ToggleNavigator => self.ui.show_navigator = !self.ui.show_navigator,
            Cmd::ToggleInspector => {
                // The choice is remembered for the next sessions.
                self.ui.show_inspector = !self.ui.show_inspector;
                self.session.prefs.show_inspector = self.ui.show_inspector;
                crate::prefs_store::save(&self.session.prefs);
            }
            Cmd::ToggleToolbar => self.ui.show_toolbar = !self.ui.show_toolbar,
            Cmd::ToggleStatus => self.ui.show_status = !self.ui.show_status,
            Cmd::ToggleRulers => self.ui.rulers = !self.ui.rulers,
            Cmd::ToggleGrids => self.ui.grids = !self.ui.grids,
            Cmd::ToggleRowTitles => self.ui.table.hide_row_titles = !self.ui.table.hide_row_titles,
            Cmd::Gallery => {
                self.ui.gallery = match self.ui.gallery {
                    Some(_) => None,
                    None => Some(GalleryScope::Section(
                        self.current().map_or(SheetKind::Graph, |(_, k)| k),
                    )),
                };
            }
            Cmd::LinkedSheetsGallery => {
                if let Some(id) = self.session.current {
                    self.ui.gallery = Some(GalleryScope::LinkedSheets(id));
                }
            }
            Cmd::RestoreAlerts => {
                self.session.prefs.suppressed_alerts.clear();
                crate::prefs_store::save(&self.session.prefs);
                self.status("Suppressed alerts restored");
            }
            Cmd::GotoSection(k) => {
                if let Some(first) = self.session.sheets(k).first() {
                    self.session.current = Some(*first);
                }
            }
            Cmd::Goto(id) => {
                self.session.current = Some(id);
                self.ui.results_tab = 0;
                self.ui.graph.selected = None;
            }
            Cmd::PrevSheet | Cmd::NextSheet => {
                if let Some(id) = self
                    .session
                    .current
                    .and_then(|c| self.session.project.neighbor(c, cmd == Cmd::NextSheet))
                {
                    self.exec(ctx, Cmd::Goto(id));
                }
            }
            Cmd::GotoResultsTab(i) => self.ui.results_tab = i,
            Cmd::NextResultsTab(d) => {
                let n = self
                    .current()
                    .and_then(|(id, _)| {
                        self.session
                            .project
                            .sheet(id)?
                            .as_results()?
                            .book
                            .as_ref()
                            .map(|b| b.tabs.len())
                    })
                    .unwrap_or(0);
                if n > 0 {
                    self.ui.results_tab =
                        ((self.ui.results_tab as i32 + d).rem_euclid(n as i32)) as usize;
                }
            }
            Cmd::Split(mode) => {
                self.ui.split = mode;
                if mode != SplitMode::Single && self.ui.split_sheet.is_none() {
                    self.ui.split_sheet =
                        self.session.current.and_then(|c| self.session.project.neighbor(c, true));
                }
            }
            other => return Some(other),
        }
        None
    }

    /// Handles theme selection, navigator folders, calculators, guides, character map, and help.
    fn exec_tools_help(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::SetTheme(theme) => {
                self.session.prefs.theme = theme;
                crate::prefs_store::save(&self.session.prefs);
            }
            Cmd::SetLanguage(language) => {
                self.session.prefs.language = language;
                crate::i18n::sync(language);
                match language {
                    variance_engine::core::prefs::Language::English => {
                        self.session.prefs.guide_english = true;
                    }
                    variance_engine::core::prefs::Language::French => {
                        self.session.prefs.guide_english = false;
                    }
                    variance_engine::core::prefs::Language::System => {
                        self.session.prefs.guide_english =
                            !variance_engine::system::system_language_is_french();
                    }
                }
                crate::prefs_store::save(&self.session.prefs);
            }
            Cmd::ExpandFolders(open) => self.ui.folders_open = Some(open),
            Cmd::ToggleCombinedFolder => {
                self.session.prefs.combined_folder = !self.session.prefs.combined_folder;
                crate::prefs_store::save(&self.session.prefs);
            }
            Cmd::CharMap(set) => self.ui.dialog = Dialog::CharMap(CharMap::new(set)),
            Cmd::FloatingNote(color) => {
                if let Some(id) = self.session.current {
                    crate::views::notes::add(self, id, color);
                }
            }
            Cmd::AttachFile => self.ui.dialog = Dialog::Attachments,
            Cmd::EquationsDialog => {
                let st = dialogs::EquationsState::new(self, None);
                self.ui.dialog = Dialog::Equations(Box::new(st));
            }
            Cmd::Calculators => {
                self.ui.dialog = Dialog::Calculators(Box::default());
            }
            Cmd::Guide(g) => {
                use crate::guide::{GuideState, Lang};
                let lang = if self.session.prefs.guide_english { Lang::En } else { Lang::Fr };
                let start = match g {
                    Guide::User => Some("00"),
                    Guide::Statistics => Some("10"),
                    Guide::CurveFitting => Some("17"),
                    _ => None,
                };
                match start {
                    Some(file) => {
                        self.ui.dialog = Dialog::Manual(Box::new(GuideState::at(lang, file)));
                    }
                    None => self.ui.dialog = Dialog::Guide(g),
                }
            }
            Cmd::Help => self.exec(ctx, Cmd::Guide(Guide::User)),
            Cmd::Shortcuts => self.ui.dialog = Dialog::Shortcuts,
            Cmd::About => self.ui.dialog = Dialog::About,
            Cmd::CommandPalette => {
                self.ui.dialog =
                    Dialog::CommandPalette(Box::new(dialogs::CommandPaletteState::open()));
            }
            Cmd::CheckUpdates => {
                self.ui.dialog = Dialog::Updates(Box::new(dialogs::UpdatesState::start()));
            }
            other => return Some(other),
        }
        None
    }
}
