//! Tile of a choice, as in the Start window and in "Which Test?": a title, what it covers in a
//! few words, and a drawing when it has one.

use crate::i18n::tr;
use crate::theme::Palette;
use eframe::egui;

/// Height of every tile.
const HEIGHT: f32 = 56.0;
/// Side of the drawing.
const PICTURE: f32 = 34.0;
/// Space between the left border and the drawing, or the text.
const MARGIN: f32 = 11.0;

/// Space between two tiles.
pub(super) const GAP: f32 = 8.0;

/// What a tile shows.
pub(super) struct Tile<'a> {
    /// The choice (translated here).
    pub title: &'a str,
    /// What it covers (translated here).
    pub detail: &'a str,
    /// Whether it is the current choice.
    pub selected: bool,
}

/// Draws a picture in a square; the last argument tells whether the tile is selected.
pub(super) type Draw<'a> = &'a dyn Fn(&egui::Painter, egui::Rect, &'static Palette, bool);

impl Tile<'_> {
    /// Shows the tile, `width` points wide.
    pub(super) fn show(
        &self,
        ui: &mut egui::Ui,
        width: f32,
        picture: Option<Draw<'_>>,
    ) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, HEIGHT), egui::Sense::click());
        resp.widget_info(|| {
            let title = tr(self.title).into_owned();
            let kind = egui::WidgetType::SelectableLabel;
            egui::WidgetInfo::selected(kind, ui.is_enabled(), self.selected, title)
        });
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, resp.hovered() || resp.has_focus(), picture);
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Paints the frame, the drawing, and the two lines of text.
    fn paint(&self, ui: &egui::Ui, rect: egui::Rect, pointed: bool, picture: Option<Draw<'_>>) {
        let p = crate::theme::ui_palette(ui);
        let (fill, stroke) = if self.selected {
            (p.selection, egui::Stroke::new(1.2, p.accent))
        } else if pointed {
            (p.hover, egui::Stroke::new(1.0, p.border_strong))
        } else {
            (if p.dark { p.panel } else { p.surface }, egui::Stroke::new(1.0, p.border))
        };
        let painter = ui.painter();
        painter.rect(rect, 3.0, fill, stroke, egui::StrokeKind::Inside);
        if self.selected {
            let rail = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 4.0),
                egui::pos2(rect.left() + 3.0, rect.bottom() - 4.0),
            );
            painter.rect_filled(rail, 0.5, p.accent);
        }
        if let Some(draw) = picture {
            let square = egui::Rect::from_center_size(
                egui::pos2(rect.left() + MARGIN + PICTURE / 2.0, rect.center().y),
                egui::vec2(PICTURE, PICTURE),
            );
            draw(painter, square, p, self.selected);
        }

        let text_x = rect.left() + text_start(picture.is_some());
        let text_w = text_width(rect.width(), picture.is_some()).max(40.0);
        let title = painter.layout(tr(self.title).into_owned(), title_font(), p.text, text_w);
        let detail =
            painter.layout(tr(self.detail).into_owned(), detail_font(), p.text_weak, text_w);
        let total_h = title.size().y + 1.5 + detail.size().y;
        let y0 = rect.center().y - total_h / 2.0;
        painter.galley(egui::pos2(text_x, y0), title, p.text);
        painter.galley(egui::pos2(text_x, y0 + total_h - detail.size().y), detail, p.text_weak);
    }
}

/// Distance from the left border to the text.
fn text_start(with_picture: bool) -> f32 {
    if with_picture { MARGIN + PICTURE + 10.0 } else { MARGIN + 2.0 }
}

/// Width left to the text in a tile `width` points wide.
pub(super) fn text_width(width: f32, with_picture: bool) -> f32 {
    width - text_start(with_picture) - 8.0
}

/// Font of the titles.
pub(super) fn title_font() -> egui::FontId {
    crate::theme::semibold(13.0)
}

/// Font of the line below the title.
pub(super) fn detail_font() -> egui::FontId {
    egui::FontId::proportional(11.0)
}
