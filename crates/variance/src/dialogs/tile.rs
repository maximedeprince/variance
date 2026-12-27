//! Tile of a choice, as in the Start window and in "Which Test?": a title, what it covers in a
//! few words, and a drawing when it has one.

use crate::i18n::tr;
use crate::theme::Palette;
use eframe::egui;
use std::sync::Arc;

/// Height of a tile whose texts take one line each.
const HEIGHT: f32 = 56.0;
/// Least space above and below the texts.
const PADDING: f32 = 4.0;
/// Space between the title and the text below it.
const LINE_GAP: f32 = 1.5;
/// Side of the drawing.
const PICTURE: f32 = 34.0;
/// Space between the left border and the drawing, or the text.
const MARGIN: f32 = 11.0;

/// Space between two tiles.
pub(super) const GAP: f32 = 8.0;

/// What a tile shows.
#[derive(Clone, Copy)]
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
    /// Shows the tile; [`common_height`] gives the height of the tiles of a page.
    pub(super) fn show(
        &self,
        ui: &mut egui::Ui,
        size: egui::Vec2,
        picture: Option<Draw<'_>>,
    ) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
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

    /// The title and the text below it, on as many lines as a tile `width` points wide needs.
    fn texts(&self, ui: &egui::Ui, width: f32, with_picture: bool) -> [Arc<egui::Galley>; 2] {
        let p = crate::theme::ui_palette(ui);
        let text_w = text_width(width, with_picture).max(40.0);
        let lay_out =
            |text, font, color| ui.painter().layout(tr(text).into_owned(), font, color, text_w);
        [
            lay_out(self.title, title_font(), p.text),
            lay_out(self.detail, detail_font(), p.text_weak),
        ]
    }

    /// Paints the frame, the drawing, the title, and the text below it.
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
        let [title, detail] = self.texts(ui, rect.width(), picture.is_some());
        let total_h = title.size().y + LINE_GAP + detail.size().y;
        let y0 = rect.center().y - total_h / 2.0;
        painter.galley(egui::pos2(text_x, y0), title, p.text);
        painter.galley(egui::pos2(text_x, y0 + total_h - detail.size().y), detail, p.text_weak);
    }
}

/// Height of the tiles of a page, `width` points wide each: the usual one, or more when the texts
/// of one of them need more lines, as they may with the wider fonts of Linux and macOS.
pub(super) fn common_height(
    ui: &egui::Ui,
    tiles: &[Tile<'_>],
    width: f32,
    with_picture: bool,
) -> f32 {
    tiles.iter().fold(HEIGHT, |height, tile| {
        let [title, detail] = tile.texts(ui, width, with_picture);
        let needed = title.size().y + LINE_GAP + detail.size().y + 2.0 * PADDING;
        height.max(needed.ceil())
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiles_of_a_page_grow_together_with_the_longest_texts() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let tile = |title, detail| Tile { title, detail, selected: false };
        let short = tile("XY", "curves");
        let long = tile("Compare proportions", "counts, percentages, yes or no");
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let height = |tiles: &[Tile<'_>], width| common_height(ui, tiles, width, true);
                // One line each: the usual height.
                assert!((height(&[short, long], 600.0) - HEIGHT).abs() < 0.01);
                assert!((height(&[short], 130.0) - HEIGHT).abs() < 0.01);
                // A narrow tile, or a wide font: room for every line, on every tile.
                let texts = long.texts(ui, 130.0, true);
                assert!(texts.iter().all(|text| text.rows.len() > 1));
                let needed = texts.iter().map(|text| text.size().y).sum::<f32>() + 2.0 * PADDING;
                assert!(needed > HEIGHT);
                assert!(height(&[long, short], 130.0) >= needed);
                assert!(height(&[short, long], 130.0) >= needed);
            });
        });
    }
}
