//! Graph and axis formatting dialogs and context-menu quick formatting.
//!
//! Shared form helpers live here so the Format Axes and Format Graph dialogs stay visually
//! consistent.

pub mod axes;
pub mod graph;
pub mod quick;

use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::prefs::Units;
use variance_engine::core::style::{Color, LineDash};

/// Draws a refined section micro-heading followed by a thin horizontal rule.
pub(in crate::format) fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        crate::theme::section_label(ui, title);
        let rest = ui.available_rect_before_wrap();
        let y = rest.center().y;
        let p = crate::theme::ui_palette(ui);
        ui.painter().line_segment(
            [
                egui::pos2(rest.left() + 6.0, y),
                egui::pos2((rest.right() - 10.0).max(rest.left() + 6.0), y),
            ],
            egui::Stroke::new(1.0, p.border),
        );
    });
    ui.add_space(3.0);
}

/// Returns the points-per-unit conversion factor and short suffix for the user's length units.
pub(in crate::format) fn unit(app: &App) -> (f32, &'static str) {
    match app.session.prefs.units {
        Units::Inches => (72.0, "in"),
        Units::Centimeters => (72.0 / 2.54, "cm"),
    }
}

/// Edits a length stored in points using the user's preferred units (centimeters or inches).
pub(in crate::format) fn length(
    ui: &mut egui::Ui,
    value_pt: &mut f32,
    factor: f32,
    unit: &str,
    range: (f32, f32),
) {
    let mut v = *value_pt / factor;
    let r = ui.add(
        egui::DragValue::new(&mut v)
            .speed(0.02)
            .range(range.0 / factor..=range.1 / factor)
            .max_decimals(2)
            .suffix(format!(" {unit}")),
    );
    if r.changed() {
        *value_pt = v * factor;
    }
}

/// Inline sRGBA color swatch that updates `color` on edit.
pub(in crate::format) fn color_edit(ui: &mut egui::Ui, color: &mut Color) {
    let mut c32 = crate::paint::c32(*color);
    if crate::theme::color_swatch(ui, &mut c32).changed() {
        *color = crate::paint::from_c32(c32);
    }
}

/// Color control that may follow the automatic color scheme (`None` = automatic).
pub(in crate::format) fn auto_color(ui: &mut egui::Ui, color: &mut Option<Color>, auto: Color) {
    ui.horizontal(|ui| {
        let mut is_auto = color.is_none();
        if ui.checkbox(&mut is_auto, "Auto").changed() {
            *color = if is_auto { None } else { Some(auto) };
        }
        let mut c32 = crate::paint::c32(color.unwrap_or(auto));
        ui.add_enabled_ui(!is_auto, |ui| {
            if crate::theme::color_swatch(ui, &mut c32).changed() {
                *color = Some(crate::paint::from_c32(c32));
            }
        });
    });
}

/// Combo box choosing a line dash pattern.
pub(in crate::format) fn dash_combo(ui: &mut egui::Ui, id: &str, dash: &mut LineDash) {
    crate::theme::combo_box(id).selected_text(tr(dash.label())).show_ui(ui, |ui| {
        for d in LineDash::ALL {
            ui.selectable_value(dash, d, tr(d.label()));
        }
    });
}

/// Records the Cancel button rectangle during UI tests so tests can click it reliably.
#[cfg(not(test))]
pub(in crate::format) fn record_cancel(_rect: egui::Rect) {}

/// Records the Cancel button rectangle during UI tests so tests can click it reliably.
#[cfg(test)]
pub(in crate::format) fn record_cancel(rect: egui::Rect) {
    crate::ui_tests::LAST_CANCEL.with(|c| c.set(Some(rect)));
}
