//! Navigator (left panel): sections of the project (optionally data tables with their
//! results), families, linked sheets and their context menu.

use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::icons::{self, Icon};
use crate::paint::c32;
use crate::theme;
use eframe::egui::collapsing_header::CollapsingState;
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{self, Align2, FontId, Rect, Sense};
use variance_engine::core::style::Highlight;
use variance_engine::core::{SheetId, SheetKind};

/// A sheet dragged from the navigator: dropped on another sheet of its section, it moves
/// there; a graph dropped on a layout is placed on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavDrag(pub SheetId);

/// Sheets linked to a sheet (its inputs and the sheets using it).
pub fn linked(app: &App, id: SheetId) -> Vec<SheetId> {
    let mut v: Vec<SheetId> = app
        .session
        .project
        .sheet(id)
        .map(variance_engine::core::Sheet::references)
        .unwrap_or_default();
    v.extend(app.session.project.dependents(id));
    v.retain(|x| *x != id);
    v.sort();
    v.dedup();
    v
}

/// Renders the right-click context menu for a sheet row in the project navigator.
fn sheet_menu(ui: &mut egui::Ui, app: &mut App, id: SheetId, kind: SheetKind) {
    use crate::menus::widgets::{
        Leading, check, item, plain, sep, style_menu, submenu, swatch_item,
    };
    style_menu(ui);
    let links = linked(app, id);
    submenu(ui, !links.is_empty(), Leading::Icon(Icon::LinkedSheets), "Open Linked Sheet", |ui| {
        for l in links {
            if let Some(s) = app.session.project.sheet(l) {
                let label = format!("{} - {}", s.kind().section(), s.name);
                item(ui, app, icons::sheet_icon(s.kind()), &label, "", Cmd::Goto(l));
            }
        }
    });
    item(ui, app, Icon::Text, "Rename Sheet", "F2", Cmd::RenameSheet);
    submenu(ui, true, Leading::Icon(Icon::Highlight), "Color Tag", |ui| {
        for h in Highlight::SHEET {
            swatch_item(ui, app, h.color(), h.label(), Cmd::Highlight(h));
        }
    });
    item(ui, app, Icon::Freeze, "Lock / Unlock Sheet", "", Cmd::FreezeSheet);
    item(ui, app, Icon::Export, "Export…", "Ctrl+Shift+E", Cmd::Export);
    item(ui, app, Icon::Print, "Print…", "Ctrl+P", Cmd::Print);
    item(ui, app, Icon::Delete, "Delete Sheets…", "", Cmd::DeleteSheet);
    item(ui, app, Icon::Sort, "Sort Sheets…", "", Cmd::ReorderSheets);
    sep(ui);
    item(ui, app, Icon::Duplicate, "Duplicate Sheet", "", Cmd::DuplicateSheet);
    item(ui, app, Icon::LinkedSheets, "Duplicate Linked Sheets…", "", Cmd::DuplicateLinkedSheets);
    item(
        ui,
        app,
        Icon::RepeatOnTable,
        "Reuse the Analyses and Graphs of Another Table…",
        "",
        Cmd::RepeatOnTable,
    );
    item(ui, app, Icon::Copy, "Copy Linked Sheets with an Empty Table…", "", Cmd::CopyLinkedSheets);
    if kind == SheetKind::Data || kind == SheetKind::Results {
        sep(ui);
        item(ui, app, Icon::GraphSheet, "New Graph of These Data", "", Cmd::NewGraph);
        item(ui, app, Icon::Analyze, "New Analysis…", "", Cmd::AnalyzeDialog);
    }
    sep(ui);
    item(ui, app, Icon::Note, "Sticky Note", "", Cmd::FloatingNote(Highlight::Yellow));
    item(ui, app, Icon::Attach, "Attachments and Voice Memos…", "", Cmd::AttachFile);
    sep(ui);
    plain(ui, app, "Expand All", "", Cmd::ExpandFolders(true));
    plain(ui, app, "Collapse All", "", Cmd::ExpandFolders(false));
    let combined = app.session.prefs.combined_folder;
    check(ui, app, combined, "Group Results with Their Table", "", Cmd::ToggleCombinedFolder);
}

/// Geometry and state of one rendered sheet row in the navigator.
struct SheetRow {
    /// Identifier of the sheet represented by this row.
    id: SheetId,
    /// Section kind of the sheet.
    kind: SheetKind,
    /// Allocated screen rectangle of the row.
    rect: Rect,
    /// Indentation depth (1 for results nested under their data table).
    depth: usize,
    /// Whether this row is the active sheet.
    current: bool,
    /// Whether this row is part of the navigator selection.
    selected: bool,
    /// Active UI palette.
    palette: &'static theme::Palette,
}

/// One sheet: icon and name on a full-width row; the active sheet is highlighted with the
/// accent color. Highlight colors, frozen state and floating notes appear as small marks.
fn sheet_row(ui: &mut egui::Ui, app: &mut App, id: SheetId, depth: usize) {
    let Some(sheet) = app.session.project.sheet(id) else { return };
    let palette = theme::ui_palette(ui);
    let kind = sheet.kind();
    let current = app.session.current == Some(id);
    let selected = current || app.ui.nav_selected.contains(&id);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::click_and_drag());
    let row = SheetRow { id, kind, rect, depth, current, selected, palette };
    let (name, tip) = paint_sheet_row(ui, sheet, &row, resp.hovered());
    handle_sheet_drag(ui, app, &row, &name, &resp);
    let resp = resp.on_hover_text(tip);
    record_nav_row(id, resp.rect);
    handle_sheet_click(ui, app, &row, &resp);
}

/// Paints the background, icon, badges, and truncated name of one sheet row, returning `(name, tooltip)`.
fn paint_sheet_row(
    ui: &egui::Ui,
    sheet: &variance_engine::core::Sheet,
    row: &SheetRow,
    hovered: bool,
) -> (String, String) {
    let p = row.palette;
    let rect = row.rect;
    let bg = if row.selected {
        p.selection
    } else if hovered {
        p.hover
    } else {
        p.panel
    };
    if row.selected || hovered {
        ui.painter().rect_filled(rect, 3.0, bg);
    }
    if row.current {
        let bar = Rect::from_min_size(
            rect.left_top() + egui::vec2(0.0, 4.0),
            egui::vec2(2.5, rect.height() - 8.0),
        );
        ui.painter().rect_filled(bar, 1.0, p.accent);
    }
    let x = rect.left() + 10.0 + row.depth as f32 * 16.0;
    let icon_rect =
        Rect::from_center_size(egui::pos2(x + 7.0, rect.center().y), egui::vec2(14.5, 14.5));
    icons::sheet_icon(row.kind).paint(ui.painter(), icon_rect, p, bg, true);
    // Marks at the right: highlight color, frozen, floating notes.
    let mut right = rect.right() - 8.0;
    if let Some(c) = sheet.highlight.color() {
        ui.painter().circle_filled(egui::pos2(right - 4.0, rect.center().y), 3.5, c32(c));
        right -= 14.0;
    }
    if sheet.frozen {
        let r = Rect::from_center_size(
            egui::pos2(right - 6.0, rect.center().y),
            egui::vec2(12.0, 12.0),
        );
        Icon::Freeze.paint(ui.painter(), r, p, bg, true);
        right -= 16.0;
    }
    let notes = sheet.notes.len();
    if notes > 0 {
        let r = Rect::from_center_size(
            egui::pos2(right - 6.0, rect.center().y),
            egui::vec2(12.0, 12.0),
        );
        Icon::Note.paint(ui.painter(), r, p, bg, true);
        right -= 16.0;
    }
    let failed = sheet.as_results().is_some_and(|r| r.error.is_some() || r.orphaned);
    let color = if failed { p.red } else { p.text };
    let left = x + 20.0;
    let font_id = if row.current { theme::semibold(12.5) } else { FontId::proportional(12.5) };
    let mut job = LayoutJob::single_section(
        sheet.name.clone(),
        TextFormat { font_id, color, italics: sheet.frozen, ..Default::default() },
    );
    job.wrap = TextWrapping {
        max_width: (right - left).max(20.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = ui.fonts(|f| f.layout_job(job));
    let pos = egui::pos2(left, rect.center().y - galley.size().y / 2.0);
    let name = sheet.name.clone();
    ui.painter().galley(pos, galley, color);
    let mut tip = format!("{} - {name}", crate::i18n::section_name(row.kind));
    if notes > 0 {
        tip.push('\n');
        tip.push_str(&crate::i18n::tr_args("{} sticky note(s)", &[&notes]));
    }
    if failed {
        tip.push('\n');
        tip.push_str(&tr("The analysis could not be computed (see the results sheet)"));
    }
    (name, tip)
}

/// Handles drag-and-drop reordering of sheets within the same section.
fn handle_sheet_drag(
    ui: &egui::Ui,
    app: &mut App,
    row: &SheetRow,
    name: &str,
    resp: &egui::Response,
) {
    let rect = row.rect;
    // Drag and drop: reorder the sheets of a section, place graphs on layouts.
    if resp.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), NavDrag(row.id));
    }
    if resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            egui::Area::new(egui::Id::new("navigator_drag_label"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pos + egui::vec2(14.0, 6.0))
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(name));
                });
        }
    }
    let same_section = |src: SheetId, app: &App| {
        src != row.id && app.session.project.sheet(src).is_some_and(|s| s.kind() == row.kind)
    };
    let below =
        |ui: &egui::Ui| ui.ctx().pointer_interact_pos().is_some_and(|p| p.y > rect.center().y);
    if let Some(src) = resp.dnd_hover_payload::<NavDrag>()
        && same_section(src.0, app)
    {
        let y = if below(ui) { rect.bottom() } else { rect.top() };
        ui.painter().line_segment(
            [egui::pos2(rect.left() + 4.0, y), egui::pos2(rect.right() - 4.0, y)],
            egui::Stroke::new(2.0, row.palette.accent),
        );
    }
    if let Some(src) = resp.dnd_release_payload::<NavDrag>()
        && same_section(src.0, app)
    {
        let ids = app.session.sheets(row.kind);
        if let (Some(from), Some(to)) =
            (ids.iter().position(|&i| i == src.0), ids.iter().position(|&i| i == row.id))
        {
            // Final position of the moved sheet: before or after the row it is dropped on.
            let after = below(ui);
            let target = match (from < to, after) {
                (true, false) => to - 1,
                (false, true) => to + 1,
                // Moving down after the row, or up before it.
                (true, true) | (false, false) => to,
            };
            if target != from
                && let Err(e) = app.session.move_sheet(src.0, target as i32 - from as i32)
            {
                app.status(e.to_string());
            }
        }
    }
}

/// Handles click selection (plain, Ctrl, Shift), double-click rename, and context menu.
fn handle_sheet_click(ui: &egui::Ui, app: &mut App, row: &SheetRow, resp: &egui::Response) {
    if resp.clicked() {
        let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
        if ctrl {
            // Ctrl+click: adds the sheet to the selection, or takes it out.
            if row.current {
                if let Some(next) = app.ui.nav_selected.pop() {
                    app.cmd(Cmd::Goto(next));
                }
            } else if let Some(k) = app.ui.nav_selected.iter().position(|s| *s == row.id) {
                app.ui.nav_selected.remove(k);
            } else {
                app.ui.nav_selected.push(row.id);
            }
        } else if shift && app.session.current.is_some() {
            // Shift+click: the sheets of the section from the current one to this one.
            let list = app.session.project.sheets_of(row.kind);
            let a = app.session.current.and_then(|c| list.iter().position(|s| *s == c));
            let b = list.iter().position(|s| *s == row.id);
            if let (Some(a), Some(b)) = (a, b) {
                app.ui.nav_selected = list[a.min(b)..=a.max(b)].to_vec();
            }
        } else {
            app.ui.nav_selected.clear();
            app.cmd(Cmd::Goto(row.id));
        }
        app.ui.gallery = None;
    }
    if crate::app::double_clicked(resp) {
        app.cmd(Cmd::RenameSheet);
    }
    resp.context_menu(|ui| {
        // A sheet outside the selection replaces it.
        if !row.selected {
            app.ui.nav_selected.clear();
        }
        if app.session.current != Some(row.id) {
            app.cmd(Cmd::Goto(row.id));
        }
        sheet_menu(ui, app, row.id, row.kind);
    });
}

/// Header of a section: chevron, icon, title, number of sheets and a button showing the
/// section as a gallery. Returns the response (clicked to open or close the section) and
/// whether the gallery button was clicked.
fn section_header(
    ui: &mut egui::Ui,
    icon: Icon,
    title: &str,
    count: usize,
    open: bool,
) -> (egui::Response, bool) {
    let p = theme::ui_palette(ui);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), Sense::click());
    let gallery_rect = Rect::from_center_size(
        egui::pos2(rect.right() - 12.0, rect.center().y),
        egui::vec2(20.0, 20.0),
    );
    let gallery = ui
        .interact(gallery_rect, resp.id.with("gallery"), Sense::click())
        .on_hover_text(tr("Show the sheets of this section as pictures (gallery)"));
    let bg = if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, p.hover);
        p.hover
    } else {
        p.panel
    };
    let c = egui::pos2(rect.left() + 8.0, rect.center().y);
    let tri = if open {
        vec![c + egui::vec2(-3.2, -1.8), c + egui::vec2(3.2, -1.8), c + egui::vec2(0.0, 2.2)]
    } else {
        vec![c + egui::vec2(-1.8, -3.2), c + egui::vec2(2.2, 0.0), c + egui::vec2(-1.8, 3.2)]
    };
    ui.painter().add(egui::Shape::convex_polygon(tri, p.text_weak, egui::Stroke::NONE));
    let icon_rect = Rect::from_center_size(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    icon.paint(ui.painter(), icon_rect, p, bg, true);
    let shown_title = tr(title);
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        shown_title.as_ref(),
        theme::semibold(12.5),
        p.text,
    );
    ui.painter().text(
        egui::pos2(rect.right() - 28.0, rect.center().y),
        Align2::RIGHT_CENTER,
        count.to_string(),
        FontId::monospace(11.0),
        p.text_weak,
    );
    if gallery.hovered() {
        ui.painter().rect_filled(gallery_rect, 3.0, p.selection);
    }
    // Crisp 2×2 miniature grid icon for opening the section thumbnail gallery.
    let g_col = if gallery.hovered() { p.accent } else { p.text_weak.gamma_multiply(0.8) };
    let gc = gallery_rect.center();
    for (dx, dy) in [(-3.5, -3.5), (0.8, -3.5), (-3.5, 0.8), (0.8, 0.8)] {
        let cell = Rect::from_min_size(gc + egui::vec2(dx, dy), egui::vec2(2.7, 2.7));
        ui.painter().rect_filled(cell, 0.5, g_col);
    }
    (resp, gallery.clicked())
}

/// "+ Add …" row at the end of a section.
fn new_row(ui: &mut egui::Ui, app: &mut App, label: &str, cmd: Cmd) {
    let p = theme::ui_palette(ui);
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, p.hover);
    }
    let c = egui::pos2(rect.left() + 17.0, rect.center().y);
    let color = if resp.hovered() { p.accent } else { p.text_weak };
    ui.painter().line_segment(
        [c - egui::vec2(3.5, 0.0), c + egui::vec2(3.5, 0.0)],
        egui::Stroke::new(1.1, color),
    );
    ui.painter().line_segment(
        [c - egui::vec2(0.0, 3.5), c + egui::vec2(0.0, 3.5)],
        egui::Stroke::new(1.1, color),
    );
    let shown = tr(label);
    let job = LayoutJob::single_section(
        shown.into_owned(),
        TextFormat { font_id: FontId::proportional(12.0), color, ..Default::default() },
    );
    let galley = ui.fonts(|f| f.layout_job(job));
    ui.painter().galley(
        egui::pos2(rect.left() + 30.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    if resp.clicked() {
        app.cmd(cmd);
    }
}

/// A collapsible section of the navigator. Returns whether its gallery button was clicked.
fn section(
    ui: &mut egui::Ui,
    key: &str,
    icon: Icon,
    title: &str,
    count: usize,
    force: Option<bool>,
    body: impl FnOnce(&mut egui::Ui),
) -> bool {
    let id = ui.make_persistent_id(("navigator_section", key));
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, true);
    if let Some(open) = force {
        state.set_open(open);
    }
    let (header, gallery) = section_header(ui, icon, title, count, state.is_open());
    if header.clicked() && !gallery {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, body);
    ui.add_space(2.0);
    gallery
}

/// Draws the navigator: search box, sections (with a "New…" entry each) and, below, the
/// family of the active sheet.
pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let p = theme::ui_palette(ui);
    let query = search_header(ui, app, p);
    ui.add_space(4.0);
    let force_open = app.ui.folders_open.take();
    let family: Vec<SheetId> = app
        .session
        .current
        .map(|cur| app.session.project.family(cur).into_iter().collect())
        .unwrap_or_default();
    let total = ui.available_height();
    let family_h = if family.len() > 1 {
        // At most 40% of the height, at least 90 points when the window is tall enough.
        let cap = (total * 0.4).max(0.0);
        (family.len() as f32 * 25.0 + 40.0).min(cap).max(90f32.min(cap))
    } else {
        0.0
    };
    sections_tree(ui, app, &query, force_open, total - family_h);
    if family_h > 0.0 {
        family_pane(ui, app, &family, force_open, p);
    }
}

/// Renders the project title, file name, and sheet search input; returns the lowercased query.
fn search_header(ui: &mut egui::Ui, app: &mut App, p: &'static theme::Palette) -> String {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr("Project").as_ref()).font(theme::semibold(14.0)).color(p.text),
        );
        if let Some(path) = &app.session.path {
            let name =
                path.file_name().map_or_else(String::new, |n| n.to_string_lossy().to_string());
            ui.label(egui::RichText::new(name).size(11.5).color(p.text_weak));
        }
    });
    ui.add_space(2.0);
    let search = ui.add(
        egui::TextEdit::singleline(&mut app.ui.nav_search)
            .hint_text(tr("Search…").as_ref())
            .desired_width(f32::INFINITY),
    );
    let query = app.ui.nav_search.trim().to_lowercase();
    // Enter in the search box opens the first sheet found.
    if search.lost_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter))
        && !query.is_empty()
        && let Some(first) = app
            .session
            .project
            .sheets
            .iter()
            .find(|s| s.name.to_lowercase().contains(&query))
            .map(|s| s.id)
    {
        app.cmd(Cmd::Goto(first));
    }
    query
}

/// Scrollable list of collapsible project sections filtered by `query`.
fn sections_tree(
    ui: &mut egui::Ui,
    app: &mut App,
    query: &str,
    force_open: Option<bool>,
    max_height: f32,
) {
    let matches = |app: &App, id: SheetId| {
        query.is_empty()
            || app.session.project.sheet(id).is_some_and(|s| s.name.to_lowercase().contains(query))
    };
    egui::ScrollArea::vertical()
        .id_salt("navigator_sections")
        .auto_shrink([false, false])
        .max_height(max_height)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let combined = app.session.prefs.combined_folder;
            for kind in SheetKind::ALL {
                if combined && kind == SheetKind::Results {
                    continue;
                }
                let ids: Vec<SheetId> =
                    app.session.sheets(kind).into_iter().filter(|id| matches(app, *id)).collect();
                let title = if combined && kind == SheetKind::Data {
                    tr("Tables and Results").into_owned()
                } else {
                    crate::i18n::section_name(kind).to_string()
                };
                let gallery = section(
                    ui,
                    kind.section(),
                    icons::sheet_icon(kind),
                    &title,
                    ids.len(),
                    force_open,
                    |ui| {
                        for id in ids {
                            sheet_row(ui, app, id, 0);
                            if combined && kind == SheetKind::Data {
                                // Results analysing this table, right below it.
                                let results: Vec<SheetId> = app
                                    .session
                                    .sheets(SheetKind::Results)
                                    .into_iter()
                                    .filter(|r| {
                                        app.session
                                            .project
                                            .sheet(*r)
                                            .and_then(|s| s.as_results())
                                            .is_some_and(|rs| rs.input == id)
                                    })
                                    .collect();
                                for r in results {
                                    sheet_row(ui, app, r, 1);
                                }
                            }
                        }
                        if query.is_empty() {
                            let (label, cmd) = match kind {
                                SheetKind::Data => ("Add a table…", Cmd::NewTableDialog),
                                SheetKind::Info => ("Add notes…", Cmd::NewInfo),
                                SheetKind::Results => ("Add an analysis…", Cmd::AnalyzeDialog),
                                SheetKind::Graph => ("Add a graph…", Cmd::NewGraph),
                                SheetKind::Layout => ("Add a layout…", Cmd::NewLayoutDialog),
                            };
                            new_row(ui, app, label, cmd);
                        }
                    },
                );
                if gallery {
                    app.ui.gallery = Some(crate::views::gallery::GalleryScope::Section(kind));
                }
            }
        });
}

/// Bottom navigator pane showing every sheet in the active sheet's linked family.
fn family_pane(
    ui: &mut egui::Ui,
    app: &mut App,
    family: &[SheetId],
    force_open: Option<bool>,
    p: &'static theme::Palette,
) {
    ui.add_space(2.0);
    let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), Sense::hover());
    ui.painter().line_segment(
        [egui::pos2(line.left(), line.center().y), egui::pos2(line.right(), line.center().y)],
        egui::Stroke::new(1.0, p.border_strong),
    );
    let gallery = section(
        ui,
        "family",
        Icon::LinkedSheets,
        "Linked sheets",
        family.len(),
        force_open,
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("navigator_family")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for id in app
                        .session
                        .project
                        .sheets
                        .iter()
                        .map(|s| s.id)
                        .filter(|id| family.contains(id))
                        .collect::<Vec<_>>()
                    {
                        sheet_row(ui, app, id, 0);
                    }
                });
        },
    );
    if gallery {
        app.cmd(Cmd::LinkedSheetsGallery);
    }
}

/// Records a navigator row's screen rectangle during headless UI tests.
#[cfg(not(test))]
fn record_nav_row(_id: SheetId, _rect: Rect) {}

#[cfg(test)]
fn record_nav_row(id: SheetId, rect: Rect) {
    NAV_ROWS.with(|m| m.borrow_mut().insert(id, rect));
}

#[cfg(test)]
thread_local! {
    /// Screen rectangles of the rows of the navigator.
    pub static NAV_ROWS: std::cell::RefCell<std::collections::HashMap<SheetId, Rect>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
