//! Floating (sticky) notes attached to sheets: shown over the sheet, movable, editable,
//! minimizable, in six colors.

use crate::app::App;
use crate::i18n::tr;
use crate::paint::c32;
use eframe::egui;
use variance_engine::core::SheetId;
use variance_engine::core::sheet::FloatingNote;
use variance_engine::core::style::{Color, Highlight};

/// Light background of a note color.
fn note_fill(h: Highlight) -> egui::Color32 {
    let c = h.color().unwrap_or(Color::rgb(255, 235, 120));
    let mix = |v: u8| ((u16::from(v) + 2 * 255) / 3) as u8;
    c32(Color::rgb(mix(c.r), mix(c.g), mix(c.b)))
}

/// Adds a note of the given color to a sheet.
pub fn add(app: &mut App, sheet: SheetId, color: Highlight) {
    let n = app.session.project.sheet(sheet).map_or(0, |s| s.notes.len()) as f32;
    let note = FloatingNote {
        text: String::new(),
        color,
        x: 40.0 + 16.0 * n,
        y: 40.0 + 16.0 * n,
        minimized: false,
    };
    let r = app.session.modify("New sticky note", &[sheet], |p| {
        if let Some(s) = p.sheet_mut(sheet) {
            s.notes.push(note);
        }
        Ok(())
    });
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Renders one floating sticky note and returns `(edited_note, delete_requested)`.
fn render_note(
    ctx: &egui::Context,
    sheet: SheetId,
    index: usize,
    note: &FloatingNote,
    area: egui::Rect,
) -> (FloatingNote, bool) {
    let mut n = note.clone();
    let mut delete = false;
    let resp = egui::Area::new(egui::Id::new(("floating-note", sheet, index)))
        .order(egui::Order::Foreground)
        .current_pos(area.min + egui::vec2(note.x, note.y))
        .movable(true)
        .constrain_to(area)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(note_fill(note.color))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_gray(150)))
                .inner_margin(6.0)
                .corner_radius(3.0)
                .shadow(egui::epaint::Shadow {
                    offset: [2, 3],
                    blur: 6,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(50),
                })
                .show(ui, |ui| {
                    ui.set_max_width(220.0);
                    note_header(ui, &mut n, &mut delete);
                    if n.minimized {
                        let first = n.text.lines().next().map_or_else(|| tr("(empty)"), Into::into);
                        ui.label(
                            egui::RichText::new(first)
                                .italics()
                                .color(egui::Color32::from_gray(40)),
                        );
                    } else {
                        ui.add(
                            egui::TextEdit::multiline(&mut n.text)
                                .desired_rows(4)
                                .desired_width(208.0)
                                .frame(false)
                                .text_color(egui::Color32::from_gray(20))
                                .hint_text(tr("Type a note…")),
                        );
                    }
                });
        })
        .response;
    let pos = resp.rect.min - area.min;
    if resp.dragged() || resp.drag_stopped() {
        n.x = pos.x.max(0.0);
        n.y = pos.y.max(0.0);
    }
    (n, delete)
}

/// Title bar of a sticky note with color picker, minimize toggle, and delete button.
fn note_header(ui: &mut egui::Ui, n: &mut FloatingNote, delete: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Note").small().strong().color(egui::Color32::from_gray(60)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("✖").on_hover_text(tr("Delete the note")).clicked() {
                *delete = true;
            }
            let label = if n.minimized { "▢" } else { "–" };
            if ui.small_button(label).on_hover_text(tr("Minimize / restore")).clicked() {
                n.minimized = !n.minimized;
            }
            ui.menu_button("●", |ui| {
                for h in Highlight::SHEET.iter().copied().filter(|h| *h != Highlight::None) {
                    if ui.button(tr(h.label())).clicked() {
                        n.color = h;
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text(tr("Color"));
        });
    });
}

/// Shows the notes of the current sheet over `area` (the central panel).
pub fn show(ctx: &egui::Context, app: &mut App, area: egui::Rect) {
    let Some(id) = app.session.current else { return };
    let Some(notes) = app.session.project.sheet(id).map(|s| s.notes.clone()) else { return };
    let mut changed: Option<(usize, FloatingNote)> = None;
    let mut deleted: Option<usize> = None;
    for (i, note) in notes.iter().enumerate() {
        let (edited, delete) = render_note(ctx, id, i, note, area);
        if delete {
            deleted = Some(i);
        }
        if edited != *note {
            changed = Some((i, edited));
        }
    }
    if let Some(i) = deleted {
        let r = app.session.modify("Delete sticky note", &[id], |p| {
            if let Some(s) = p.sheet_mut(id)
                && i < s.notes.len()
            {
                s.notes.remove(i);
            }
            Ok(())
        });
        if let Err(e) = r {
            app.status(e.to_string());
        }
    } else if let Some((i, n)) = changed {
        let r = app.session.modify_coalesced("Edit sticky note", &[id], |p| {
            if let Some(note) = p.sheet_mut(id).and_then(|s| s.notes.get_mut(i)) {
                *note = n;
            }
            Ok(())
        });
        if let Err(e) = r {
            app.status(e.to_string());
        }
    }
}
