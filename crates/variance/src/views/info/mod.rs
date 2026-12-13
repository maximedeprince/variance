//! Info sheet editor.
//!
//! * **Constants**: editable list with row selection (click, Ctrl+click, Shift+click),
//!   cut, copy, paste (transposed or not), insertion, deletion, moves up/down/top/bottom
//!   and web links opened from the list.
//! * **Notes**: text with the light markup of [`variance_engine::core::markup`], drawn
//!   with its format (typeface, size, color, indents, tab stops, line spacing, wrapping) on
//!   a white page. The toolbar, the context menu and Ctrl+B, Ctrl+I, Ctrl+U, Ctrl+= and
//!   Ctrl+Shift+= format the selection; Ctrl+click opens a web link.

#[cfg(target_arch = "wasm32")]
use crate::web::arboard;

mod dialogs;
mod notes;

pub use dialogs::{NotesFormatState, format_dialog, link_dialog};
pub use notes::{apply_mark, insert_text};

use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::icons::Icon;
use eframe::egui::{self, Color32};
use notes::{notes, notes_clipboard, selection, set_selection};
use std::collections::BTreeSet;
use variance_engine::core::info::{InfoConstant, InfoSheet};
use variance_engine::core::markup;
use variance_engine::core::style::Color;
use variance_engine::core::{SheetId, SheetKind};

/// Screen pixels per typographic point at 100 % zoom (96 dpi / 72 pt).
pub(super) const PX_PER_PT: f32 = 96.0 / 72.0;
/// Screen pixels per inch at 100 % zoom (used for ruler indents and tab stops).
pub(super) const PX_PER_IN: f32 = 96.0;
/// Color of web links.
pub(super) const LINK: Color32 = Color32::from_rgb(0x05, 0x63, 0xC1);

/// Selection in the list of constants.
#[derive(Debug, Default)]
pub struct InfoUi {
    /// Selected rows.
    pub selected: BTreeSet<usize>,
    /// Row of the last plain click (start of Shift+click ranges).
    anchor: Option<usize>,
    /// Sheet the selection belongs to.
    sheet: Option<SheetId>,
    /// The notes were used last: the Edit menu acts on their selected text rather than on
    /// the constants (opening the menu takes the keyboard focus away from the notes).
    pub notes_active: bool,
}

/// Formatting applied to the selected text of the notes.
#[derive(Debug, Clone, PartialEq)]
pub enum NotesMark {
    /// Bold.
    Bold,
    /// Italic.
    Italic,
    /// Underline.
    Underline,
    /// Superscript.
    Superscript,
    /// Subscript.
    Subscript,
    /// Fixed-width font.
    Monospace,
    /// Size in points.
    Size(f32),
    /// Color.
    Color(Color),
}

impl NotesMark {
    /// Returns the `(opening, closing)` markup tag pair corresponding to this formatting mark.
    fn tags(&self) -> (String, String) {
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        match self {
            NotesMark::Bold => pair("<b>", "</b>"),
            NotesMark::Italic => pair("<i>", "</i>"),
            NotesMark::Underline => pair("<u>", "</u>"),
            NotesMark::Superscript => pair("<sup>", "</sup>"),
            NotesMark::Subscript => pair("<sub>", "</sub>"),
            NotesMark::Monospace => pair("<mono>", "</mono>"),
            NotesMark::Size(s) => {
                (format!("<size={}>", (s * 10.0).round() / 10.0), "</size>".into())
            }
            NotesMark::Color(c) => {
                (format!("<color=#{:02X}{:02X}{:02X}>", c.r, c.g, c.b), "</color>".into())
            }
        }
    }
}

/// Operations of the list of constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowOp {
    /// Move Row Up.
    MoveUp,
    /// Move Row Down.
    MoveDown,
    /// Move Row to Top.
    MoveTop,
    /// Move Row to Bottom.
    MoveBottom,
    /// Insert Row Above.
    InsertAbove,
    /// Delete Row.
    Delete,
    /// Cut.
    Cut,
    /// Copy.
    Copy,
    /// Paste.
    Paste,
    /// Paste Transpose.
    PasteTranspose,
    /// Select All.
    SelectAll,
}

/// Id of the notes editor of a sheet.
pub fn notes_id(id: SheetId) -> egui::Id {
    egui::Id::new(("info_notes", id))
}

/// Draws an info sheet.
pub fn show(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(info) = app.session.project.sheet(id).and_then(|s| s.as_info()).cloned() else {
        return;
    };
    if app.ui.info.sheet != Some(id) {
        app.ui.info = InfoUi { sheet: Some(id), ..Default::default() };
    }
    egui::ScrollArea::vertical().id_salt(("info_scroll", id)).auto_shrink([false, false]).show(
        ui,
        |ui| {
            header(ui, app, id, &info);
            ui.separator();
            constants(ui, app, id, &info);
            ui.add_space(10.0);
            notes(ui, app, id, &info);
        },
    );
}

/// Renders the top header bar of an info sheet (linked table selector and import/export buttons).
fn header(ui: &mut egui::Ui, app: &mut App, id: SheetId, info: &InfoSheet) {
    ui.horizontal(|ui| {
        ui.heading("Notes");
        ui.add_space(16.0);
        ui.label(tr("Documents:"));
        let tables = app.session.sheets(SheetKind::Data);
        let name = |x: Option<SheetId>| {
            x.and_then(|i| app.session.project.sheet(i))
                .map_or_else(|| tr("The whole project").into_owned(), |s| s.name.clone())
        };
        let mut linked = info.linked_table;
        crate::theme::combo_box(("info_link", id)).selected_text(name(linked)).show_ui(ui, |ui| {
            ui.selectable_value(&mut linked, None, tr("The whole project"));
            for t in &tables {
                ui.selectable_value(&mut linked, Some(*t), name(Some(*t)));
            }
        });
        if linked != info.linked_table {
            edit(app, id, "Attach to a table", |i| i.linked_table = linked);
        }
        if ui
            .button(tr("Import Text…"))
            .on_hover_text(tr("Add the <Info> and <Notes> sections of a text file"))
            .clicked()
        {
            app.cmd(Cmd::ImportNotes);
        }
    });
}

/// Applies an edit to the info sheet as one undo step.
pub(super) fn edit(app: &mut App, id: SheetId, label: &str, f: impl FnOnce(&mut InfoSheet)) {
    if let Err(e) = app.session.edit_info_once(id, label, f) {
        app.status(e.to_string());
    }
}

// ================================================================ constants
/// Deferred user actions collected while drawing the constants table.
#[derive(Default)]
struct ConstantsActions {
    /// Row manipulation command triggered from a context menu or toolbar button.
    row_op: Option<RowOp>,
    /// URL to open externally.
    open_link: Option<String>,
    /// Whether the user requested importing text into the notes.
    import: bool,
}

/// Renders one row of the constants table (row handle, name, value, link button, context menu).
fn constant_row(
    ui: &mut egui::Ui,
    info_ui: &mut InfoUi,
    i: usize,
    c: &mut InfoConstant,
    actions: &mut ConstantsActions,
) {
    let selected = info_ui.selected.contains(&i);
    let handle = ui
        .selectable_label(selected, format!("{:>3}", i + 1))
        .on_hover_text(tr("Click to select, Ctrl+click or Shift+click to select several rows"));
    if handle.clicked() {
        click(info_ui, i, ui.input(|inp| inp.modifiers));
        info_ui.notes_active = false;
    }
    let r_name = ui.add_sized([200.0, 22.0], egui::TextEdit::singleline(&mut c.name));
    let link = markup::is_link(&c.value);
    let mut value = egui::TextEdit::singleline(&mut c.value).desired_width(320.0);
    if link {
        value = value.text_color(LINK);
    }
    let r_value = ui.add_sized([320.0, 22.0], value);
    let target = c.value.trim().to_string();
    if link {
        let idle = crate::theme::ui_palette(ui).surface;
        if crate::ribbon::tool_on(
            ui,
            Icon::OpenLink,
            &crate::i18n::tr_args("Open {}", &[&target]),
            crate::ribbon::ToolButton::on(idle),
        )
        .clicked()
        {
            actions.open_link = Some(target.clone());
        }
    } else {
        ui.label("");
    }
    for r in [&handle, &r_name, &r_value] {
        if r.clicked() || r.secondary_clicked() || r.gained_focus() {
            info_ui.notes_active = false;
        }
        if r.secondary_clicked() && !info_ui.selected.contains(&i) {
            info_ui.selected = [i].into();
            info_ui.anchor = Some(i);
        }
        r.context_menu(|ui| {
            row_menu(
                ui,
                link.then_some(target.as_str()),
                &mut actions.row_op,
                &mut actions.open_link,
                &mut actions.import,
            );
        });
    }
    ui.end_row();
}

/// Constants table editor with row selection, link buttons, add/move/delete controls.
fn constants(ui: &mut egui::Ui, app: &mut App, id: SheetId, info: &InfoSheet) {
    ui.horizontal(|ui| {
        ui.strong(tr("Constants"));
        ui.label(
            egui::RichText::new(tr(
                "shown on graphs and layouts with {info:Name}; right-click a row for more",
            ))
            .small()
            .weak(),
        );
    });
    let mut edited = info.constants.clone();
    let mut actions = ConstantsActions::default();
    egui::Grid::new(("constants", id)).num_columns(4).striped(true).show(ui, |ui| {
        ui.label("");
        ui.strong(tr("Name"));
        ui.strong(tr("Value"));
        ui.label("");
        ui.end_row();
        for (i, c) in edited.iter_mut().enumerate() {
            constant_row(ui, &mut app.ui.info, i, c, &mut actions);
        }
    });
    if edited != info.constants {
        let _ = app.session.edit_info(id, "Edit constants", |i| i.constants = edited);
    }
    ui.horizontal(|ui| {
        if ui.button(tr("+ Add constant")).clicked() {
            let n = info.constants.len();
            edit(app, id, "Add constant", |i| {
                i.constants.push(InfoConstant { name: unique_name(i), value: String::new() });
            });
            app.ui.info.selected = [n].into();
        }
        let any = !app.ui.info.selected.is_empty();
        for (label, op) in [("⏶", RowOp::MoveUp), ("⏷", RowOp::MoveDown), ("✖", RowOp::Delete)]
        {
            let tip = match op {
                RowOp::MoveUp => "Move the selected rows up",
                RowOp::MoveDown => "Move the selected rows down",
                _ => "Delete the selected rows",
            };
            if ui.add_enabled(any, egui::Button::new(label)).on_hover_text(tr(tip)).clicked() {
                actions.row_op = Some(op);
            }
        }
    });
    if let Some(op) = actions.row_op {
        let ctx = ui.ctx().clone();
        let clip = match op {
            RowOp::Paste | RowOp::PasteTranspose => clipboard_text(app),
            _ => None,
        };
        row_op(app, &ctx, id, op, clip.as_deref());
    }
    if let Some(url) = actions.open_link {
        open_url(app, &url);
    }
    if actions.import {
        app.cmd(Cmd::ImportNotes);
    }
}

/// Renders the right-click context menu for rows in the constants table.
fn row_menu(
    ui: &mut egui::Ui,
    link: Option<&str>,
    action: &mut Option<RowOp>,
    open_link: &mut Option<String>,
    import: &mut bool,
) {
    let mut item = |ui: &mut egui::Ui, label: &str, op: RowOp| {
        if ui.button(tr(label)).clicked() {
            *action = Some(op);
            ui.close();
        }
    };
    item(ui, "Move Row Up", RowOp::MoveUp);
    item(ui, "Move Row Down", RowOp::MoveDown);
    item(ui, "Move Row to Top", RowOp::MoveTop);
    item(ui, "Move Row to Bottom", RowOp::MoveBottom);
    ui.separator();
    item(ui, "Cut", RowOp::Cut);
    item(ui, "Copy", RowOp::Copy);
    item(ui, "Paste", RowOp::Paste);
    item(ui, "Paste Transposed", RowOp::PasteTranspose);
    ui.separator();
    item(ui, "Select All", RowOp::SelectAll);
    ui.separator();
    item(ui, "Insert Row Above", RowOp::InsertAbove);
    item(ui, "Delete Row", RowOp::Delete);
    if let Some(url) = link {
        ui.separator();
        if ui.button(crate::i18n::tr_args("Open link \"{}\"", &[&url])).clicked() {
            *open_link = Some(url.to_string());
            ui.close();
        }
    }
    ui.separator();
    if ui.button(tr("Import Text…")).clicked() {
        *import = true;
        ui.close();
    }
}

/// Updates constant-row selection state after a plain, Shift, or Ctrl/Cmd click on `row`.
fn click(st: &mut InfoUi, row: usize, m: egui::Modifiers) {
    if m.shift
        && let Some(a) = st.anchor
    {
        st.selected = (a.min(row)..=a.max(row)).collect();
        return;
    }
    if m.command {
        if !st.selected.remove(&row) {
            st.selected.insert(row);
        }
    } else {
        st.selected = [row].into();
    }
    st.anchor = Some(row);
}

/// Generates the first unused `"Constant N"` name for a newly inserted constant row.
fn unique_name(info: &InfoSheet) -> String {
    #[expect(
        clippy::maybe_infinite_iter,
        reason = "a sheet holds finitely many constants, so a free number exists"
    )]
    (1..).map(|k| format!("Constant {k}")).find(|n| info.constant(n).is_none()).unwrap_or_default()
}

/// Rows of constants read from text: one `name<TAB>value` per line, or (transposed) names on
/// the first line and values on the second.
fn parse_rows(text: &str, transpose: bool) -> Vec<InfoConstant> {
    if transpose {
        let mut lines = text.lines();
        let names: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
        let values: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
        return names
            .iter()
            .enumerate()
            .filter(|(_, n)| !n.trim().is_empty())
            .map(|(k, n)| InfoConstant {
                name: n.trim().to_string(),
                value: values.get(k).map_or_else(String::new, |v| v.trim().to_string()),
            })
            .collect();
    }
    text.lines()
        .filter_map(variance_engine::io::import::constant_line)
        .map(|(name, value)| InfoConstant { name, value })
        .collect()
}

/// Reads plain text from the system clipboard, reporting errors to the status bar.
pub(super) fn clipboard_text(app: &mut App) -> Option<String> {
    match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
        Ok(t) => Some(t),
        Err(e) => {
            app.status(crate::i18n::tr_args("Clipboard unavailable: {}", &[&e]));
            None
        }
    }
}

/// Runs an operation on the selected constants. `clip` is the clipboard text of a paste.
pub fn row_op(app: &mut App, ctx: &egui::Context, id: SheetId, op: RowOp, clip: Option<&str>) {
    let Some(info) = app.session.project.sheet(id).and_then(|s| s.as_info()).cloned() else {
        return;
    };
    let n = info.constants.len();
    let sel: Vec<usize> = app.ui.info.selected.iter().copied().filter(|&r| r < n).collect();
    let mut moved = Vec::new();
    match op {
        RowOp::MoveUp | RowOp::MoveDown | RowOp::MoveTop | RowOp::MoveBottom => {
            let delta = match op {
                RowOp::MoveUp => -1,
                RowOp::MoveDown => 1,
                RowOp::MoveTop => isize::MIN,
                _ => isize::MAX,
            };
            if !sel.is_empty() {
                edit(app, id, "Move constants", |i| moved = i.move_constants(&sel, delta));
                app.ui.info.selected = moved.into_iter().collect();
            }
        }
        RowOp::InsertAbove => {
            let at = sel.first().copied().unwrap_or(n);
            edit(app, id, "Insert constant", |i| {
                let c = InfoConstant { name: unique_name(i), value: String::new() };
                i.constants.insert(at, c);
            });
            app.ui.info.selected = [at].into();
        }
        RowOp::Delete => {
            edit(app, id, "Delete constants", |i| {
                for &r in sel.iter().rev() {
                    i.constants.remove(r);
                }
            });
            app.ui.info.selected.clear();
        }
        RowOp::Copy | RowOp::Cut => {
            let rows: Vec<usize> = if sel.is_empty() { (0..n).collect() } else { sel.clone() };
            let text = rows
                .iter()
                .map(|&r| format!("{}\t{}", info.constants[r].name, info.constants[r].value))
                .collect::<Vec<_>>()
                .join("\n");
            ctx.copy_text(crate::app::clipboard_newlines(&text));
            if op == RowOp::Cut && !sel.is_empty() {
                row_op(app, ctx, id, RowOp::Delete, None);
                app.status(crate::i18n::tr_args("{} constant(s) cut", &[&sel.len()]));
            } else {
                app.status(crate::i18n::tr_args("{} constant(s) copied", &[&rows.len()]));
            }
        }
        RowOp::Paste | RowOp::PasteTranspose => {
            let rows = parse_rows(clip.unwrap_or_default(), op == RowOp::PasteTranspose);
            if rows.is_empty() {
                app.status("The clipboard holds no constants (one \"name<TAB>value\" per line)");
                return;
            }
            let at = sel.first().copied().unwrap_or(n);
            let k = rows.len();
            edit(app, id, "Paste constants", |i| {
                for (j, c) in rows.into_iter().enumerate() {
                    i.constants.insert(at + j, c);
                }
            });
            app.ui.info.selected = (at..at + k).collect();
        }
        RowOp::SelectAll => app.ui.info.selected = (0..n).collect(),
    }
}

/// Edit-menu commands (Cut, Copy, Paste, Select All…) on an info sheet: the notes when
/// they have the keyboard focus, otherwise the list of constants.
pub fn list_command(app: &mut App, ctx: &egui::Context, id: SheetId, cmd: &Cmd) {
    let op = match cmd {
        Cmd::Copy => RowOp::Copy,
        Cmd::Cut => RowOp::Cut,
        Cmd::Paste => RowOp::Paste,
        Cmd::PasteTranspose => RowOp::PasteTranspose,
        Cmd::SelectAll => RowOp::SelectAll,
        Cmd::DeleteRows | Cmd::ClearCells => RowOp::Delete,
        Cmd::InsertRows => RowOp::InsertAbove,
        _ => return,
    };
    // Deleting needs the notes to be focused (their selection is not shown otherwise).
    let focused = ctx.memory(|m| m.has_focus(notes_id(id)));
    if focused || (app.ui.info.notes_active && op != RowOp::Delete) {
        let text = app.session.project.sheet(id).and_then(|s| s.as_info()).map(|i| i.notes.clone());
        let Some(text) = text else { return };
        match op {
            RowOp::Copy => {
                notes_clipboard(app, ctx, id, false);
                // Back to the notes, with their selection.
                ctx.memory_mut(|m| m.request_focus(notes_id(id)));
            }
            RowOp::Cut => notes_clipboard(app, ctx, id, true),
            RowOp::Paste | RowOp::PasteTranspose => {
                if let Some(t) = clipboard_text(app) {
                    insert_text(app, ctx, id, &t);
                }
            }
            RowOp::SelectAll => set_selection(ctx, id, &text, 0..text.len()),
            RowOp::Delete => {
                let sel = selection(ctx, id, &text);
                if !sel.is_empty() {
                    let new = format!("{}{}", &text[..sel.start], &text[sel.end..]);
                    edit(app, id, "Delete in notes", |i| i.notes = new.clone());
                    set_selection(ctx, id, &new, sel.start..sel.start);
                }
            }
            _ => {}
        }
        return;
    }
    let clip =
        matches!(op, RowOp::Paste | RowOp::PasteTranspose).then(|| clipboard_text(app)).flatten();
    row_op(app, ctx, id, op, clip.as_deref());
}

/// Opens a detected URL or email address in the user's default browser/handler.
pub(super) fn open_url(app: &mut App, link: &str) {
    use crate::dialogs::{ConfirmState, Dialog};
    use variance_engine::project_files::{NoteLink, note_link};
    let target = markup::link_target(link);
    match note_link(&target) {
        Ok(NoteLink::Document(path)) => {
            app.ui.dialog = Dialog::Confirm(ConfirmState {
                title: "Open document".into(),
                message: crate::i18n::tr_args(
                    "Open this local file with its default application?\n{}",
                    &[&path.display()],
                ),
                on_yes: vec![Cmd::OpenConfirmedDocument(path)],
            });
        }
        Ok(NoteLink::External(url)) => match variance_engine::system::open(url.as_str()) {
            Ok(()) => app.status(crate::i18n::tr_args("Opened {}", &[&target])),
            Err(e) => app.status(crate::i18n::tr_args("Could not open {}: {}", &[&target, &e])),
        },
        Err(e) => app.ui.dialog = Dialog::Message("Open document".into(), e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::text::CCursor;
    use notes::{Families, notes_galley, notes_job};
    use variance_engine::core::info::NotesFormat;

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn local_note_document_waits_for_confirmation() {
        use crate::dialogs::Dialog;
        let prefs = variance_engine::core::prefs::Preferences::default();
        let mut app = App::new(&egui::Context::default(), prefs, None);
        let url =
            if cfg!(windows) { "file:///C:/My%20results.pdf" } else { "file:///My%20results.pdf" };
        open_url(&mut app, url);
        let Dialog::Confirm(state) = app.ui.dialog else { panic!("expected confirmation") };
        assert!(state.message.contains("My results.pdf"));
        assert!(matches!(state.on_yes.as_slice(), [Cmd::OpenConfirmedDocument(_)]));
    }

    #[test]
    fn pasted_rows_and_selection_clicks() {
        let rows = parse_rows("Project\tP1\nLot = 42\n", false);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[1].name.as_str(), rows[1].value.as_str()), ("Lot", "42"));
        let t = parse_rows("A\tB\tC\n1\t2\n", true);
        assert_eq!(t.len(), 3);
        assert_eq!(t[1].value, "2");
        assert_eq!(t[2].value, "");
        let mut st = InfoUi::default();
        click(&mut st, 2, egui::Modifiers::NONE);
        click(&mut st, 5, egui::Modifiers::SHIFT);
        assert_eq!(st.selected.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4, 5]);
        click(&mut st, 3, egui::Modifiers::COMMAND);
        assert!(!st.selected.contains(&3));
    }

    #[test]
    fn notes_job_sections_cover_the_text() {
        let ctx = egui::Context::default();
        let mut out = None;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let fam = Families::of(ui);
                let f = NotesFormat { paragraph_indent: 0.5, ..Default::default() };
                let text = "a<b>b</b>\tc\nsecond\tline";
                let galley = notes_galley(ui, text, &f, &fam, 400.0, 0.0);
                // The text after each tab starts on a tab stop (multiples of 48 px).
                let x = galley.pos_from_cursor(CCursor::new(text.find('c').unwrap())).min.x;
                assert!((x % 48.0).abs() < 1.0 || (48.0 - x % 48.0) < 1.0, "{x}");
                out = Some(notes_job(text, &f, &fam, 400.0));
            });
        });
        let text = "a<b>b</b>\tc\nsecond\tline";
        let (job, tabs) = out.unwrap();
        assert_eq!(tabs.len(), 2);
        let mut pos = 0;
        for s in &job.sections {
            assert_eq!(s.byte_range.start, pos);
            pos = s.byte_range.end;
        }
        assert_eq!(pos, text.len());
        // Both paragraphs start with the first-line indent.
        assert_eq!(job.sections[0].leading_space, 48.0);
        let second = job.sections.iter().find(|s| &text[s.byte_range.clone()] == "second").unwrap();
        assert_eq!(second.leading_space, 48.0);
        assert_eq!(NotesMark::Size(14.0).tags().0, "<size=14>");
        assert_eq!(NotesMark::Color(Color::rgb(255, 0, 0)).tags().0, "<color=#FF0000>");
    }
}
