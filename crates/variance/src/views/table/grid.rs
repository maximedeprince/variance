//! Spreadsheet grid rendering, keyboard navigation, inline editing, and mouse selection.

use super::{
    OPENING_FRAMES, TableUi, X_HEADER, auto_width, closing_step, commit_edit, complete_title,
    decimals_of, fit_number, grid_rows, group_of, group_texts, handle_keyboard, header_label,
    header_target, kind_text, numeric_column, visible_columns,
};
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::paint::c32;
use crate::theme::Palette;
use eframe::egui::{self, Color32, Sense};
use egui_extras::{Column, TableBuilder};
use variance_engine::core::style::Highlight;
use variance_engine::core::table::{CellValue, DataTable, GridCol, VariableType, XFormat};
use variance_engine::core::{SheetId, TableKind};

/// Deferred user actions gathered while painting the table grid and applied after borrowing ends.
#[derive(Default)]
struct GridEvents {
    /// Cell clicked: `(row, col, shift_held, double_clicked)`.
    clicked: Option<(usize, usize, bool, bool)>,
    /// Cell edit to commit: `(row, col, text)`.
    commit: Option<(usize, usize, String)>,
    /// Column title edit to commit: `(target, text)`.
    header_commit: Option<(usize, String)>,
    /// Start editing column title for this data set (or [`X_HEADER`]).
    header_edit_start: Option<usize>,
    /// Cancel any in-progress column title edit.
    header_cancel: bool,
    /// Multiple-variables column type changed from header context menu.
    var_type: Option<(usize, VariableType)>,
    /// Column header clicked: `(col_index, shift_held)`.
    select_col: Option<(usize, bool)>,
    /// Group header clicked: `col_index`.
    select_group: Option<usize>,
    /// Corner header clicked to open Format Table.
    change_format: bool,
    /// Row number header clicked: `(row_index, shift_held)`.
    select_row: Option<(usize, bool)>,
}

/// Height of each of the three compact header rows (group, title, subcolumn).
const HEADER_ROW_H: f32 = 17.0;

/// Immutable per-frame context shared across header and body cell renderers.
struct GridView<'a> {
    /// Active data-table sheet identifier.
    id: SheetId,
    /// Snapshot of the data table being rendered.
    table: &'a DataTable,
    /// Ordered visible grid columns.
    cols: &'a [GridCol],
    /// Initial pixel widths for each visible column.
    widths: &'a [f32],
    /// Whether `TableBuilder` should reset remembered column widths on this frame.
    refit: bool,
    /// Auto-inferred decimal count per column when the table has no explicit decimal setting.
    decimals: &'a [Option<u8>],
    /// Total rows rendered in the virtualized grid.
    n_rows: usize,
    /// Height of each body row in pixels.
    row_h: f32,
    /// Table font size in points.
    font_size: f32,
    /// Whether this pane is the active interactive table (vs. a read-only split pane).
    interactive: bool,
    /// Whether the sheet is locked against edits.
    frozen: bool,
    /// Whether row-title autocompletion is enabled in preferences.
    autocomplete: bool,
    /// Optional target `(row, col)` to scroll into view on this frame.
    scroll_to: Option<(usize, usize)>,
    /// Latest screen pointer position for drag-selection tracking.
    pointer: Option<egui::Pos2>,
    /// Whether the primary mouse button is currently held down.
    primary_down: bool,
    /// Active theme palette.
    palette: &'static Palette,
    /// Selection fill color.
    sel_color: Color32,
    /// Thin grid line color.
    grid_color: Color32,
    /// Standard cell text color.
    text_color: Color32,
}

/// Draws the table editor.
pub fn show(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(mut t) = app.session.project.sheet(id).and_then(|s| s.as_table()).cloned() else {
        return;
    };
    // Only the active sheet is edited; a second pane of the split view only shows its table.
    let interactive = app.session.current == Some(id);
    if interactive && app.ui.table.table != Some(id) {
        let (col_width, hide_row_titles) = (app.ui.table.col_width, app.ui.table.hide_row_titles);
        app.ui.table =
            TableUi { table: Some(id), col_width, hide_row_titles, ..Default::default() };
    }
    let frozen = app.session.project.sheet(id).is_some_and(|s| s.frozen);
    let palette = crate::theme::ui_palette(ui);
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::Frame::new()
        .inner_margin(egui::Margin { left: 8, right: 8, top: 5, bottom: 5 })
        .show(ui, |ui| table_toolbar(ui, app, &t, frozen, palette));
    let (sep_rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        sep_rect.x_range(),
        sep_rect.center().y,
        egui::Stroke::new(1.0, palette.border),
    );
    let cols = visible_columns(&t, app.ui.table.hide_row_titles);
    if cols.is_empty() {
        ui.label(tr("This table has no column to show."));
        return;
    }
    let font_size = app.session.prefs.table_font_size;
    let col_width = app.ui.table.col_width;
    let row_h = font_size + 8.0;
    clamp_table_cursor(&mut app.ui.table, &t, cols.len());
    let dialog_open = !app.ui.dialog.is_none();
    let editing = app.ui.table.editing.is_some() || app.ui.table.edit_header.is_some();
    if interactive && !dialog_open && !editing && !crate::app::typing(ui.ctx()) {
        handle_keyboard(ui, app, id, &mut t, &cols, frozen);
    }
    let autocomplete = app.session.prefs.autocomplete;
    let mut local = TableUi { hide_row_titles: app.ui.table.hide_row_titles, ..Default::default() };
    let st: &mut TableUi = if interactive { &mut app.ui.table } else { &mut local };
    let (widths, refit) = column_widths(&t, &cols, col_width, font_size, st);
    // An editor that opens comes into view as well: out of sight, it would take no keystroke.
    let follow = std::mem::take(&mut st.scroll_to_cursor) || st.focus_edit;
    let scroll_to = follow.then_some(st.cursor);
    let pointer = ui.ctx().pointer_latest_pos();
    let primary_down = ui.input(|i| i.pointer.primary_down());
    if !primary_down {
        st.drag_select = false;
    }
    let decimals = column_decimals(&t, &cols);
    st.page_rows = ((ui.available_height() - row_h * 2.0) / row_h).max(1.0) as usize;
    let view = GridView {
        id,
        table: &t,
        cols: &cols,
        widths: &widths,
        refit,
        decimals: &decimals,
        n_rows: grid_rows(&t),
        row_h,
        font_size,
        interactive,
        frozen,
        autocomplete,
        scroll_to,
        pointer,
        primary_down,
        palette,
        sel_color: ui.visuals().selection.bg_fill.gamma_multiply(0.5),
        grid_color: ui.visuals().widgets.noninteractive.bg_stroke.color,
        text_color: ui.visuals().text_color(),
    };
    let mut events = GridEvents::default();
    render_grid(ui, &view, st, &mut events);
    if interactive {
        apply_grid_events(app, id, &t, &cols, frozen, events);
    }
}

/// Top strip above the spreadsheet grid: table description, quick buttons, and lock badge.
fn table_toolbar(
    ui: &mut egui::Ui,
    app: &mut App,
    t: &DataTable,
    frozen: bool,
    p: &'static Palette,
) {
    ui.horizontal(|ui| {
        crate::icons::show(ui, crate::icons::Icon::DataSheet, 17.0);
        ui.label(
            egui::RichText::new(kind_text(t)).font(crate::theme::semibold(13.5)).color(p.text),
        );
        ui.add_space(10.0);
        if crate::icons::button(ui, crate::icons::Icon::Table, "Format Table…").clicked() {
            app.cmd(Cmd::FormatTable);
        }
        if crate::icons::button(ui, crate::icons::Icon::Analyze, "Analyze…").clicked() {
            app.cmd(Cmd::AnalyzeDialog);
        }
        if crate::icons::button(ui, crate::icons::Icon::GraphSheet, "Graph").clicked() {
            app.cmd(Cmd::NewGraph);
        }
        if frozen {
            ui.label(
                egui::RichText::new(tr("LOCKED · READ-ONLY")).size(11.0).strong().color(p.blue),
            );
        }
    });
}

/// Keeps the cursor, anchor, and header editor inside the current grid dimensions.
fn clamp_table_cursor(st: &mut TableUi, t: &DataTable, n_cols: usize) {
    // The cursor stays inside the grid: columns may have been removed meanwhile (data set
    // deleted, fewer replicates, row titles hidden, undo).
    let (max_r, max_c) = (grid_rows(t) - 1, n_cols - 1);
    st.cursor = (st.cursor.0.min(max_r), st.cursor.1.min(max_c));
    st.anchor = (st.anchor.0.min(max_r), st.anchor.1.min(max_c));
    if st.edit_header.as_ref().is_some_and(|(d, _)| *d != X_HEADER && *d >= t.datasets.len()) {
        st.edit_header = None;
    }
}

/// Computes initial column widths and whether the `TableBuilder` column layout should be reset.
fn column_widths(
    t: &DataTable,
    cols: &[GridCol],
    col_width: f32,
    font_size: f32,
    st: &mut TableUi,
) -> (Vec<f32>, bool) {
    // Columns as wide as their content (unless the user chose a width). They are fitted again
    // only when the columns change (a data set added or removed, another column width, the
    // first values of an empty table): a width set with the mouse stays while values are
    // typed.
    let widths: Vec<f32> = cols
        .iter()
        .map(|&c| {
            if col_width > 0.0 && c != GridCol::RowTitle {
                col_width
            } else {
                auto_width(t, c, font_size)
            }
        })
        .collect();
    let width_key: Vec<u32> = vec![
        cols.len() as u32,
        col_width.round() as u32,
        font_size.round() as u32,
        u32::from(t.used_rows() > 0),
        u32::from(t.row_titles.iter().any(|s| !s.trim().is_empty())),
    ];
    let refit = st.width_key != width_key;
    st.width_key = width_key;
    (widths, refit)
}

/// Infers uniform decimal counts per numeric column when the table has no fixed decimal format.
fn column_decimals(t: &DataTable, cols: &[GridCol]) -> Vec<Option<u8>> {
    // Numbers of a column shown with the same decimals (those of its most precise value), as
    // long as the table has no decimal format of its own.
    cols.iter()
        .map(|&c| {
            let dates = matches!(t.x_format, XFormat::Dates | XFormat::ElapsedTime)
                && c == GridCol::X
                || t.x_format == XFormat::StartEndDates
                    && matches!(c, GridCol::X | GridCol::XError);
            let plain = c != GridCol::RowTitle && !dates;
            (plain && t.decimals.is_none())
                .then(|| {
                    (0..t.used_rows().min(5000))
                        .filter_map(|r| match t.cell(c, r).value {
                            CellValue::Number(x) if x.is_finite() => Some(decimals_of(x)),
                            _ => None,
                        })
                        .max()
                })
                .flatten()
        })
        .collect()
}

/// Renders the horizontally scrollable `TableBuilder` (three-row header + virtualized body).
fn render_grid(ui: &mut egui::Ui, view: &GridView<'_>, st: &mut TableUi, events: &mut GridEvents) {
    egui::ScrollArea::horizontal().id_salt(("table_h", view.id)).auto_shrink([false, false]).show(
        ui,
        |ui| {
            // Cells side by side: the grid lines meet, as in a spreadsheet.
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let groups_painter = ui.painter().clone();
            let mut builder = TableBuilder::new(ui)
                .id_salt(("table", view.id))
                .striped(false)
                .resizable(true)
                .drag_to_scroll(false)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(42.0).resizable(false).clip(true));
            if view.refit {
                builder.reset();
            }
            if let Some((r, _)) = view.scroll_to {
                builder = builder.scroll_to_row(r, None);
            }
            for w in view.widths {
                // Clipped: a column narrows as fast as the mouse moves (otherwise it cannot
                // be narrower than its content, a few points per frame).
                builder = builder.column(Column::initial(*w).at_least(30.0).clip(true));
            }
            // Header of three compact rows: the group (X, A, B…), the title of the column
            // or data set, and the subcolumn (A1, A2…). Group and title are painted after
            // the table finishes so TableBuilder's column resize separators never cut through
            // spanning group labels or dataset titles.
            let mut corner = egui::Rect::NOTHING;
            let mut head: Vec<egui::Rect> = vec![egui::Rect::NOTHING; view.cols.len()];
            builder
                .header(HEADER_ROW_H * 3.0, |header| {
                    render_header(header, &mut corner, &mut head, view, st, events);
                })
                .body(|body| {
                    body.rows(view.row_h, view.n_rows, |mut row| {
                        let r = row.index();
                        row.col(|ui| render_row_number(ui, view, st, r, events));
                        for (ci, &c) in view.cols.iter().enumerate() {
                            row.col(|ui| {
                                if view.scroll_to == Some((r, ci)) {
                                    ui.scroll_to_rect(ui.max_rect(), None);
                                }
                                let is_cursor = st.cursor == (r, ci);
                                if is_cursor && st.editing.is_some() {
                                    render_cell_editor(ui, view, st, (r, ci, c), events);
                                } else {
                                    render_data_cell(ui, view, st, (r, ci, c), is_cursor, events);
                                }
                            });
                        }
                    });
                });
            let small = egui::FontId::proportional(11.0);
            paint_group_headers(&groups_painter, corner, &head, view, st, &small);
        },
    );
}

/// Compact tag shown in the top-left corner cell of the spreadsheet grid.
fn corner_tag(kind: TableKind) -> &'static str {
    match kind {
        TableKind::XY => "XY",
        TableKind::Column => "1F",
        TableKind::Grouped => "2F",
        TableKind::Contingency => "Cont",
        TableKind::Survival => "Surv",
        TableKind::PartsOfWhole => "Prop",
        TableKind::MultipleVariables => "Multi",
        TableKind::Nested => "Nest",
    }
}

/// Renders the corner cell and individual column subheaders, recording rects for spanning headers.
fn render_header(
    mut header: egui_extras::TableRow<'_, '_>,
    corner: &mut egui::Rect,
    head: &mut [egui::Rect],
    view: &GridView<'_>,
    st: &mut TableUi,
    events: &mut GridEvents,
) {
    let p = view.palette;
    let small = egui::FontId::proportional(11.0);
    header.col(|ui| {
        *corner = ui.max_rect();
        // A click on the corner changes the format (and the type) of the table.
        let r = ui.interact(*corner, ui.id().with("table_corner"), Sense::CLICK);
        if r.on_hover_text(crate::i18n::tr_args(
            "Table type: {} (click to change it)",
            &[&tr(view.table.kind.label())],
        ))
        .clicked()
            && view.interactive
        {
            events.change_format = true;
        }
        ui.painter().rect_filled(*corner, 0.0, p.faint);
        ui.painter().text(
            corner.center(),
            egui::Align2::CENTER_CENTER,
            corner_tag(view.table.kind),
            crate::theme::semibold(10.5),
            p.accent,
        );
    });
    for (ci, &c) in view.cols.iter().enumerate() {
        header.col(|ui| {
            head[ci] = render_col_header(ui, view, st, (ci, c), &small, events);
        });
    }
}

/// Renders one column's three-row header cell, inline title editor, and variable-type menu.
fn render_col_header(
    ui: &mut egui::Ui,
    view: &GridView<'_>,
    st: &mut TableUi,
    col: (usize, GridCol),
    small: &egui::FontId,
    events: &mut GridEvents,
) -> egui::Rect {
    let (ci, c) = col;
    let p = view.palette;
    let full = ui.max_rect();
    let row = |k: f32| {
        egui::Rect::from_min_size(
            full.min + egui::vec2(0.0, HEADER_ROW_H * k),
            egui::vec2(full.width(), HEADER_ROW_H),
        )
    };
    ui.painter().rect_filled(full, 0.0, p.faint);
    // The column of the active cell, and the columns selected, stand out.
    let chosen = st.cols().contains(&ci);
    if chosen {
        ui.painter().rect_filled(row(2.0), 0.0, p.accent.gamma_multiply(0.16));
    }
    let group =
        ui.interact(row(0.0).union(row(1.0)), ui.id().with(("table_group", ci)), Sense::CLICK);
    let sub = ui.interact(row(2.0), ui.id().with(("table_sub", ci)), Sense::CLICK);
    record_col_header(ci, sub.rect);
    let (_, sub_label) = header_label(view.table, c);
    ui.painter().with_clip_rect(row(2.0)).text(
        row(2.0).center(),
        egui::Align2::CENTER_CENTER,
        sub_label,
        if chosen { crate::theme::semibold(10.5) } else { small.clone() },
        if chosen { p.accent } else { p.text_weak },
    );
    // Title being edited (double-click on the title of a data set).
    if let (Some(d), Some((hd, text))) = (header_target(c), &mut st.edit_header)
        && *hd == d
    {
        let r = ui.put(
            row(1.0).shrink2(egui::vec2(2.0, 1.0)),
            egui::TextEdit::singleline(text).font(small.clone()).margin(egui::vec2(2.0, 0.0)),
        );
        if st.focus_header {
            r.request_focus();
            st.focus_header = false;
            st.opening = 0;
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            events.header_cancel = true;
        } else if r.lost_focus() {
            events.header_commit = Some((d, text.clone()));
        }
    }
    let shift = ui.input(|i| i.modifiers.shift);
    if crate::app::double_clicked(&group) && !view.frozen && view.interactive {
        events.header_edit_start = match c {
            GridCol::Y(d, _) => Some(d),
            GridCol::X | GridCol::XError => Some(X_HEADER),
            GridCol::RowTitle => None,
        };
    } else if group.clicked() {
        events.select_group = Some(ci);
    }
    if sub.clicked() {
        events.select_col = Some((ci, shift));
    }
    let group =
        group.on_hover_text(tr("Click to select the data set, double-click to edit its title"));
    let sub = sub.on_hover_text(tr("Click to select the column"));
    if let GridCol::Y(d, _) = c
        && view.table.kind == TableKind::MultipleVariables
    {
        for r in [&group, &sub] {
            r.context_menu(|ui| {
                for vt in VariableType::ALL {
                    if ui.button(tr(vt.label())).clicked() {
                        events.var_type = Some((d, vt));
                        ui.close();
                    }
                }
            });
        }
    }
    full
}

/// Paints spanning group letters, dataset titles, and dividing rules across the header band.
fn paint_group_headers(
    groups_painter: &egui::Painter,
    corner: egui::Rect,
    head: &[egui::Rect],
    view: &GridView<'_>,
    st: &TableUi,
    small: &egui::FontId,
) {
    let hr = HEADER_ROW_H;
    let p = view.palette;
    let area = head.iter().fold(corner, |a, r| if r.is_finite() { a.union(*r) } else { a });
    let paint = groups_painter.with_clip_rect(area.intersect(groups_painter.clip_rect()));
    let line = egui::Stroke::new(0.6, p.border);
    let strong = egui::Stroke::new(1.0, p.border_strong);
    paint.line_segment([area.left_bottom(), area.right_bottom()], strong);
    let mut k = 0;
    while k < view.cols.len() {
        let key = group_of(view.cols[k]);
        let mut e = k;
        while e + 1 < view.cols.len() && group_of(view.cols[e + 1]) == key {
            e += 1;
        }
        let span = head[k].union(head[e]);
        if span.is_finite() {
            let top = egui::Rect::from_min_size(span.min, egui::vec2(span.width(), hr));
            let mid = top.translate(egui::vec2(0.0, hr));
            let editing = header_target(view.cols[k])
                .is_some_and(|d| st.edit_header.as_ref().is_some_and(|(hd, _)| *hd == d));
            // Paint a continuous header background over the spanning rows so TableBuilder's
            // internal column separators never cut through spanning labels or dataset titles.
            paint.rect_filled(if editing { top } else { top.union(mid) }, 0.0, p.faint);
            let (group_label, title, placeholder) = group_texts(view.table, view.cols[k]);
            paint.text(
                top.center(),
                egui::Align2::CENTER_CENTER,
                group_label,
                crate::theme::semibold(11.0),
                p.text_weak,
            );
            if !editing {
                let (text, color) = if title.is_empty() {
                    (placeholder, p.text_weak.gamma_multiply(0.7))
                } else {
                    (title, p.text)
                };
                paint.with_clip_rect(mid.intersect(paint.clip_rect())).text(
                    mid.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    small.clone(),
                    color,
                );
            }
            // Lines: between the rows of the header, around each group.
            paint.line_segment(
                [
                    span.left_top() + egui::vec2(0.0, hr * 2.0),
                    span.right_top() + egui::vec2(0.0, hr * 2.0),
                ],
                line,
            );
            paint.line_segment([span.right_top(), span.right_bottom()], strong);
            for rect in &head[k..e] {
                let x = rect.right();
                paint.line_segment(
                    [egui::pos2(x, span.top() + hr * 2.0), egui::pos2(x, span.bottom())],
                    line,
                );
            }
        }
        k = e + 1;
    }
    paint.line_segment([corner.right_top(), corner.right_bottom()], strong);
}

/// Renders the row-number gutter cell on the left of row `r`.
fn render_row_number(
    ui: &mut egui::Ui,
    view: &GridView<'_>,
    st: &TableUi,
    r: usize,
    events: &mut GridEvents,
) {
    let p = view.palette;
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::CLICK);
    let chosen = view.interactive && st.rows().contains(&r);
    ui.painter().rect_filled(
        rect,
        0.0,
        if chosen { p.accent.gamma_multiply(0.16) } else { p.faint },
    );
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(0.5, view.grid_color),
    );
    ui.painter().line_segment(
        [rect.right_top(), rect.right_bottom()],
        egui::Stroke::new(1.0, p.border_strong),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{}", r + 1),
        if chosen { crate::theme::semibold(10.5) } else { egui::FontId::proportional(10.5) },
        if chosen { p.accent } else { p.text_weak },
    );
    record_row_header(r, resp.rect);
    if resp.clicked() {
        events.select_row = Some((r, ui.input(|i| i.modifiers.shift)));
    }
}

/// Renders the active in-cell text editor (including row-title autocomplete and commit keys).
fn render_cell_editor(
    ui: &mut egui::Ui,
    view: &GridView<'_>,
    st: &mut TableUi,
    cell: (usize, usize, GridCol),
    events: &mut GridEvents,
) {
    let (r, ci, c) = cell;
    let text = st.editing.as_mut().expect("editing");
    let resp = ui.add(
        egui::TextEdit::singleline(text)
            // The same id while the rows scroll, or the editor would lose the focus.
            .id(ui.id().with("editor"))
            .desired_width(f32::INFINITY)
            .lock_focus(true)
            .font(egui::FontId::proportional(view.font_size)),
    );
    // Tab, arrows and Escape belong to the editor: they validate or
    // cancel it instead of moving the keyboard focus elsewhere.
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            resp.id,
            egui::EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
    if st.focus_edit {
        // At the next frame if an arrow came with the text: egui would pass the focus on to the
        // widget next to the editor.
        use egui::Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
        let arrows = [ArrowDown, ArrowLeft, ArrowRight, ArrowUp];
        if ui.input(|i| arrows.into_iter().any(|k| i.key_pressed(k))) {
            return;
        }
        resp.request_focus();
        // Typing replaces the cell: the caret goes after the typed characters.
        st.edit_typed_len = text.chars().count();
        // The first characters typed may already be completed.
        let added = (view.autocomplete && st.edit_typed && c == GridCol::RowTitle)
            .then(|| complete_title(text, &view.table.row_titles, r))
            .flatten();
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), resp.id) {
            let end = egui::text::CCursor::new(text.chars().count());
            let range = match added {
                Some((a, b)) => egui::text::CCursorRange::two(
                    egui::text::CCursor::new(a),
                    egui::text::CCursor::new(b),
                ),
                None => egui::text::CCursorRange::one(end),
            };
            state.cursor.set_char_range(Some(range));
            state.store(ui.ctx(), resp.id);
        }
        st.focus_edit = false;
        return;
    }
    // It has had the focus since the previous frame and keeps it on Tab: keystrokes may come.
    st.opening = 0;
    // Autocompletion of row titles (View preferences): the rest of an existing title is
    // proposed, selected, as in a spreadsheet; typing goes on, Enter accepts it.
    if view.autocomplete && c == GridCol::RowTitle && resp.changed() {
        let n = text.chars().count();
        if n > st.edit_typed_len
            && let Some((a, b)) = complete_title(text, &view.table.row_titles, r)
            && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), resp.id)
        {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(a),
                egui::text::CCursor::new(b),
            )));
            state.store(ui.ctx(), resp.id);
        }
        st.edit_typed_len = n;
    }
    // The Shift that counts is that of the key, not of the end of the frame.
    let step = ui.input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key { key, pressed: true, modifiers: m, .. } => {
                closing_step(*key, m.shift, st.edit_typed)
            }
            _ => None,
        })
    });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        st.editing = None;
        ui.memory_mut(|m| m.surrender_focus(resp.id));
    } else if let Some((dr, dc)) = step {
        events.commit = Some((r, ci, text.clone()));
        st.editing = None;
        let to = (r as i64 + dr, ci as i64 + dc);
        st.move_to(to, false, (view.n_rows, view.cols.len()));
        ui.memory_mut(|m| m.surrender_focus(resp.id));
    } else if resp.lost_focus() {
        // Clicked elsewhere: the value is kept, the cursor stays.
        events.commit = Some((r, ci, text.clone()));
        st.editing = None;
    }
}

/// Renders one non-editing data cell, its borders, value text, mouse selection, and context menu.
fn render_data_cell(
    ui: &mut egui::Ui,
    view: &GridView<'_>,
    st: &mut TableUi,
    pos: (usize, usize, GridCol),
    is_cursor: bool,
    events: &mut GridEvents,
) {
    let (r, ci, c) = pos;
    let cell = view.table.cell(c, r);
    let (rect, resp) = ui.allocate_exact_size(
        ui.available_size(),
        if view.interactive { Sense::CLICK | Sense::DRAG } else { Sense::hover() },
    );
    record_cell_rect((r, ci), rect);
    let bg = if st.selected(r, ci) {
        Some(view.sel_color)
    } else {
        cell.color.color().filter(|_| cell.color != Highlight::None).map(c32)
    };
    if let Some(b) = bg {
        ui.painter().rect_filled(rect, 0.0, b);
    }
    let last = view.cols.get(ci + 1).is_none_or(|n| group_of(*n) != group_of(c));
    ui.painter().line_segment(
        [rect.right_top(), rect.right_bottom()],
        if last {
            egui::Stroke::new(1.0, view.palette.border_strong)
        } else {
            egui::Stroke::new(0.5, view.grid_color)
        },
    );
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(0.5, view.grid_color),
    );
    if is_cursor && view.interactive {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            0.0,
            egui::Stroke::new(1.5, ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
    let stray_text = paint_cell_text(ui, view, &cell, rect, (r, ci, c));
    if !view.interactive {
        return;
    }
    let resp = if stray_text {
        resp.on_hover_text(tr("Not a number: kept as text, ignored by analyses"))
    } else {
        resp
    };
    // Mouse selection: click, Shift+click, drag over cells.
    if resp.drag_started() {
        st.drag_select = true;
        if !ui.input(|i| i.modifiers.shift) {
            st.anchor = (r, ci);
        }
        st.cursor = (r, ci);
    }
    if st.drag_select && view.primary_down && view.pointer.is_some_and(|p| rect.contains(p)) {
        st.cursor = (r, ci);
    }
    if resp.clicked() {
        events.clicked = Some((r, ci, ui.input(|i| i.modifiers.shift), false));
    }
    if crate::app::double_clicked(&resp) {
        events.clicked = Some((r, ci, false, true));
    }
    // The context menu acts on the selection; a click outside it selects the clicked cell first.
    if resp.secondary_clicked() && !st.selected(r, ci) {
        st.select(r, ci);
    }
    resp.context_menu(|ui| cell_context_menu(ui, st));
}

/// Paints the formatted cell text and returns whether stray text appeared in a numeric column.
fn paint_cell_text(
    ui: &egui::Ui,
    view: &GridView<'_>,
    cell: &variance_engine::core::table::Cell,
    rect: egui::Rect,
    pos: (usize, usize, GridCol),
) -> bool {
    let (r, ci, c) = pos;
    let mut s = match (cell.value.clone(), view.decimals[ci]) {
        (CellValue::Number(x), Some(d)) if x.is_finite() => {
            let v = format!("{x:.*}", usize::from(d));
            if cell.excluded { format!("{v}*") } else { v }
        }
        _ => view.table.display_cell(c, r),
    };
    // Text where numbers are expected is flagged: analyses ignore it.
    let stray_text = numeric_column(view.table, c) && matches!(cell.value, CellValue::Text(_));
    if !s.is_empty() {
        let color = if cell.excluded {
            Color32::from_rgb(70, 110, 200)
        } else if stray_text {
            view.palette.red
        } else {
            view.text_color
        };
        let numeric = matches!(cell.value, CellValue::Number(_));
        if let CellValue::Number(x) = cell.value {
            // A number too wide for its column loses digits, never its integer part.
            s = fit_number(ui, x, &s, rect.width() - 8.0, view.font_size, cell.excluded);
        }
        let (pos, align) = if numeric && c != GridCol::RowTitle {
            (rect.right_center() - egui::vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER)
        } else {
            (rect.left_center() + egui::vec2(4.0, 0.0), egui::Align2::LEFT_CENTER)
        };
        let mut font = egui::FontId::proportional(view.font_size);
        if stray_text {
            font.size *= 0.95;
        }
        ui.painter().with_clip_rect(rect).text(pos, align, s, font, color);
    }
    stray_text
}

/// Right-click context menu for data table cells.
fn cell_context_menu(ui: &mut egui::Ui, st: &mut TableUi) {
    use crate::icons::Icon;
    use crate::menus::widgets::{Leading, action_row, sep, style_menu};
    style_menu(ui);
    let mut entry = |ui: &mut egui::Ui, icon: Option<Icon>, label: &str, sc: &str, cmd: Cmd| {
        let leading = icon.map_or(Leading::None, Leading::Icon);
        if action_row(ui, true, leading, label, sc) {
            st.focus_edit = false;
            PENDING.with(|p| p.borrow_mut().push(cmd));
        }
    };
    entry(ui, Some(Icon::Cut), "Cut", "Ctrl+X", Cmd::Cut);
    entry(ui, Some(Icon::Copy), "Copy", "Ctrl+C", Cmd::Copy);
    entry(ui, Some(Icon::Paste), "Paste", "Ctrl+V", Cmd::Paste);
    entry(ui, Some(Icon::PasteSpecial), "Paste Transposed", "", Cmd::PasteTranspose);
    entry(ui, Some(Icon::PasteSpecial), "Paste Special…", "Ctrl+Shift+V", Cmd::PasteSpecial);
    sep(ui);
    entry(ui, Some(Icon::Import), "Import Data…", "", Cmd::Import);
    entry(ui, Some(Icon::Exclude), "Exclude / Include Values", "Ctrl+Shift+D", Cmd::ExcludeValues);
    entry(ui, Some(Icon::Points), "Point Style…", "", Cmd::FormatPointsDialog);
    entry(ui, Some(Icon::Delete), "Clear", "Del", Cmd::ClearCells);
    sep(ui);
    entry(ui, Some(Icon::NewSheet), "Insert…", "", Cmd::InsertDialog);
    entry(ui, Some(Icon::Delete), "Delete…", "", Cmd::DeleteDialog);
    entry(ui, Some(Icon::NewSheet), "Insert Rows", "", Cmd::InsertRows);
    entry(ui, Some(Icon::Delete), "Delete Rows", "", Cmd::DeleteRows);
    entry(ui, Some(Icon::NewSheet), "Insert Data Set", "", Cmd::InsertDataSet);
    entry(ui, Some(Icon::Delete), "Delete Data Set", "", Cmd::DeleteDataSet);
    entry(ui, Some(Icon::NewSheet), "Add a Subcolumn", "", Cmd::OneMoreSubcolumn);
    sep(ui);
    entry(ui, Some(Icon::NumberFormat), "Decimal Places…", "", Cmd::NumberFormatDialog);
    entry(ui, Some(Icon::Table), "Column Width…", "", Cmd::ColumnWidthDialog);
    entry(ui, Some(Icon::Text), "Column Names…", "", Cmd::ColumnTitlesDialog);
    sep(ui);
    entry(ui, Some(Icon::FontLarger), "Larger Text", "Ctrl+Shift+.", Cmd::FontSize(1.0));
    entry(ui, Some(Icon::FontSmaller), "Smaller Text", "Ctrl+Shift+,", Cmd::FontSize(-1.0));
}

/// Applies all deferred header, selection, edit, and context-menu actions after grid rendering.
fn apply_grid_events(
    app: &mut App,
    id: SheetId,
    t: &DataTable,
    cols: &[GridCol],
    frozen: bool,
    events: GridEvents,
) {
    let used_rows = t.used_rows().max(1);
    if events.change_format {
        app.cmd(Cmd::FormatTable);
    }
    let st = &mut app.ui.table;
    if let Some((c, shift)) = events.select_col {
        if shift {
            st.anchor.0 = 0;
        } else {
            st.anchor = (0, c);
        }
        st.cursor = (used_rows - 1, c);
    }
    if let Some(ci) = events.select_group {
        // Every subcolumn of the group clicked.
        let key = group_of(cols[ci]);
        let first = (0..=ci).rev().take_while(|&k| group_of(cols[k]) == key).last().unwrap_or(ci);
        let last = (ci..cols.len()).take_while(|&k| group_of(cols[k]) == key).last().unwrap_or(ci);
        st.anchor = (0, first);
        st.cursor = (used_rows - 1, last);
    }
    if let Some((r, shift)) = events.select_row {
        if shift {
            st.anchor.1 = 0;
        } else {
            st.anchor = (r, 0);
        }
        st.cursor = (r, cols.len() - 1);
    }
    if let Some((r, c, shift, double)) = events.clicked {
        if !(shift && st.selected(r, c)) || double {
            st.cursor = (r, c);
            if !shift {
                st.anchor = (r, c);
            }
        }
        if double && !frozen {
            st.open_editor(t.edit_text(cols[c], r), false);
        }
    }
    if let Some(d) = events.header_edit_start {
        st.edit_header =
            Some((d, if d == X_HEADER { t.x_title.clone() } else { t.datasets[d].title.clone() }));
        st.focus_header = true;
        st.opening = OPENING_FRAMES;
    }
    if events.header_cancel {
        st.edit_header = None;
    }
    if let Some((r, c, text)) = events.commit {
        commit_edit(app, id, t, cols[c], r, &text);
    }
    if let Some((d, text)) = events.header_commit {
        app.ui.table.edit_header = None;
        let label = if d == X_HEADER { "Rename X column" } else { "Rename data set" };
        let _ = app.session.edit_table(id, label, |t| {
            if d == X_HEADER {
                t.x_title = text;
            } else if let Some(ds) = t.datasets.get_mut(d) {
                ds.title = text;
            }
        });
    }
    if let Some((d, vt)) = events.var_type {
        let _ = app.session.edit_table(id, "Variable type", |t| t.datasets[d].var_type = vt);
    }
    PENDING.with(|p| {
        for c in p.borrow_mut().drain(..) {
            app.cmd(c);
        }
    });
}

thread_local! {
    /// Commands queued from cell context menus inside the `TableBuilder` closure.
    static PENDING: std::cell::RefCell<Vec<Cmd>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Records a subcolumn header's screen rectangle during headless UI tests.
#[cfg(not(test))]
fn record_col_header(_ci: usize, _rect: egui::Rect) {}

/// Records a row-number header's screen rectangle during headless UI tests.
#[cfg(not(test))]
fn record_row_header(_row: usize, _rect: egui::Rect) {}

/// Records a data cell's screen rectangle during headless UI tests.
#[cfg(not(test))]
fn record_cell_rect(_pos: (usize, usize), _rect: egui::Rect) {}

#[cfg(test)]
fn record_col_header(ci: usize, rect: egui::Rect) {
    COL_HEADERS.with(|m| m.borrow_mut().insert(ci, rect));
}

#[cfg(test)]
fn record_row_header(row: usize, rect: egui::Rect) {
    ROW_HEADERS.with(|m| m.borrow_mut().insert(row, rect));
}

#[cfg(test)]
fn record_cell_rect(pos: (usize, usize), rect: egui::Rect) {
    CELL_RECTS.with(|m| m.borrow_mut().insert(pos, rect));
}

#[cfg(test)]
thread_local! {
    /// Screen rectangles of the cells drawn at the last frame (headless tests).
    pub static CELL_RECTS: std::cell::RefCell<std::collections::HashMap<(usize, usize), egui::Rect>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// Screen rectangles of the row numbers.
    pub static ROW_HEADERS: std::cell::RefCell<std::collections::HashMap<usize, egui::Rect>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// Screen rectangles of the column headers (subcolumn labels).
    pub static COL_HEADERS: std::cell::RefCell<std::collections::HashMap<usize, egui::Rect>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}
