//! Rich-text notes editor for info sheets: markup layout, selection formatting, and toolbar.

use super::{
    LINK, NotesMark, PX_PER_IN, PX_PER_PT, RowOp, clipboard_text, edit, notes_id, open_url,
};
use crate::app::App;
use crate::commands::Cmd;
use crate::dialogs::CharSet;
use crate::i18n::tr;
use crate::icons::Icon;
use eframe::egui;
use egui::text::{CCursor, CCursorRange, LayoutJob, LayoutSection, TextFormat};
use egui::{Color32, FontFamily, FontId, Galley};
use std::sync::Arc;
use variance_engine::core::SheetId;
use variance_engine::core::info::{InfoSheet, NotesFont, NotesFormat};
use variance_engine::core::markup::{self, Piece, RunStyle, Script};
use variance_engine::core::style::Color;

/// Font families of the notes (the named families exist when the system fonts were found)
/// and their ascents as a fraction of the size.
pub(super) struct Families {
    /// Regular proportional font family.
    regular: FontFamily,
    /// Bold proportional font family.
    bold: FontFamily,
    /// Regular monospace font family.
    mono: FontFamily,
    /// Bold monospace font family.
    mono_bold: FontFamily,
    /// Ascent of `regular`, `bold`, `mono`, `mono_bold`.
    ascent: [f32; 4],
    /// Ascent of the font of the markup tags.
    tag_ascent: f32,
}

impl Families {
    /// Resolves available system/fallback font families and measures their glyph ascents.
    pub(super) fn of(ui: &egui::Ui) -> Self {
        let known = ui.fonts(eframe::epaint::Fonts::families);
        let named = |n: &str| Some(FontFamily::Name(n.into())).filter(|f| known.contains(f));
        let mono = named("Courier").unwrap_or(FontFamily::Monospace);
        let families = [
            named(crate::theme::GRAPH).unwrap_or(FontFamily::Proportional),
            named("Bold").unwrap_or(FontFamily::Proportional),
            mono.clone(),
            named("CourierBold").unwrap_or(mono),
        ];
        // The baseline of a lone glyph sits one ascent below the top of its row.
        let ascent = |family: &FontFamily| {
            let format =
                TextFormat { font_id: FontId::new(100.0, family.clone()), ..Default::default() };
            let g = ui.fonts(|f| f.layout_job(LayoutJob::single_section("x".into(), format)));
            g.rows.first().and_then(|r| r.row.glyphs.first()).map_or(0.9, |gl| gl.pos.y / 100.0)
        };
        let [regular, bold, mono, mono_bold] = families;
        Self {
            ascent: [ascent(&regular), ascent(&bold), ascent(&mono), ascent(&mono_bold)],
            tag_ascent: ascent(&FontFamily::Monospace),
            regular,
            bold,
            mono,
            mono_bold,
        }
    }

    /// Maps `(mono, bold)` flags to an index in `0..4`.
    fn index(mono: bool, bold: bool) -> usize {
        usize::from(mono) * 2 + usize::from(bold)
    }

    /// Returns the resolved [`FontFamily`] and ascent fraction for `(mono, bold)`.
    fn pick(&self, mono: bool, bold: bool) -> (FontFamily, f32) {
        let k = Self::index(mono, bold);
        let family = [&self.regular, &self.bold, &self.mono, &self.mono_bold][k].clone();
        (family, self.ascent[k])
    }
}

/// Converts a core RGB [`Color`] into an opaque [`Color32`].
fn color32(c: Color) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

/// Text format of a run of the notes. Every run is aligned on the bottom of its row with
/// a line height of `ascent + below (+ shift)`, which puts all the baselines of a row at
/// the same height (`below` under the bottom), raises superscripts and lowers subscripts.
fn run_format(style: &RunStyle, f: &NotesFormat, fam: &Families, below: f32) -> TextFormat {
    let base = style.size.unwrap_or(f.size) * PX_PER_PT;
    let bold = style.bold || f.bold;
    let mono = style.mono || f.font == NotesFont::Monospace;
    let color = if style.link { LINK } else { color32(style.color.unwrap_or(f.color)) };
    let size = if style.script == Script::Normal { base } else { base * 0.7 };
    let (family, ascent) = fam.pick(mono, bold);
    let shift = match style.script {
        Script::Normal => 0.0,
        Script::Super => 0.35 * base,
        Script::Sub => -0.15 * base,
    };
    let mut fmt = TextFormat {
        font_id: FontId::new(size, family),
        color,
        italics: style.italic || f.italic,
        line_height: Some((ascent * size + below + shift).max(1.0)),
        valign: egui::Align::BOTTOM,
        ..Default::default()
    };
    if style.underline || style.link {
        fmt.underline = egui::Stroke::new((size / 14.0).max(1.0), color);
    }
    fmt
}

/// Layout job of the notes: one section per run (split at line breaks so that every
/// paragraph can get its first-line indent), tags dimmed, tabs in sections of their own.
/// Returns the job and the indices of the tab sections.
pub(super) fn notes_job(
    text: &str,
    f: &NotesFormat,
    fam: &Families,
    wrap: f32,
) -> (LayoutJob, Vec<usize>) {
    let mut job = LayoutJob { text: text.to_string(), ..Default::default() };
    job.wrap.max_width = if f.wrap { wrap } else { f32::INFINITY };
    let first = f.paragraph_indent * PX_PER_IN;
    let base = f.size * PX_PER_PT;
    // Space under the baseline: the line height of the notes minus the ascent of their font.
    let (_, ascent) = fam.pick(f.font == NotesFont::Monospace, f.bold);
    let below = base * (1.2 * f.line_spacing - ascent);
    let tag_size = (base * 0.75).max(7.0);
    let tag_format = TextFormat {
        font_id: FontId::new(tag_size, FontFamily::Monospace),
        color: Color32::from_gray(150),
        line_height: Some((fam.tag_ascent * tag_size + below).max(1.0)),
        valign: egui::Align::BOTTOM,
        ..Default::default()
    };
    let mut tabs = Vec::new();
    let mut paragraph_start = true;
    let mut push = |job: &mut LayoutJob,
                    range: std::ops::Range<usize>,
                    format: TextFormat,
                    tabs: &mut Vec<usize>| {
        // Split at line breaks (kept at the end of their line) and around tabs.
        let mut start = range.start;
        for (k, ch) in text[range.clone()].char_indices() {
            let at = range.start + k;
            let cut_before = ch == '\t' && at > start;
            if cut_before {
                job.sections.push(LayoutSection {
                    leading_space: if paragraph_start { first } else { 0.0 },
                    byte_range: start..at,
                    format: format.clone(),
                });
                paragraph_start = false;
                start = at;
            }
            if ch == '\t' || ch == '\n' {
                let end = at + ch.len_utf8();
                if ch == '\t' {
                    tabs.push(job.sections.len());
                }
                job.sections.push(LayoutSection {
                    leading_space: if paragraph_start { first } else { 0.0 },
                    byte_range: start..end,
                    format: format.clone(),
                });
                paragraph_start = ch == '\n';
                start = end;
            }
        }
        if start < range.end {
            job.sections.push(LayoutSection {
                leading_space: if paragraph_start { first } else { 0.0 },
                byte_range: start..range.end,
                format,
            });
            paragraph_start = false;
        }
    };
    for piece in markup::parse(text) {
        match piece {
            Piece::Tag(r) => push(&mut job, r, tag_format.clone(), &mut tabs),
            Piece::Text(r, style) => {
                push(&mut job, r, run_format(&style, f, fam, below), &mut tabs);
            }
        }
    }
    (job, tabs)
}

/// Lays out the notes; tabs advance to the next tab stop, measured from the left edge of
/// the page (`left` = left indent in pixels).
pub(super) fn notes_galley(
    ui: &egui::Ui,
    text: &str,
    f: &NotesFormat,
    fam: &Families,
    wrap: f32,
    left: f32,
) -> Arc<Galley> {
    let (mut job, tabs) = notes_job(text, f, fam, wrap);
    let mut galley = ui.fonts(|fo| fo.layout_job(job.clone()));
    if tabs.is_empty() {
        return galley;
    }
    let stop = f.tab_spacing.max(0.05) * PX_PER_IN;
    // Leading space of each tab section before any adjustment (the first-line indent when
    // the tab starts a paragraph).
    let base: Vec<f32> = tabs.iter().map(|&si| job.sections[si].leading_space).collect();
    // Each pass places the tabs whose preceding text is settled: the leading space of a
    // tab section makes the following text start at the next tab stop.
    for _ in 0..8 {
        let mut changed = false;
        for (k, &si) in tabs.iter().enumerate() {
            let s = &job.sections[si];
            let index = text[..s.byte_range.start].chars().count();
            let x = galley.pos_from_cursor(CCursor { index, prefer_next_row: true }).min.x;
            let pen = x - (s.leading_space - base[k]);
            let tab_w = ui.fonts(|fo| fo.glyph_width(&s.format.font_id, '\t'));
            let target = (((left + pen) / stop).floor() + 1.0) * stop - left;
            let lead = base[k] + ((target - pen - tab_w) * 2.0).round() / 2.0;
            if (lead - s.leading_space).abs() > 0.4 {
                job.sections[si].leading_space = lead;
                changed = true;
            }
        }
        if !changed {
            break;
        }
        galley = ui.fonts(|fo| fo.layout_job(job.clone()));
    }
    galley
}

/// Converts a UTF-8 character index into a byte offset inside `text`.
fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices().nth(char_index).map_or(text.len(), |(b, _)| b)
}

/// Converts a byte offset inside `text` into a UTF-8 character count.
fn char_index(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())].chars().count()
}

/// Selected byte range of the notes editor (the cursor when nothing is selected).
pub(super) fn selection(ctx: &egui::Context, id: SheetId, text: &str) -> std::ops::Range<usize> {
    let range = egui::TextEdit::load_state(ctx, notes_id(id)).and_then(|s| s.cursor.char_range());
    match range {
        Some(r) => {
            let [a, b] = r.sorted_cursors();
            byte_index(text, a.index)..byte_index(text, b.index)
        }
        None => text.len()..text.len(),
    }
}

/// Updates the `egui::TextEdit` cursor selection to byte `range` and focuses the notes widget.
pub(super) fn set_selection(
    ctx: &egui::Context,
    id: SheetId,
    text: &str,
    range: std::ops::Range<usize>,
) {
    let tid = notes_id(id);
    let mut state = egui::TextEdit::load_state(ctx, tid).unwrap_or_default();
    let (a, b) = (char_index(text, range.start), char_index(text, range.end));
    state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
    state.store(ctx, tid);
    ctx.memory_mut(|m| m.request_focus(tid));
}

/// Formats the selected text of the notes (or removes that format when the selection is
/// already enclosed in it).
pub fn apply_mark(app: &mut App, ctx: &egui::Context, id: SheetId, mark: &NotesMark) {
    let Some(text) =
        app.session.project.sheet(id).and_then(|s| s.as_info()).map(|i| i.notes.clone())
    else {
        return;
    };
    let sel = selection(ctx, id, &text);
    let (open, close) = mark.tags();
    let (new, range) = markup::toggle(&text, sel, &open, &close);
    let label = "Format notes";
    edit(app, id, label, |i| i.notes = new.clone());
    set_selection(ctx, id, &new, range);
}

/// Inserts text at the cursor of the notes, replacing the selection.
pub fn insert_text(app: &mut App, ctx: &egui::Context, id: SheetId, insert: &str) {
    let Some(text) =
        app.session.project.sheet(id).and_then(|s| s.as_info()).map(|i| i.notes.clone())
    else {
        return;
    };
    let sel = selection(ctx, id, &text);
    let new = format!("{}{insert}{}", &text[..sel.start], &text[sel.end..]);
    let at = sel.start + insert.len();
    edit(app, id, "Insert in notes", |i| i.notes = new.clone());
    set_selection(ctx, id, &new, at..at);
}

/// Copies (and optionally cuts) the currently selected text in the notes editor.
pub(super) fn notes_clipboard(app: &mut App, ctx: &egui::Context, id: SheetId, cut: bool) {
    let Some(text) =
        app.session.project.sheet(id).and_then(|s| s.as_info()).map(|i| i.notes.clone())
    else {
        return;
    };
    let sel = selection(ctx, id, &text);
    if sel.is_empty() {
        return;
    }
    ctx.copy_text(crate::app::clipboard_newlines(&text[sel.clone()]));
    if cut {
        let new = format!("{}{}", &text[..sel.start], &text[sel.end..]);
        edit(app, id, "Cut notes", |i| i.notes = new.clone());
        set_selection(ctx, id, &new, sel.start..sel.start);
    }
}

/// What the notes toolbar or context menu asked for.
enum NotesAction {
    /// Toggle or apply a rich-text markup tag around the selection.
    Mark(NotesMark),
    /// Queue an application command (e.g., font/format dialog or character map).
    Cmd(Cmd),
    /// Run a clipboard operation on the notes selection.
    Clipboard(RowOp),
}

/// Draws a single icon button on the notes formatting toolbar and records `a` when clicked.
fn tool(
    ui: &mut egui::Ui,
    icon: Icon,
    tip: &str,
    a: NotesAction,
    action: &mut Option<NotesAction>,
) {
    let idle = crate::theme::ui_palette(ui).surface;
    if crate::ribbon::tool_on(ui, icon, tip, crate::ribbon::ToolButton::on(idle)).clicked() {
        *action = Some(a);
    }
}

/// Draws the notes rich-text formatting toolbar (styles, size, color, symbols, font/format).
fn notes_toolbar(ui: &mut egui::Ui, f: &NotesFormat, action: &mut Option<NotesAction>) {
    let p = crate::theme::ui_palette(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.label(egui::RichText::new("Notes").font(crate::theme::semibold(13.5)).color(p.text));
        ui.add_space(10.0);
        let m = NotesAction::Mark;
        tool(ui, Icon::Bold, "Bold (Ctrl+B)", m(NotesMark::Bold), action);
        tool(ui, Icon::Italic, "Italic (Ctrl+I)", m(NotesMark::Italic), action);
        tool(ui, Icon::Underline, "Underline (Ctrl+U)", m(NotesMark::Underline), action);
        tool(
            ui,
            Icon::Superscript,
            "Superscript (Ctrl+Shift+=)",
            m(NotesMark::Superscript),
            action,
        );
        tool(ui, Icon::Subscript, "Subscript (Ctrl+=)", m(NotesMark::Subscript), action);
        tool(ui, Icon::Text, "Fixed-width font for the selection", m(NotesMark::Monospace), action);
        let menu_btn = crate::ribbon::ToolButton::on(p.surface).with_menu();
        let r = crate::ribbon::tool_on(ui, Icon::FontLarger, "Size of the selected text", menu_btn);
        egui::Popup::menu(&r).show(|ui| {
            for s in [8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0] {
                if crate::ribbon::item(ui, None, &format!("{s} pt"), "", true) {
                    *action = Some(NotesAction::Mark(NotesMark::Size(s)));
                }
            }
        });
        let r = crate::ribbon::tool_on(ui, Icon::TextColor, "Color of the selected text", menu_btn);
        egui::Popup::menu(&r).show(|ui| color_menu(ui, action));
        let r = crate::ribbon::tool_on(
            ui,
            Icon::Greek,
            "Insert a Greek letter, a math sign or a symbol",
            menu_btn,
        );
        egui::Popup::menu(&r).show(|ui| insert_menu(ui, action));
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.x = 6.0;
        if crate::icons::button(ui, Icon::Text, "Font…")
            .on_hover_text(tr("Typeface, size and color of all the notes"))
            .clicked()
        {
            *action = Some(NotesAction::Cmd(Cmd::NotesFontDialog));
        }
        if crate::icons::button(ui, Icon::AlignLeft, "Format…")
            .on_hover_text(tr("Indents, tab stops, line spacing and wrapping"))
            .clicked()
        {
            *action = Some(NotesAction::Cmd(Cmd::NotesFormatDialog));
        }
        ui.label(
            egui::RichText::new(crate::i18n::tr_args(
                "{} {} pt · line spacing {} · Ctrl+click opens a link",
                &[&f.font.family(), &f.size, &f.line_spacing],
            ))
            .size(11.0)
            .color(p.text_weak),
        );
    });
}

/// Preset text colors offered in the notes color submenu.
const PALETTE: [(&str, Color); 8] = [
    ("Black", Color::rgb(0, 0, 0)),
    ("Dark red", Color::rgb(0xC0, 0, 0)),
    ("Red", Color::rgb(0xFF, 0, 0)),
    ("Orange", Color::rgb(0xFF, 0x8C, 0)),
    ("Green", Color::rgb(0, 0x80, 0)),
    ("Blue", Color::rgb(0, 0x40, 0xC0)),
    ("Purple", Color::rgb(0x70, 0x30, 0xA0)),
    ("Gray", Color::rgb(0x80, 0x80, 0x80)),
];

/// Draws the text-color swatch menu for selected notes text.
fn color_menu(ui: &mut egui::Ui, action: &mut Option<NotesAction>) {
    for (name, c) in PALETTE {
        if crate::ribbon::swatch(ui, c, name) {
            *action = Some(NotesAction::Mark(NotesMark::Color(c)));
        }
    }
}

/// Draws the special-character insert submenu (Greek, math, European, pictograms).
fn insert_menu(ui: &mut egui::Ui, action: &mut Option<NotesAction>) {
    for (label, set) in [
        ("Greek Letters…", CharSet::Greek),
        ("Math Symbols…", CharSet::Math),
        ("Accented Letters…", CharSet::European),
        ("Pictograms…", CharSet::Symbols),
    ] {
        if ui.button(tr(label)).clicked() {
            *action = Some(NotesAction::Cmd(Cmd::CharMap(set)));
            ui.close();
        }
    }
}

/// Draws the right-click context menu for the notes text editor.
fn notes_menu(ui: &mut egui::Ui, action: &mut Option<NotesAction>) {
    for (label, op) in [("Cut", RowOp::Cut), ("Copy", RowOp::Copy), ("Paste", RowOp::Paste)] {
        if ui.button(tr(label)).clicked() {
            *action = Some(NotesAction::Clipboard(op));
            ui.close();
        }
    }
    ui.separator();
    if ui.button(tr("Font…")).clicked() {
        *action = Some(NotesAction::Cmd(Cmd::NotesFontDialog));
        ui.close();
    }
    ui.menu_button(tr("Size"), |ui| {
        for s in [8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0] {
            if ui.button(format!("{s} pt")).clicked() {
                *action = Some(NotesAction::Mark(NotesMark::Size(s)));
                ui.close();
            }
        }
    });
    ui.menu_button(tr("Color"), |ui| color_menu(ui, action));
    ui.separator();
    for (label, mark) in [
        ("Bold\tCtrl+B", NotesMark::Bold),
        ("Italic\tCtrl+I", NotesMark::Italic),
        ("Underline\tCtrl+U", NotesMark::Underline),
        ("Superscript\tCtrl+Shift+=", NotesMark::Superscript),
        ("Subscript\tCtrl+=", NotesMark::Subscript),
    ] {
        let (name, keys) = label.split_once('\t').unwrap_or((label, ""));
        if ui.add(egui::Button::new(tr(name)).shortcut_text(keys)).clicked() {
            *action = Some(NotesAction::Mark(mark));
            ui.close();
        }
    }
    ui.separator();
    insert_menu(ui, action);
    ui.separator();
    if ui.button(tr("Text Format…")).clicked() {
        *action = Some(NotesAction::Cmd(Cmd::NotesFormatDialog));
        ui.close();
    }
    if ui.button(tr("Import Text…")).clicked() {
        *action = Some(NotesAction::Cmd(Cmd::ImportNotes));
        ui.close();
    }
}

/// Renders the rich-text notes toolbar, editor, keyboard shortcuts, and link click handler.
pub(super) fn notes(ui: &mut egui::Ui, app: &mut App, id: SheetId, info: &InfoSheet) {
    let mut action: Option<NotesAction> = None;
    notes_toolbar(ui, &info.format, &mut action);
    let tid = notes_id(id);
    if ui.memory(|m| m.has_focus(tid)) {
        use egui::{Key, KeyboardShortcut as K, Modifiers as M};
        for (k, mark) in [
            (K::new(M::COMMAND, Key::B), NotesMark::Bold),
            (K::new(M::COMMAND, Key::I), NotesMark::Italic),
            (K::new(M::COMMAND, Key::U), NotesMark::Underline),
            (K::new(M::COMMAND | M::SHIFT, Key::Equals), NotesMark::Superscript),
            (K::new(M::COMMAND | M::SHIFT, Key::Plus), NotesMark::Superscript),
            (K::new(M::COMMAND, Key::Equals), NotesMark::Subscript),
        ] {
            if ui.input_mut(|i| i.consume_shortcut(&k)) {
                action = Some(NotesAction::Mark(mark));
            }
        }
    }
    let f = info.format.clone();
    let fam = Families::of(ui);
    let left = f.left_indent * PX_PER_IN;
    let right = f.right_indent * PX_PER_IN;
    let mut text = info.notes.clone();
    let page = egui::Frame::new()
        .fill(Color32::WHITE)
        .stroke(egui::Stroke::new(1.0, Color32::from_gray(190)))
        .inner_margin(14)
        .corner_radius(2);
    let output = page
        .show(ui, |ui| {
            let v = ui.visuals_mut();
            v.text_cursor.stroke = egui::Stroke::new(1.5, Color32::BLACK);
            v.selection.bg_fill = Color32::from_rgb(180, 210, 255);
            v.selection.stroke = egui::Stroke::new(1.0, Color32::BLACK);
            let mut draw = |ui: &mut egui::Ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(left);
                    let width = (ui.available_width() - right).max(120.0);
                    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                        notes_galley(ui, buf.as_str(), &f, &fam, wrap, left)
                    };
                    egui::TextEdit::multiline(&mut text)
                        .id(tid)
                        .frame(false)
                        .desired_width(width)
                        .desired_rows(16)
                        .hint_text(tr("Notes about the experiment. <b>bold</b>, <i>italic</i>, CO<sub>2</sub>, x<sup>2</sup>; links such as https://… open with Ctrl+click."))
                        .layouter(&mut layouter)
                        .show(ui)
                })
                .inner
            };
            if f.wrap {
                draw(ui)
            } else {
                egui::ScrollArea::horizontal().id_salt(("notes_h", id)).show(ui, draw).inner
            }
        })
        .inner;
    if text != info.notes {
        let _ = app.session.edit_info(id, "Edit notes", |i| i.notes = text.clone());
    }
    let resp = &output.response;
    if resp.has_focus() || resp.clicked() || resp.secondary_clicked() {
        app.ui.info.notes_active = true;
    }
    // Web links: hover shows the address, Ctrl+click opens it.
    let link_under = |pos: egui::Pos2| {
        let c = output.galley.cursor_from_pos(pos - output.galley_pos);
        markup::link_at(&text, byte_index(&text, c.index)).map(str::to_string)
    };
    if let Some(link) = resp.hover_pos().and_then(link_under) {
        if ui.input(|i| i.modifiers.command) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.clone().on_hover_text(crate::i18n::tr_args("Ctrl+click to open {}", &[&link]));
        if resp.clicked() && ui.input(|i| i.modifiers.command) {
            open_url(app, &link);
        }
    }
    resp.context_menu(|ui| notes_menu(ui, &mut action));
    let ctx = ui.ctx().clone();
    match action {
        Some(NotesAction::Mark(m)) => apply_mark(app, &ctx, id, &m),
        Some(NotesAction::Cmd(c)) => app.cmd(c),
        Some(NotesAction::Clipboard(op)) => match op {
            RowOp::Paste => {
                if let Some(t) = clipboard_text(app) {
                    insert_text(app, &ctx, id, &t);
                }
            }
            _ => notes_clipboard(app, &ctx, id, op == RowOp::Cut),
        },
        None => {}
    }
}
