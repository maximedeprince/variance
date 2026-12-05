//! Gallery view: thumbnails of the sheets of a section or of a family; a click opens the
//! sheet.

use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::{SheetContent, SheetId, SheetKind};
use variance_engine::render::Tag;

/// What the gallery shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalleryScope {
    /// Every sheet of a section.
    Section(SheetKind),
    /// A sheet and its linked sheets.
    LinkedSheets(SheetId),
}

const THUMB: egui::Vec2 = egui::vec2(170.0, 120.0);

/// Returns the representative icon and short status caption for a non-graphical sheet card.
fn icon(content: &SheetContent) -> (crate::icons::Icon, String) {
    use crate::icons::Icon;
    match content {
        SheetContent::Data(t) => (
            Icon::DataSheet,
            crate::i18n::tr_args("{} table, {} rows", &[&tr(t.kind.label()), &t.used_rows()]),
        ),
        SheetContent::Info(i) => {
            (Icon::InfoSheet, crate::i18n::tr_args("{} constant(s)", &[&i.constants.len()]))
        }
        SheetContent::Results(r) => (
            Icon::ResultsSheet,
            match (&r.book, &r.error) {
                (_, Some(e)) => crate::i18n::tr_args("Error: {}", &[e]),
                (Some(b), _) => crate::i18n::tr_args("{} tab(s)", &[&b.tabs.len()]),
                _ => tr("Not computed").into_owned(),
            },
        ),
        SheetContent::Graph(g) => (Icon::GraphSheet, tr(g.kind.label()).into_owned()),
        SheetContent::Layout(l) => {
            (Icon::LayoutSheet, crate::i18n::tr_args("{} graph(s)", &[&l.items.len()]))
        }
    }
}

/// Draws the gallery.
pub fn show(ui: &mut egui::Ui, app: &mut App, scope: GalleryScope) {
    let ids: Vec<SheetId> = match scope {
        GalleryScope::Section(k) => app.session.sheets(k),
        GalleryScope::LinkedSheets(id) => {
            let fam = app.session.project.family(id);
            app.session
                .project
                .sheets
                .iter()
                .filter(|s| fam.contains(&s.id))
                .map(|s| s.id)
                .collect()
        }
    };
    ui.horizontal(|ui| {
        ui.heading(match scope {
            GalleryScope::Section(k) => {
                crate::i18n::tr_args("Gallery - {}", &[&crate::i18n::section_name(k)])
            }
            GalleryScope::LinkedSheets(_) => tr("Linked sheets gallery").into_owned(),
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(tr("Back to sheet view")).clicked() {
                app.ui.gallery = None;
            }
        });
    });
    ui.separator();
    if ids.is_empty() {
        ui.label(tr("No sheet."));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
            for id in ids {
                let Some(sheet) = app.session.project.sheet(id).cloned() else { continue };
                gallery_card(ui, app, id, &sheet);
            }
        });
    });
}

/// Paints a single sheet thumbnail card and opens the sheet on click.
fn gallery_card(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    sheet: &variance_engine::core::Sheet,
) {
    let (resp, painter) = ui.allocate_painter(THUMB + egui::vec2(0.0, 22.0), egui::Sense::click());
    let frame = egui::Rect::from_min_size(resp.rect.min, THUMB);
    let current = app.session.current == Some(id);
    let p = crate::theme::ui_palette(ui);
    painter.rect_filled(frame, 6.0, p.surface);
    let edge = if current {
        p.accent
    } else if resp.hovered() {
        p.border_strong
    } else {
        p.border
    };
    painter.rect_stroke(
        frame,
        6.0,
        egui::Stroke::new(if current { 2.0 } else { 1.0 }, edge),
        egui::StrokeKind::Inside,
    );
    match sheet.kind() {
        SheetKind::Graph | SheetKind::Layout => {
            if let Some(dl) = app.session.render(id) {
                let inner = frame.shrink(6.0);
                let zoom = (inner.width() / dl.width).min(inner.height() / dl.height);
                let origin = inner.center() - egui::vec2(dl.width * zoom, dl.height * zoom) / 2.0;
                crate::paint::paint(
                    &painter.with_clip_rect(inner),
                    &dl,
                    origin,
                    zoom,
                    &[] as &[Tag],
                );
            }
        }
        _ => {
            let (glyph, detail) = icon(&sheet.content);
            let p = crate::theme::ui_palette(ui);
            let r = egui::Rect::from_center_size(
                frame.center() - egui::vec2(0.0, 12.0),
                egui::vec2(40.0, 40.0),
            );
            glyph.paint(&painter, r, p, p.surface, true);
            painter.text(
                frame.center() + egui::vec2(0.0, 26.0),
                egui::Align2::CENTER_CENTER,
                detail,
                egui::FontId::proportional(10.0),
                ui.visuals().weak_text_color(),
            );
        }
    }
    painter.text(
        egui::pos2(frame.center().x, frame.bottom() + 11.0),
        egui::Align2::CENTER_CENTER,
        &sheet.name,
        egui::FontId::proportional(12.0),
        ui.visuals().text_color(),
    );
    if resp.clicked() {
        app.cmd(Cmd::Goto(id));
        app.ui.gallery = None;
    }
    resp.on_hover_text(format!("{} - {}", crate::i18n::section_name(sheet.kind()), sheet.name));
}
