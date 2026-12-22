//! Property editor for graph and layout [`Annotation`] objects.

use super::{color_button, combo, opt_color};
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::graph::{Annotation, Arrows, TextAlign};
use variance_engine::core::style::{Color, LineDash};

/// Wraps the selected characters of a text field in `^{…}` (superscript) or `_{…}`.
fn wrap_selection(ui: &egui::Ui, id: egui::Id, text: &mut String, open: &str) {
    let range = egui::text_edit::TextEditState::load(ui.ctx(), id)
        .and_then(|st| st.cursor.char_range())
        .map(|r| {
            let (a, b) = (r.primary.index, r.secondary.index);
            (a.min(b), a.max(b))
        });
    let chars: Vec<char> = text.chars().collect();
    let (a, b) = match range {
        Some((a, b)) if a < b && b <= chars.len() => (a, b),
        // No selection: the last character.
        _ if !chars.is_empty() => (chars.len() - 1, chars.len()),
        _ => return,
    };
    let inner: String = chars[a..b].iter().collect();
    *text = format!(
        "{}{open}{inner}}}{}",
        chars[..a].iter().collect::<String>(),
        chars[b..].iter().collect::<String>()
    );
}

/// Renders the contextual property controls for one [`Annotation`].
pub fn annotation_editor(ui: &mut egui::Ui, a: &mut Annotation) {
    match a {
        Annotation::Text { .. } => edit_text(ui, a),
        Annotation::Line { .. } => edit_line(ui, a),
        Annotation::Rect { w, h, stroke, fill, x, y, radius } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(x).prefix("x "));
                ui.add(egui::DragValue::new(y).prefix("y "));
                ui.add(egui::DragValue::new(w).prefix("w ").range(1.0..=2000.0));
                ui.add(egui::DragValue::new(h).prefix("h ").range(1.0..=2000.0));
            });
            ui.horizontal(|ui| {
                ui.label(tr("Rounded corners"));
                ui.add(egui::DragValue::new(radius).range(0.0..=200.0));
            });
            color_button(ui, "Border", stroke);
            opt_color(ui, "Fill", fill, Color::rgb(230, 230, 230));
        }
        Annotation::Ellipse { w, h, stroke, fill, x, y, arc } => {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(x).prefix("x "));
                ui.add(egui::DragValue::new(y).prefix("y "));
                ui.add(egui::DragValue::new(w).prefix("w ").range(1.0..=2000.0));
                ui.add(egui::DragValue::new(h).prefix("h ").range(1.0..=2000.0));
            });
            let mut is_arc = arc.is_some();
            if ui.checkbox(&mut is_arc, tr("Arc (open portion of the ellipse)")).changed() {
                *arc = is_arc.then_some((0.0, 180.0));
            }
            if let Some((start, sweep)) = arc.as_mut() {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(start)
                            .prefix(format!("{} ", tr("start")))
                            .suffix("°")
                            .range(-360.0..=360.0),
                    );
                    ui.add(
                        egui::DragValue::new(sweep)
                            .prefix(format!("{} ", tr("sweep")))
                            .suffix("°")
                            .range(-360.0..=360.0),
                    );
                });
            }
            color_button(ui, "Border", stroke);
            if arc.is_none() {
                opt_color(ui, "Fill", fill, Color::rgb(230, 230, 230));
            }
        }
        Annotation::Table { x, y, size, grid, bold_header, max_rows, .. } => {
            ui.label(tr("Embedded table (kept up to date with its sheet)"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(x).prefix("x "));
                ui.add(egui::DragValue::new(y).prefix("y "));
                ui.label(tr("Font"));
                ui.add(egui::DragValue::new(size).range(5.0..=24.0));
                ui.label(tr("Rows"));
                ui.add(egui::DragValue::new(max_rows).range(1..=500));
            });
            ui.checkbox(grid, tr("Grid lines"));
            ui.checkbox(bold_header, tr("Bold header"));
        }
        Annotation::Image { .. } => edit_image(ui, a),
        Annotation::Group { items, locked } => {
            ui.label(crate::i18n::tr_args("Group of {} object(s)", &[&items.len()]));
            ui.checkbox(locked, tr("Locked (cannot be moved)"));
        }
    }
}

/// Property editor for [`Annotation::Text`].
fn edit_text(ui: &mut egui::Ui, a: &mut Annotation) {
    let Annotation::Text {
        text,
        size,
        color,
        bold,
        italic,
        angle,
        boxed,
        x,
        y,
        underline,
        align,
        fill,
    } = a
    else {
        return;
    };
    ui.label(tr("Text ({info:Name} and {result:Sheet|tab|row|col} are replaced by values; \\alpha, x^{2}, CO_{2} are understood):"));
    let id = ui.make_persistent_id("annotation_text");
    let out = egui::TextEdit::multiline(text)
        .id(id)
        .desired_rows(3)
        .desired_width(f32::INFINITY)
        .show(ui);
    // Ctrl+Shift+= superscript, Ctrl+= subscript, on the selection.
    if out.response.has_focus() {
        let (sup, sub) = ui.input_mut(|i| {
            let sup = i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::Equals,
            )) || i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::Plus,
            ));
            let sub = i.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::Equals,
            ));
            (sup, sub)
        });
        if sup {
            wrap_selection(ui, id, text, "^{");
        }
        if sub {
            wrap_selection(ui, id, text, "_{");
        }
    }
    ui.horizontal(|ui| {
        if ui.button("x²").on_hover_text(tr("Superscript the selection (Ctrl+Shift+=)")).clicked()
        {
            wrap_selection(ui, id, text, "^{");
        }
        if ui.button("x₂").on_hover_text(tr("Subscript the selection (Ctrl+=)")).clicked() {
            wrap_selection(ui, id, text, "_{");
        }
        ui.label(tr("Size"));
        ui.add(egui::DragValue::new(size).range(4.0..=144.0));
        ui.toggle_value(bold, egui::RichText::new("B").strong()).on_hover_text(tr("Bold (Ctrl+B)"));
        ui.toggle_value(italic, egui::RichText::new("I").italics())
            .on_hover_text(tr("Italic (Ctrl+I)"));
        ui.toggle_value(underline, egui::RichText::new("U").underline())
            .on_hover_text(tr("Underline (Ctrl+U)"));
    });
    ui.horizontal(|ui| {
        for al in TextAlign::ALL {
            ui.selectable_value(align, al, tr(al.label()));
        }
        ui.checkbox(boxed, tr("Border"));
    });
    ui.horizontal(|ui| {
        ui.label("Angle");
        ui.add(egui::DragValue::new(angle).range(-180.0..=180.0));
        ui.label("X");
        ui.add(egui::DragValue::new(x));
        ui.label("Y");
        ui.add(egui::DragValue::new(y));
    });
    color_button(ui, "Color", color);
    opt_color(ui, "Background", fill, Color::WHITE);
}

/// Property editor for [`Annotation::Line`].
fn edit_line(ui: &mut egui::Ui, a: &mut Annotation) {
    let Annotation::Line { width, color, dash, arrows, x1, y1, x2, y2, label } = a else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label(tr("Text along the line:"));
        ui.text_edit_singleline(label);
    });
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(x1).prefix("x1 "));
        ui.add(egui::DragValue::new(y1).prefix("y1 "));
        ui.add(egui::DragValue::new(x2).prefix("x2 "));
        ui.add(egui::DragValue::new(y2).prefix("y2 "));
    });
    ui.horizontal(|ui| {
        ui.label(tr("Width"));
        ui.add(egui::DragValue::new(width).range(0.25..=10.0).speed(0.1));
    });
    let dashes: Vec<(LineDash, &str)> = LineDash::ALL.iter().map(|d| (*d, d.label())).collect();
    combo(ui, "ann_dash", "Style:", dash, &dashes);
    combo(
        ui,
        "ann_arrow",
        "Arrows:",
        arrows,
        &[
            (Arrows::None, "None"),
            (Arrows::End, "At the end"),
            (Arrows::Start, "At the start"),
            (Arrows::Both, "At both ends"),
        ],
    );
    color_button(ui, "Color", color);
}

/// Property editor for [`Annotation::Image`].
fn edit_image(ui: &mut egui::Ui, a: &mut Annotation) {
    let Annotation::Image { x, y, w, h, border, data, crop, quarter_turns } = a else {
        return;
    };
    let kb = format!("{:.0}", data.len() as f64 / 1024.0);
    ui.label(crate::i18n::tr_args("Picture ({} kB)", &[&kb]));
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(x).prefix("x "));
        ui.add(egui::DragValue::new(y).prefix("y "));
    });
    ui.horizontal(|ui| {
        let ratio = if *w > 0.0 { *h / *w } else { 1.0 };
        let mut nw = *w;
        if ui.add(egui::DragValue::new(&mut nw).prefix("w ").range(4.0..=3000.0)).changed() {
            *w = nw;
            *h = nw * ratio;
        }
        ui.add(egui::DragValue::new(h).prefix("h ").range(4.0..=3000.0));
    });
    if let Some((pw, ph, _)) = variance_engine::render::picture::header(data)
        && ui.button(tr("Original proportions")).clicked()
    {
        let (pw, ph) = if *quarter_turns % 2 == 1 { (ph, pw) } else { (pw, ph) };
        let visible_w = pw as f32 * (1.0 - crop[0] - crop[2]);
        let visible_h = ph as f32 * (1.0 - crop[1] - crop[3]);
        *h = *w * visible_h.max(1.0) / visible_w.max(1.0);
    }
    ui.horizontal(|ui| {
        ui.label(tr("Rotate:"));
        if ui.button("⟲ 90°").clicked() {
            *quarter_turns = (*quarter_turns + 3) % 4;
            std::mem::swap(w, h);
        }
        if ui.button("⟳ 90°").clicked() {
            *quarter_turns = (*quarter_turns + 1) % 4;
            std::mem::swap(w, h);
        }
    });
    ui.label(tr("Crop (% of each side):"));
    ui.horizontal(|ui| {
        for (k, side) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
            let mut pct = crop[k] * 100.0;
            if ui
                .add(
                    egui::DragValue::new(&mut pct)
                        .range(0.0..=45.0)
                        .speed(0.5)
                        .prefix(format!("{} ", tr(side)))
                        .suffix("%"),
                )
                .changed()
            {
                crop[k] = pct / 100.0;
            }
        }
    });
    ui.checkbox(border, tr("Border"));
}
