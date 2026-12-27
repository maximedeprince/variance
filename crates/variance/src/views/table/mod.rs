//! Spreadsheet editor of data tables: typing, keyboard navigation (arrows, Tab, Enter,
//! Home/End, Page Up/Down), selection with the mouse (click, Shift+click, drag, column and
//! row headers), clipboard, context menu, column titles edited in place.

mod grid;
mod order;

pub use grid::show;
pub use order::keep_order;

use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use eframe::egui::{self, Color32};
use variance_engine::core::table::{Cell, CellValue, DataTable, GridCol, XFormat};
use variance_engine::core::{SheetId, TableKind};

/// Frames that keystrokes wait at most for an editor that opens (its row may have to scroll into
/// view first), so that nothing can hold them for good.
const OPENING_FRAMES: u8 = 240;

/// Editor state.
#[derive(Default)]
pub struct TableUi {
    /// Cursor (row, column of the editor: an index in [`visible_columns`]).
    pub cursor: (usize, usize),
    /// Other corner of the selection.
    pub anchor: (usize, usize),
    /// Text being edited in the cursor cell.
    pub editing: Option<String>,
    /// The edit started by typing: arrows then validate it and move, as in a spreadsheet
    /// (after F2 or a double-click they move inside the text).
    pub edit_typed: bool,
    /// Column title being edited: data set index, or [`X_HEADER`] for the X column.
    pub edit_header: Option<(usize, String)>,
    /// Focus must be given to the cell editor.
    pub focus_edit: bool,
    /// Focus must be given to the column title editor.
    pub focus_header: bool,
    /// Frames that keystrokes may still wait for the editor that opens (0: it takes them).
    pub opening: u8,
    /// Next paste is transposed.
    pub transpose_paste: bool,
    /// Table currently shown (selection is reset when it changes).
    pub table: Option<SheetId>,
    /// Width of data columns in pixels (0 = default).
    pub col_width: f32,
    /// Hide the row labels column (View › Row Labels).
    pub hide_row_titles: bool,
    /// Cells are being selected by dragging the mouse.
    pub drag_select: bool,
    /// The cursor moved with the keyboard: the view follows it.
    pub scroll_to_cursor: bool,
    /// Column widths fitted to the content at the previous frame (refitted when they change).
    pub width_key: Vec<u32>,
    /// Rows visible in the grid (Page Up / Page Down).
    pub page_rows: usize,
    /// Characters typed in the cell being edited (the rest may be an autocompletion).
    pub edit_typed_len: usize,
}

impl TableUi {
    /// Returns the inclusive-converted half-open range of selected row indices.
    fn rows(&self) -> std::ops::Range<usize> {
        self.cursor.0.min(self.anchor.0)..self.cursor.0.max(self.anchor.0) + 1
    }

    /// Returns the inclusive-converted half-open range of selected column indices.
    fn cols(&self) -> std::ops::Range<usize> {
        self.cursor.1.min(self.anchor.1)..self.cursor.1.max(self.anchor.1) + 1
    }

    /// Returns whether grid cell `(r, c)` lies inside the current rectangular selection.
    fn selected(&self, r: usize, c: usize) -> bool {
        self.rows().contains(&r) && self.cols().contains(&c)
    }

    /// Selects one cell.
    fn select(&mut self, r: usize, c: usize) {
        self.cursor = (r, c);
        self.anchor = (r, c);
    }

    /// Moves the cursor to a cell, at most to the edge of a grid of `size` (rows, columns), and
    /// brings it into view; `extend` keeps the other corner of the selection.
    fn move_to(&mut self, (r, c): (i64, i64), extend: bool, size: (usize, usize)) {
        let within = |x: i64, n: usize| x.clamp(0, (n as i64 - 1).max(0)) as usize;
        self.cursor = (within(r, size.0), within(c, size.1));
        if !extend {
            self.anchor = self.cursor;
        }
        self.scroll_to_cursor = true;
    }

    /// Opens the editor of the cursor cell, with the first characters `typed` or its own text.
    fn open_editor(&mut self, text: String, typed: bool) {
        self.editing = Some(text);
        self.edit_typed = typed;
        self.focus_edit = true;
        self.opening = OPENING_FRAMES;
    }
}

/// Index used in [`TableUi::edit_header`] for the title of the X column.
pub const X_HEADER: usize = usize::MAX;

/// Column whose title a header cell edits: the X column or the first subcolumn of a data set.
pub(super) fn header_target(col: GridCol) -> Option<usize> {
    match col {
        GridCol::X => Some(X_HEADER),
        GridCol::Y(d, 0) => Some(d),
        _ => None,
    }
}

/// Returns `(group_title, subcolumn_label)` displayed in the two-row header of `col`.
pub(super) fn header_label(t: &DataTable, col: GridCol) -> (String, String) {
    match col {
        GridCol::RowTitle => (String::new(), tr("Label").into_owned()),
        GridCol::X if t.x_format == XFormat::StartEndDates => {
            (tr("Start date").into_owned(), "X".into())
        }
        GridCol::XError if t.x_format == XFormat::StartEndDates => {
            (tr("End date").into_owned(), "X".into())
        }
        GridCol::X => (t.x_title.clone(), "X".into()),
        GridCol::XError => (String::new(), "Err-X".into()),
        GridCol::Y(d, s) => {
            let ds = &t.datasets[d];
            let letter = variance_engine::core::table::letter(d);
            let sub = if ds.subcolumns.len() > 1 {
                ds.subcolumn_titles.get(s).cloned().unwrap_or_else(|| format!("{letter}{}", s + 1))
            } else {
                letter.clone()
            };
            (if s == 0 { ds.title.clone() } else { String::new() }, sub)
        }
    }
}

/// Autocompletion of a row title: the first other title starting with the text typed
/// (whatever its case) replaces it; gives the range of the characters added (to select).
pub(super) fn complete_title(
    text: &mut String,
    titles: &[String],
    row: usize,
) -> Option<(usize, usize)> {
    let n = text.chars().count();
    if n == 0 {
        return None;
    }
    let low = text.to_lowercase();
    let found = titles
        .iter()
        .enumerate()
        .find(|(k, s)| *k != row && s.chars().count() > n && s.to_lowercase().starts_with(&low))
        .map(|(_, s)| s.clone())?;
    let total = found.chars().count();
    *text = found;
    Some((n, total))
}

/// Group of columns sharing one header: clicking the header selects the whole group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ColumnGroup {
    /// Row-title column on the far left of the grid.
    RowTitles,
    /// X and its error column.
    X,
    /// Data set column group at index `usize` (spanning all its subcolumns).
    DataSet(usize),
}

/// Group of a column in the header.
pub(super) fn group_of(col: GridCol) -> ColumnGroup {
    match col {
        GridCol::RowTitle => ColumnGroup::RowTitles,
        GridCol::X | GridCol::XError => ColumnGroup::X,
        GridCol::Y(d, _) => ColumnGroup::DataSet(d),
    }
}

/// Texts of the group of a column: its label (X, A, B…), its title, the placeholder shown
/// when it has none.
pub(super) fn group_texts(t: &DataTable, col: GridCol) -> (String, String, String) {
    match col {
        GridCol::RowTitle => (String::new(), String::new(), String::new()),
        GridCol::X | GridCol::XError => {
            ("X".into(), t.x_title.clone(), tr("Name of X").into_owned())
        }
        GridCol::Y(d, _) => {
            let letter = variance_engine::core::table::letter(d);
            let title = t.datasets.get(d).map_or_else(String::new, |s| s.title.clone());
            (letter, title, tr("Name").into_owned())
        }
    }
}

/// Decimals needed to write a number exactly (at most 6).
pub(super) fn decimals_of(x: f64) -> u8 {
    for k in 0..6u8 {
        let s = x * 10f64.powi(i32::from(k));
        if (s - s.round()).abs() <= 1e-9 * s.abs().max(1.0) {
            return k;
        }
    }
    6
}

/// Width that shows the title and the values of a column (from its first rows).
pub(super) fn auto_width(t: &DataTable, c: GridCol, font_size: f32) -> f32 {
    // Row titles: a narrow column while there is none, so that it does not catch the eye.
    if c == GridCol::RowTitle && !t.row_titles.iter().any(|s| !s.trim().is_empty()) {
        return 44.0;
    }
    let (title, sub) = header_label(t, c);
    let mut chars = title.chars().count().max(sub.chars().count());
    for r in 0..t.used_rows().min(400) {
        chars = chars.max(t.display_cell(c, r).chars().count());
    }
    let (min, max) = if c == GridCol::RowTitle { (70.0, 280.0) } else { (64.0, 220.0) };
    (chars as f32 * font_size * 0.56 + 18.0).clamp(min, max)
}

/// Text of a number fitted to `width`: fewer significant digits when needed, `###` when
/// even 3 digits do not fit.
pub(super) fn fit_number(
    ui: &egui::Ui,
    x: f64,
    text: &str,
    width: f32,
    font_size: f32,
    excluded: bool,
) -> String {
    let font = egui::FontId::proportional(font_size);
    let fits = |s: &str| {
        ui.fonts(|f| f.layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x)
            <= width
    };
    if fits(text) {
        return text.to_string();
    }
    let star = if excluded { "*" } else { "" };
    for digits in (3..=9).rev() {
        let s = format!("{}{star}", variance_engine::core::format::format_sig(x, digits));
        if fits(&s) {
            return s;
        }
    }
    "###".to_string()
}

/// Formats a short human-readable summary of a table's kind, subcolumn layout, and dimensions.
pub(super) fn kind_text(t: &DataTable) -> String {
    let fmt = if t.kind.supports_subcolumns() && t.kind != TableKind::Nested {
        if t.y_format == variance_engine::core::table::YFormat::Replicates {
            let n = t.subcolumns();
            if n == 1 {
                tr("1 replicate").into_owned()
            } else {
                crate::i18n::tr_args("{} replicates", &[&n])
            }
        } else {
            tr(t.y_format.label()).into_owned()
        }
    } else if t.kind == TableKind::Nested {
        let n = t.subcolumns();
        if n == 1 {
            tr("1 subcolumn").into_owned()
        } else {
            crate::i18n::tr_args("{} subcolumns", &[&n])
        }
    } else {
        String::new()
    };
    let head = crate::i18n::tr_args("{} table", &[&tr(t.kind.label())]);
    if fmt.is_empty() { head } else { format!("{head} ({fmt})") }
}

/// Columns shown by the editor (the row titles column can be hidden).
pub fn visible_columns(t: &DataTable, hide_row_titles: bool) -> Vec<GridCol> {
    let mut cols = t.grid_columns();
    if hide_row_titles {
        cols.retain(|c| *c != GridCol::RowTitle);
    }
    cols
}

/// Grid column under the cursor column `col` of the editor.
pub fn column_at(app: &App, t: &DataTable, col: usize) -> Option<GridCol> {
    visible_columns(t, app.ui.table.hide_row_titles).get(col).copied()
}

/// Cursor as (row, index in [`DataTable::grid_columns`]): what the paste, import and series
/// functions of the table expect (the editor may hide the row titles column).
pub fn grid_cursor(app: &App, t: &DataTable) -> (usize, usize) {
    let (r, c) = app.ui.table.cursor;
    let col = column_at(app, t, c)
        .and_then(|g| t.grid_columns().iter().position(|x| *x == g))
        .unwrap_or(c);
    (r, col)
}

/// Rows of the grid: those of the table and some empty ones, to go on typing.
fn grid_rows(t: &DataTable) -> usize {
    (t.used_rows() + 50).max(t.n_rows).max(60)
}

/// Position of the cursor for the status bar: "Row 3 · A:Y2".
pub fn cursor_label(app: &App, t: &DataTable) -> String {
    let (r, c) = app.ui.table.cursor;
    let col = column_at(app, t, c).map_or_else(String::new, |g| header_label(t, g).1);
    crate::i18n::tr_args("Row {} · {}", &[&(r + 1), &col])
}

/// Whether a column holds numbers only (text typed there is ignored by analyses).
pub(super) fn numeric_column(t: &DataTable, c: GridCol) -> bool {
    match c {
        GridCol::RowTitle => false,
        GridCol::X | GridCol::XError => true,
        GridCol::Y(..) => t.kind != TableKind::MultipleVariables,
    }
}

/// Executes a table-specific command.
pub fn table_command(app: &mut App, ctx: &egui::Context, id: SheetId, cmd: &Cmd) {
    let Some(t) = app.session.project.sheet(id).and_then(|s| s.as_table()).cloned() else { return };
    let cols_all = visible_columns(&t, app.ui.table.hide_row_titles);
    if cols_all.is_empty() {
        return;
    }
    let used = t.used_rows().max(1);
    let st = &mut app.ui.table;
    let sel_cols: Vec<GridCol> = st.cols().filter_map(|c| cols_all.get(c).copied()).collect();
    let rows = st.rows();
    match cmd {
        Cmd::Copy | Cmd::Cut => {
            let comma = app.session.decimal_comma();
            ctx.copy_text(crate::app::decimal_text(&t.copy_tsv(&sel_cols, rows.clone()), comma));
            if *cmd == Cmd::Cut {
                let titles = sel_cols.contains(&GridCol::RowTitle);
                let _ = app.session.edit_table(id, "Cut", |t| {
                    t.for_each_in(&sel_cols, rows.clone(), |c| *c = Cell::default());
                    if titles {
                        for r in rows {
                            if let Some(s) = t.row_titles.get_mut(r) {
                                s.clear();
                            }
                        }
                    }
                });
            }
        }
        Cmd::Paste => ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste),
        Cmd::PasteTranspose => {
            st.transpose_paste = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
        Cmd::SelectAll => {
            st.anchor = (0, 0);
            st.cursor = (used - 1, cols_all.len() - 1);
        }
        Cmd::SelectColumn => {
            st.anchor = (0, st.cursor.1);
            st.cursor.0 = used - 1;
        }
        Cmd::SelectRow => {
            st.anchor = (st.cursor.0, 0);
            st.cursor.1 = cols_all.len() - 1;
        }
        Cmd::ExcludeValues => {
            let any_included = sel_cols.iter().any(|&c| {
                rows.clone().any(|r| {
                    let cell = t.cell(c, r);
                    !cell.excluded && matches!(cell.value, CellValue::Number(_))
                })
            });
            let _ = app.session.edit_table(id, "Exclude values", |t| {
                t.for_each_in(&sel_cols, rows, |c| {
                    if matches!(c.value, CellValue::Number(_)) {
                        c.excluded = any_included;
                    }
                });
            });
        }
        Cmd::ClearCells => {
            let titles = sel_cols.contains(&GridCol::RowTitle);
            let _ = app.session.edit_table(id, "Clear", |t| {
                t.for_each_in(&sel_cols, rows.clone(), |c| *c = Cell::default());
                if titles {
                    for r in rows {
                        if let Some(s) = t.row_titles.get_mut(r) {
                            s.clear();
                        }
                    }
                }
            });
        }
        Cmd::CellColor(h) => {
            let h = *h;
            let _ = app
                .session
                .edit_table(id, "Cell color", |t| t.for_each_in(&sel_cols, rows, |c| c.color = h));
        }
        Cmd::InsertRows => {
            let n = rows.len();
            let at = rows.start;
            let _ = app.session.edit_table(id, "Insert rows", |t| t.insert_rows(at, n));
        }
        Cmd::DeleteRows => {
            let n = rows.len();
            let at = rows.start;
            let _ = app.session.edit_table(id, "Delete rows", |t| t.delete_rows(at, n));
        }
        _ => {}
    }
}

/// Pastes clipboard text at the top-left corner of the selection; a single value pasted on
/// a selection of several cells fills all of them.
pub(super) fn paste(app: &mut App, id: SheetId, t: &DataTable, cols: &[GridCol], text: &str) {
    let st = &mut app.ui.table;
    let transpose = std::mem::take(&mut st.transpose_paste);
    let (r0, c0) = (st.cursor.0.min(st.anchor.0), st.cursor.1.min(st.anchor.1));
    let rows = st.rows();
    let sel: Vec<GridCol> = st.cols().filter_map(|c| cols.get(c).copied()).collect();
    let single = !text.trim_end_matches(['\r', '\n']).contains(['\t', '\n']);
    let grid = t.grid_columns();
    let Some(start) = cols.get(c0).and_then(|g| grid.iter().position(|x| x == g)) else { return };
    let text = text.to_string();
    let r = if single && (rows.len() > 1 || sel.len() > 1) {
        let value = text.trim_end_matches(['\r', '\n']).to_string();
        app.session.edit_table(id, "Paste", |tb| {
            for &c in &sel {
                for r in rows.clone() {
                    tb.set_text(c, r, &value);
                }
            }
        })
    } else {
        app.session.edit_table(id, "Paste", |tb| tb.paste_text(start, r0, &text, transpose))
    };
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Parses and writes an edited cell string into `col`/`row` as an undoable table edit.
pub(super) fn commit_edit(
    app: &mut App,
    id: SheetId,
    t: &DataTable,
    col: GridCol,
    row: usize,
    text: &str,
) {
    let is_text = !text.trim().is_empty()
        && variance_engine::core::table::parse_number(text.trim().trim_end_matches('*')).is_none();
    if let Err(e) = app.session.set_cell(id, col, row, text) {
        app.status(e.to_string());
    } else if is_text && numeric_column(t, col) {
        app.status(crate::i18n::tr_args(
            "\u{201c}{}\u{201d} is not a number: it is kept as text and ignored by analyses",
            &[&text.trim()],
        ));
    }
}

/// Rows and columns by which `key` moves the cursor when it validates the cell being edited
/// (`typed`: see [`TableUi::edit_typed`]); `None` for the other keys.
fn closing_step(key: egui::Key, shift: bool, typed: bool) -> Option<(i64, i64)> {
    let forward = if shift { -1 } else { 1 };
    match key {
        egui::Key::Enter => Some((forward, 0)),
        egui::Key::Tab => Some((0, forward)),
        egui::Key::ArrowUp => Some((-1, 0)),
        egui::Key::ArrowDown => Some((1, 0)),
        egui::Key::ArrowLeft if typed => Some((0, -1)),
        egui::Key::ArrowRight if typed => Some((0, 1)),
        _ => None,
    }
}

/// Enters in the cursor cell a value typed and validated within the frame, then moves by
/// `step`, as its editor would. `t` follows the table.
fn enter_value(
    app: &mut App,
    id: SheetId,
    t: &mut DataTable,
    cols: &[GridCol],
    mut text: String,
    step: (i64, i64),
) {
    let (r, c) = app.ui.table.cursor;
    if cols[c] == GridCol::RowTitle && app.session.prefs.autocomplete {
        complete_title(&mut text, &t.row_titles, r);
    }
    commit_edit(app, id, t, cols[c], r, &text);
    if let Some(now) = app.session.project.table(id, None) {
        t.clone_from(now);
    }
    let to = (r as i64 + step.0, c as i64 + step.1);
    app.ui.table.move_to(to, false, (grid_rows(t), cols.len()));
}

/// Processes spreadsheet keyboard navigation, direct typing, and clipboard events, in their
/// order ([`keep_order`] leaves for another frame what cannot be mixed). `t` follows the values
/// entered.
pub(super) fn handle_keyboard(
    ui: &egui::Ui,
    app: &mut App,
    id: SheetId,
    t: &mut DataTable,
    cols: &[GridCol],
    frozen: bool,
) {
    let (events, shift) = ui.input(|i| (i.events.clone(), i.modifiers.shift));
    let last_used = t.used_rows().saturating_sub(1);
    let page = app.ui.table.page_rows.max(5) as i64;
    let last_col = cols.len() as i64 - 1;
    let mut actions: Vec<Cmd> = Vec::new();
    let mut typed = String::new();
    let mut pasted: Option<String> = None;
    for e in &events {
        if let egui::Event::Key { key, pressed: true, modifiers: m, .. } = e
            && !typed.is_empty()
            && let Some(step) = closing_step(*key, m.shift, true)
        {
            enter_value(app, id, t, cols, std::mem::take(&mut typed), step);
            continue;
        }
        let size = (grid_rows(t), cols.len());
        let move_to =
            |r: i64, c: i64, extend: bool, st: &mut TableUi| st.move_to((r, c), extend, size);
        let st = &mut app.ui.table;
        let (cr, cc) = (st.cursor.0 as i64, st.cursor.1 as i64);
        match e {
            egui::Event::Key { key, pressed: true, modifiers: m, .. } => match key {
                egui::Key::ArrowUp if m.command => move_to(0, cc, m.shift, st),
                egui::Key::ArrowDown if m.command => move_to(last_used as i64, cc, m.shift, st),
                egui::Key::ArrowLeft if m.command => move_to(cr, 0, m.shift, st),
                egui::Key::ArrowRight if m.command => move_to(cr, last_col, m.shift, st),
                egui::Key::ArrowUp => move_to(cr - 1, cc, m.shift, st),
                egui::Key::ArrowDown => move_to(cr + 1, cc, m.shift, st),
                egui::Key::ArrowLeft => move_to(cr, cc - 1, m.shift, st),
                egui::Key::ArrowRight => move_to(cr, cc + 1, m.shift, st),
                egui::Key::Tab => move_to(cr, cc + if m.shift { -1 } else { 1 }, false, st),
                egui::Key::Enter => move_to(cr + if m.shift { -1 } else { 1 }, cc, false, st),
                egui::Key::Home if m.command => move_to(0, 0, m.shift, st),
                egui::Key::End if m.command => move_to(last_used as i64, last_col, m.shift, st),
                egui::Key::Home => move_to(cr, 0, m.shift, st),
                egui::Key::End => move_to(cr, last_col, m.shift, st),
                egui::Key::PageDown => move_to(cr + page, cc, m.shift, st),
                egui::Key::PageUp => move_to(cr - page, cc, m.shift, st),
                egui::Key::F2 if !frozen => {
                    st.open_editor(t.edit_text(cols[st.cursor.1], st.cursor.0), false);
                }
                egui::Key::Delete | egui::Key::Backspace if !frozen => {
                    actions.push(Cmd::ClearCells);
                }
                egui::Key::Escape => st.anchor = st.cursor,
                egui::Key::Space if m.command => actions.push(Cmd::SelectColumn),
                egui::Key::Space if m.shift => actions.push(Cmd::SelectRow),
                _ => {}
            },
            // Always typed, whatever keys are held: AltGr is Ctrl+Alt on Windows.
            egui::Event::Text(s) if !frozen => typed.push_str(s),
            egui::Event::Copy => actions.push(Cmd::Copy),
            egui::Event::Cut if !frozen => actions.push(Cmd::Cut),
            egui::Event::Paste(text) if !frozen => {
                if shift {
                    // Ctrl+Shift+V: egui turns it into a paste, the dialog decides.
                    actions.push(Cmd::PasteSpecial);
                } else {
                    pasted = Some(text.clone());
                }
            }
            _ => {}
        }
    }
    if !typed.is_empty() {
        app.ui.table.open_editor(typed, true);
    }
    if let Some(text) = pasted {
        paste(app, id, t, cols, &text);
    }
    let ctx = ui.ctx().clone();
    for a in actions {
        if a == Cmd::PasteSpecial {
            app.cmd(a);
        } else {
            table_command(app, &ctx, id, &a);
        }
    }
}

#[cfg(test)]
pub use grid::{CELL_RECTS, COL_HEADERS};
