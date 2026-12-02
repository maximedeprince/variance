//! Typography, inline Markdown spans, small vector glyphs, and block renderers for the guide.

use super::Lang;
use super::markdown::{Block, Callout, callout_parts, plain};
use crate::theme::{Palette, semibold};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Galley, Margin, Pos2, Rect, RichText,
    Sense, Stroke, StrokeKind, pos2, text::LayoutJob, vec2,
};
use std::sync::Arc;

/// Returns high-contrast ink color for headings and strong emphasis.
pub(super) fn strong(p: &Palette) -> Color32 {
    if p.dark { Color32::WHITE } else { Color32::from_rgb(0x10, 0x14, 0x1A) }
}

/// A color darker (`k` < 1) or lighter (`k` > 1), opaque.
pub(super) fn shade(c: Color32, k: f32) -> Color32 {
    let f = |v: u8| (f32::from(v) * k).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Typographic style for rendering guide paragraphs, lists, tables, and callouts.
#[derive(Clone)]
pub(super) struct Style {
    /// Font size in logical points.
    size: f32,
    /// Line height.
    line: f32,
    /// Default body text color.
    color: Color32,
    /// Bold text.
    strong: Color32,
    /// Inline code text color.
    code: Color32,
    /// Inline code pill background fill.
    code_bg: Color32,
}

impl Style {
    /// Returns the default body text style derived from the active [`Palette`].
    pub(super) fn body(p: &Palette) -> Self {
        Self {
            size: 14.5,
            line: 22.0,
            color: p.text,
            strong: strong(p),
            code: strong(p),
            code_bg: p.hover,
        }
    }

    /// Returns a copy of this style with overridden font `size` and `line` height.
    fn sized(&self, size: f32, line: f32) -> Self {
        Self { size, line, ..self.clone() }
    }
}

/// Builds an `egui::TextFormat` for an inline run with optional bold and italic flags.
fn text_format(st: &Style, normal: &FontId, bold: bool, italic: bool) -> egui::TextFormat {
    egui::TextFormat {
        font_id: if bold { semibold(normal.size) } else { normal.clone() },
        color: if bold { st.strong } else { st.color },
        italics: italic,
        line_height: Some(st.line),
        ..Default::default()
    }
}

/// Bold, italics and code of a line of text.
pub(super) fn inline_job(text: &str, st: &Style, wrap: f32, base: Option<FontId>) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    let normal = base.unwrap_or_else(|| FontId::proportional(st.size));
    let (mut bold, mut italic) = (false, false);
    let mut buf = String::new();
    let push = |job: &mut LayoutJob, buf: &mut String, bold: bool, italic: bool| {
        if !buf.is_empty() {
            job.append(buf, 0.0, text_format(st, &normal, bold, italic));
            buf.clear();
        }
    };
    let chars: Vec<char> = text.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if c == '`'
            && let Some(end) = chars[k + 1..].iter().position(|x| *x == '`')
        {
            push(&mut job, &mut buf, bold, italic);
            let code: String = chars[k + 1..k + 1 + end].iter().collect();
            job.append(
                &code,
                0.0,
                egui::TextFormat {
                    font_id: FontId::monospace(normal.size * 0.9),
                    color: st.code,
                    background: st.code_bg,
                    line_height: Some(st.line),
                    ..Default::default()
                },
            );
            k += end + 2;
            continue;
        }
        // A mark opens before a word and closes after one: "a * b", "(*)", "** if" and
        // "****" are stars.
        if c == '*' {
            let run = chars[k..].iter().take_while(|x| **x == '*').count();
            let before = k.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(k + run).copied();
            let opens = after.is_some_and(|a| !a.is_whitespace() && a != ')')
                && before.is_none_or(|b| !b.is_alphanumeric());
            let closes = before.is_some_and(|b| !b.is_whitespace() && b != '(');
            let toggle = match run {
                2 => (bold && closes) || (!bold && opens),
                1 => (italic && closes) || (!italic && opens),
                _ => false,
            };
            if toggle {
                push(&mut job, &mut buf, bold, italic);
                if run == 2 {
                    bold = !bold;
                } else {
                    italic = !italic;
                }
            } else {
                buf.extend(std::iter::repeat_n('*', run));
            }
            k += run;
            continue;
        }
        buf.push(c);
        k += 1;
    }
    push(&mut job, &mut buf, bold, italic);
    job
}

/// Capitals with some letter spacing (part names, labels).
pub(super) fn kicker(text: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: semibold(size),
            color,
            extra_letter_spacing: 0.8,
            ..Default::default()
        },
    );
    job
}

/// A text extract with the words found highlighted.
pub(super) fn highlight_job(
    text: &str,
    at: &std::ops::Range<usize>,
    p: &Palette,
    wrap: f32,
) -> LayoutJob {
    let chars: Vec<char> = text.chars().collect();
    let (a, b) = (at.start.min(chars.len()), at.end.min(chars.len()));
    let normal = egui::TextFormat {
        font_id: FontId::proportional(13.0),
        color: p.text,
        line_height: Some(19.0),
        ..Default::default()
    };
    let found = egui::TextFormat {
        font_id: semibold(13.0),
        color: strong(p),
        background: p.yellow.gamma_multiply(if p.dark { 0.45 } else { 0.38 }),
        ..normal.clone()
    };
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap;
    job.append(&chars[..a].iter().collect::<String>(), 0.0, normal.clone());
    job.append(&chars[a..b].iter().collect::<String>(), 0.0, found);
    job.append(&chars[b..].iter().collect::<String>(), 0.0, normal);
    job
}

// ================================================================ small drawings
/// Small vector icon painted in the guide toolbar and navigation sidebar.
#[derive(Clone, Copy)]
pub(super) enum Glyph {
    /// House icon representing the guide home page.
    Home,
    /// Left arrow for navigating to the previous chapter in history.
    Back,
    /// Right arrow for navigating forward in history.
    Forward,
    /// Magnifying glass for the guide search field.
    Search,
}

/// Paints a single small vector [`Glyph`] centered at `c`.
pub(super) fn glyph(painter: &egui::Painter, g: Glyph, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    match g {
        Glyph::Home => {
            painter.add(egui::Shape::line(
                vec![c + vec2(-6.5, -0.5), c + vec2(0.0, -6.5), c + vec2(6.5, -0.5)],
                s,
            ));
            painter.add(egui::Shape::line(
                vec![
                    c + vec2(-4.5, -2.0),
                    c + vec2(-4.5, 5.5),
                    c + vec2(4.5, 5.5),
                    c + vec2(4.5, -2.0),
                ],
                s,
            ));
        }
        Glyph::Back | Glyph::Forward => {
            let d = if matches!(g, Glyph::Back) { -1.0 } else { 1.0 };
            painter.line_segment([c + vec2(-6.0 * d, 0.0), c + vec2(6.0 * d, 0.0)], s);
            painter.add(egui::Shape::line(
                vec![c + vec2(0.5 * d, -5.5), c + vec2(6.0 * d, 0.0), c + vec2(0.5 * d, 5.5)],
                s,
            ));
        }
        Glyph::Search => {
            painter.circle_stroke(c + vec2(-1.5, -1.5), 4.8, s);
            painter.line_segment([c + vec2(2.0, 2.0), c + vec2(6.0, 6.0)], Stroke::new(1.8, color));
        }
    }
}

/// Draws a flat toolbar button containing a vector [`Glyph`].
pub(super) fn icon_button(
    ui: &mut egui::Ui,
    p: &Palette,
    g: Glyph,
    enabled: bool,
) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 26.0), sense);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, p.hover);
    }
    let color = if enabled { p.text } else { p.text_weak.gamma_multiply(0.4) };
    glyph(ui.painter(), g, rect.center(), color);
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// "25 min read · 14 sections": quiet metadata items separated by middots.
pub(super) fn meta_line(ui: &mut egui::Ui, p: &Palette, items: &[String]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (k, text) in items.iter().enumerate() {
            if k > 0 {
                ui.label(RichText::new("·").size(12.5).color(p.text_weak));
            }
            ui.label(RichText::new(text).size(12.0).color(p.text_weak));
        }
    });
}

/// Formats an estimated reading duration in French or English.
pub(super) fn reading_time(lang: Lang, minutes: usize) -> String {
    match lang {
        Lang::Fr => format!("≈ {minutes} min de lecture"),
        Lang::En => format!("≈ {minutes} min read"),
    }
}

// ================================================================ blocks
/// Where the page is read: the section to bring into view and where its heading is, and
/// the section at the top.
pub(super) struct Reading {
    /// Section heading requested to scroll into view, if any.
    pub(super) target: Option<String>,
    /// Measured screen Y coordinate of `target` once laid out.
    pub(super) found: Option<f32>,
    /// Last `##` heading visible near or above the top of the viewport.
    pub(super) top: Option<String>,
    /// Chapter selected by a link in the page.
    pub(super) open_chapter: Option<usize>,
}

/// Draws the blocks of a chapter (its title is in the header of the page).
pub(super) fn show_blocks(ui: &mut egui::Ui, blocks: &[Block], reading: &mut Reading) {
    let p = crate::theme::ui_palette(ui);
    let st = Style::body(p);
    let view_top = ui.clip_rect().top();
    for b in blocks {
        match b {
            Block::Heading(1, _) => {}
            Block::Heading(level, text) => {
                let r = heading(ui, p, *level, text);
                if reading.found.is_none() && reading.target.as_deref() == Some(text.as_str()) {
                    reading.found = Some(r.rect.top());
                }
                if *level == 2 && r.rect.top() <= view_top + 90.0 {
                    reading.top = Some(text.clone());
                }
            }
            Block::Paragraph(text) => {
                ui.label(inline_job(text, &st, ui.available_width(), None));
                ui.add_space(10.0);
            }
            Block::ChapterLink { label, file } => {
                if let Some(index) =
                    super::chapters().iter().position(|chapter| chapter.file == file)
                {
                    if ui.link(label).clicked() {
                        reading.open_chapter = Some(index);
                    }
                } else {
                    ui.label(label);
                }
                ui.add_space(10.0);
            }
            Block::List(items) => list(ui, p, items, &st),
            Block::Code(code) => code_block(ui, p, code),
            Block::Table(header, rows) => table(ui, p, header, rows, &st),
            Block::Quote(text) => callout(ui, p, text, &st),
            Block::Rule => {
                ui.add_space(10.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, p.border));
                ui.add_space(14.0);
            }
        }
    }
}

/// Renders a level-2 or level-3 section heading and returns its layout response.
fn heading(ui: &mut egui::Ui, p: &Palette, level: u8, text: &str) -> egui::Response {
    let width = ui.available_width();
    let (size, color, before, after) =
        if level == 2 { (20.0, strong(p), 28.0, 12.0) } else { (15.5, strong(p), 18.0, 6.0) };
    ui.add_space(before);
    let st = Style { size, line: size * 1.3, color, strong: color, code: color, code_bg: p.hover };
    let galley = ui.painter().layout_job(inline_job(text, &st, width, Some(semibold(size))));
    let rule = if level == 2 { 8.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, galley.size().y + rule), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if level == 2 {
            painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.border));
        }
        painter.galley(rect.min, galley, color);
    }
    ui.add_space(after);
    resp
}

/// Renders a nested bulleted or numbered Markdown list.
fn list(ui: &mut egui::Ui, p: &Palette, items: &[(usize, Option<String>, String)], st: &Style) {
    for (depth, number, text) in items {
        ui.horizontal_top(|ui| {
            ui.add_space(2.0 + *depth as f32 * 22.0);
            let w = if number.is_some() { 24.0 } else { 14.0 };
            let (r, _) = ui.allocate_exact_size(vec2(w, st.line), Sense::hover());
            let c = pos2(r.center().x, r.center().y + 1.0);
            match number {
                Some(n) => {
                    ui.painter().text(
                        pos2(r.right(), r.center().y),
                        Align2::RIGHT_CENTER,
                        format!("{n}."),
                        semibold(st.size - 0.5),
                        p.accent,
                    );
                }
                None if *depth == 0 => {
                    ui.painter().circle_filled(c, 2.8, p.accent);
                }
                None => {
                    ui.painter().circle_stroke(c, 2.6, Stroke::new(1.2, p.accent));
                }
            }
            ui.vertical(|ui| {
                ui.label(inline_job(text, st, ui.available_width(), None));
            });
        });
        ui.add_space(2.0);
    }
    ui.add_space(8.0);
}

/// Renders a clean framed monospace formula or code block.
fn code_block(ui: &mut egui::Ui, p: &Palette, code: &str) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(p.faint)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(4)
        .inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 10 })
        .show(ui, |ui| {
            ui.set_width((width - 32.0).max(100.0));
            // A formula wider than the page scrolls in its block: the page keeps its width
            // (otherwise the following paragraphs would be laid out wider than the window).
            egui::ScrollArea::horizontal()
                .id_salt(ui.next_auto_id())
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(code).font(FontId::monospace(13.0)).color(strong(p)),
                        )
                        .extend(),
                    );
                });
        });
    ui.add_space(12.0);
}

/// A table drawn by hand: header on a tinted background, alternate rows, columns as wide
/// as their texts and the table as wide as the page (long texts wrap in their cell).
fn table(ui: &mut egui::Ui, p: &Palette, header: &[String], rows: &[Vec<String>], body: &Style) {
    let n = header.len().max(1);
    let avail = ui.available_width();
    let pad = vec2(12.0, 7.0);
    let cell = body.sized(13.0, 19.0);
    let head = Style { color: strong(p), ..cell.clone() };
    let nrows = rows.len() + 1;
    let lines: Vec<&[String]> =
        std::iter::once(header).chain(rows.iter().map(Vec::as_slice)).collect();
    let text = |r: usize, c: usize| lines[r].get(c).map_or("", String::as_str);
    let style = |r: usize| if r == 0 { (&head, Some(semibold(13.0))) } else { (&cell, None) };
    // Widths: at least the longest word, at most the whole text, filling the page.
    let mut most = vec![0.0_f32; n];
    let mut least = vec![0.0_f32; n];
    for r in 0..nrows {
        let (st, base) = style(r);
        for c in 0..n {
            let t = text(r, c);
            let g = ui.painter().layout_job(inline_job(t, st, f32::INFINITY, base.clone()));
            most[c] = most[c].max(g.size().x);
            let word = plain(t)
                .split_whitespace()
                .max_by_key(|w| w.chars().count())
                .unwrap_or_default()
                .to_string();
            let font = base.clone().unwrap_or_else(|| FontId::proportional(13.0));
            let w = ui.painter().layout_no_wrap(word, font, Color32::PLACEHOLDER).size().x;
            least[c] = least[c].max(w.min(240.0));
        }
    }
    let extra = 2.0 * pad.x;
    let least: Vec<f32> = least.iter().map(|w| w + extra).collect();
    let most: Vec<f32> = most.iter().zip(&least).map(|(m, l)| (m + extra).max(*l)).collect();
    let (sum_least, sum_most): (f32, f32) = (least.iter().sum(), most.iter().sum());
    let widths: Vec<f32> = if sum_most <= avail {
        most.iter().map(|m| m * avail / sum_most).collect()
    } else if sum_least >= avail {
        least
    } else {
        let k = (avail - sum_least) / (sum_most - sum_least);
        least.iter().zip(&most).map(|(l, m)| l + k * (m - l)).collect()
    };
    let galleys: Vec<Vec<Arc<Galley>>> = (0..nrows)
        .map(|r| {
            let (st, base) = style(r);
            (0..n)
                .map(|c| {
                    ui.painter().layout_job(inline_job(
                        text(r, c),
                        st,
                        widths[c] - extra,
                        base.clone(),
                    ))
                })
                .collect()
        })
        .collect();
    let heights: Vec<f32> = galleys
        .iter()
        .map(|row| row.iter().map(|g| g.size().y).fold(0.0, f32::max) + 2.0 * pad.y)
        .collect();
    let size = vec2(widths.iter().sum(), heights.iter().sum());
    // A table wider than the page (many columns of long words) scrolls on its own.
    if size.x > avail + 0.5 {
        egui::ScrollArea::horizontal()
            .id_salt(ui.next_auto_id())
            .auto_shrink([false, true])
            .show(ui, |ui| paint_table(ui, p, size, &widths, &heights, galleys, pad));
    } else {
        paint_table(ui, p, size, &widths, &heights, galleys, pad);
    }
    ui.add_space(16.0);
}

/// Paints a measured Markdown table (crisp frame, neutral header band, alternating rows).
fn paint_table(
    ui: &mut egui::Ui,
    p: &Palette,
    size: egui::Vec2,
    widths: &[f32],
    heights: &[f32],
    galleys: Vec<Vec<Arc<Galley>>>,
    pad: egui::Vec2,
) {
    let nrows = heights.len();
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 4.0, p.surface);
        let mut y = rect.top();
        for (r, row) in galleys.into_iter().enumerate() {
            let h = heights[r];
            let band = Rect::from_min_size(pos2(rect.left(), y), vec2(size.x, h));
            let last = r + 1 == nrows;
            let corners = CornerRadius {
                nw: if r == 0 { 4 } else { 0 },
                ne: if r == 0 { 4 } else { 0 },
                sw: if last { 4 } else { 0 },
                se: if last { 4 } else { 0 },
            };
            if r == 0 {
                painter.rect_filled(band, corners, p.panel);
            } else if r % 2 == 0 {
                painter.rect_filled(band, corners, p.faint);
            }
            if r > 0 {
                let stroke_col = if r == 1 { p.border_strong } else { p.border };
                painter.hline(rect.x_range(), y, Stroke::new(1.0, stroke_col));
            }
            let mut x = rect.left();
            for (c, g) in row.into_iter().enumerate() {
                painter.galley(pos2(x + pad.x, y + pad.y), g, p.text);
                x += widths[c];
            }
            y += h;
        }
        painter.rect_stroke(rect, 4.0, Stroke::new(1.0, p.border), StrokeKind::Inside);
    }
}

/// A tip ("Conseil", "Tip"), a caution ("Attention", "Caution") or another editorial note.
fn callout(ui: &mut egui::Ui, p: &Palette, text: &str, st: &Style) {
    let (kind, label, body) = callout_parts(text);
    let color = match kind {
        Callout::Tip => p.green,
        Callout::Caution => p.warning,
        Callout::Note => p.accent,
    };
    let width = ui.available_width();
    let r = egui::Frame::new()
        .fill(p.faint)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(3)
        .inner_margin(Margin { left: 16, right: 14, top: 10, bottom: 10 })
        .show(ui, |ui| {
            ui.set_width((width - 30.0).max(100.0));
            if let Some(label) = &label {
                ui.label(kicker(label, 10.5, if p.dark { color } else { shade(color, 0.9) }));
                ui.add_space(3.0);
            }
            ui.label(inline_job(&body, st, ui.available_width(), None));
        })
        .response
        .rect;
    ui.painter().rect_filled(
        Rect::from_min_max(r.min, pos2(r.left() + 2.5, r.bottom())),
        CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 },
        color,
    );
    ui.add_space(12.0);
}
