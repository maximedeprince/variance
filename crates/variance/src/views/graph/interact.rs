//! Mouse selection, dragging, resizing, double-click dispatch, and in-place text editing.

use super::canvas::{ACCENT, apply_resize, handle_pos};
use super::menus::{element_menu, object_menu, sheet_menu};
use super::{
    CanvasFrame, DrawTool, EditTarget, FormatFocus, HandleSet, InPlaceEdit, Resize, ResizeTarget,
    annotation_origin, axis_mut, edit_graph, movable, move_tags, new_text, object_of, plot_area,
    tag_box,
};
use crate::app::App;
use crate::commands::Cmd;
use crate::format::axes::AxesTab;
use eframe::egui;
use variance_engine::core::graph::Annotation;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::Tag;

/// Starts editing the title of the graph or of one of its axes, in place.
pub fn start_edit_title(app: &mut App, id: SheetId, target: EditTarget) {
    let Some(g) = app.session.project.sheet(id).and_then(|s| s.as_graph()).cloned() else {
        return;
    };
    let Some(dl) = app.session.render(id) else { return };
    let area = plot_area(&dl)
        .unwrap_or(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(g.width, g.height)));
    let (text, size, tag, fallback) = match target {
        EditTarget::Title => (
            g.title.clone(),
            g.title_size,
            Tag::Title,
            egui::pos2(area.center().x, 8.0 + g.title_offset.1),
        ),
        EditTarget::AxisTitle(k) => {
            let a = match k {
                0 => &g.x_axis,
                1 => &g.y_axis,
                _ => &g.y2_axis,
            };
            let fallback = match k {
                0 => egui::pos2(area.center().x, area.bottom() + a.font_size * 2.5),
                1 => egui::pos2(area.left() - 40.0, area.center().y),
                _ => egui::pos2(area.right() + 40.0, area.center().y),
            };
            (a.title.clone(), a.title_size, Tag::AxisTitle(k), fallback)
        }
        _ => return,
    };
    let width = (variance_engine::render::metrics::text_width(
        &text,
        &variance_engine::render::Font::new("Arial", size),
    ) + 40.0)
        .max(140.0);
    let center = tag_box(&dl, tag).map_or(fallback, |b| b.center());
    if target == EditTarget::Title && !g.show_title {
        edit_graph(app, id, "Show title", |g| g.show_title = true);
    }
    app.ui.graph.edit = Some(InPlaceEdit {
        target,
        text,
        at: egui::pos2(center.x - width / 2.0, center.y - size * 0.8),
        width,
        size,
        focused: false,
    });
}

/// Starts editing a text object in place.
fn start_edit_annotation(app: &mut App, id: SheetId, kind: Option<SheetKind>, i: usize) {
    let Some(dl) = app.session.render(id) else { return };
    let annotations = match app.session.project.sheet(id).map(|s| &s.content) {
        Some(variance_engine::core::SheetContent::Graph(g)) => &g.annotations,
        Some(variance_engine::core::SheetContent::Layout(l)) => &l.annotations,
        _ => return,
    };
    let Some(Annotation::Text { text, size, .. }) = annotations.get(i) else { return };
    let origin = annotation_origin(&dl, kind);
    let (x0, y0, x1, _) = crate::objects::bounds(&app.session.project, &annotations[i]);
    app.ui.graph.edit = Some(InPlaceEdit {
        target: EditTarget::Annotation(i),
        text: text.clone(),
        at: egui::pos2(x0, y0) + origin,
        width: (x1 - x0 + 40.0).max(120.0),
        size: *size,
        focused: false,
    });
}

/// Applies (or drops, when `commit` is false) the text edited in place.
fn finish_edit(app: &mut App, id: SheetId, kind: Option<SheetKind>, commit: bool) {
    let Some(e) = app.ui.graph.edit.take() else { return };
    if !commit {
        return;
    }
    let text = e.text.trim_end_matches('\n').to_string();
    match e.target {
        EditTarget::Title => edit_graph(app, id, "Edit title", |g| {
            g.show_title = !text.is_empty();
            g.title = text;
        }),
        EditTarget::AxisTitle(k) => {
            edit_graph(app, id, "Edit axis title", |g| axis_mut(g, k).title = text);
        }
        EditTarget::Annotation(i) => {
            let apply = |list: &mut Vec<Annotation>| {
                if text.trim().is_empty() {
                    if i < list.len() {
                        list.remove(i);
                    }
                } else if let Some(Annotation::Text { text: t, .. }) = list.get_mut(i) {
                    *t = text.clone();
                }
            };
            let r = match kind {
                Some(SheetKind::Graph) => {
                    app.session.edit_graph(id, "Edit text", |g| apply(&mut g.annotations))
                }
                Some(SheetKind::Layout) => {
                    app.session.edit_layout(id, "Edit text", |l| apply(&mut l.annotations))
                }
                _ => Ok(()),
            };
            if let Err(err) = r {
                app.status(err.to_string());
            }
            if text.trim().is_empty() {
                app.ui.graph.clear();
            }
        }
        EditTarget::NewText { boxed, x, y } => {
            if !text.trim().is_empty() {
                add_object(app, id, kind, new_text(boxed, x, y, &text), "Add text");
            }
        }
    }
}

/// Adds an object to the sheet and selects it.
pub(super) fn add_object(
    app: &mut App,
    id: SheetId,
    kind: Option<SheetKind>,
    a: Annotation,
    label: &str,
) {
    let mut index = None;
    let r = match kind {
        Some(SheetKind::Graph) => app.session.edit_graph(id, label, |g| {
            g.annotations.push(a);
            index = Some(g.annotations.len() - 1);
        }),
        Some(SheetKind::Layout) => app.session.edit_layout(id, label, |l| {
            l.annotations.push(a);
            index = Some(l.annotations.len() - 1);
        }),
        _ => Ok(()),
    };
    match r {
        Ok(()) => {
            if let Some(i) = index {
                app.ui.graph.select(Tag::Annotation(i));
            }
        }
        Err(e) => app.status(e.to_string()),
    }
}

/// Opens the editor of a new text object (text tools).
pub(super) fn start_new_text(app: &mut App, tool: DrawTool, at: egui::Pos2) {
    app.ui.graph.clear();
    app.ui.graph.edit = Some(InPlaceEdit {
        target: EditTarget::NewText { boxed: tool == DrawTool::TextBox, x: at.x, y: at.y },
        text: String::new(),
        at,
        width: 160.0,
        size: 11.0,
        focused: false,
    });
}

/// Selection, moving and resizing with the mouse, double-click and context menus.
pub(super) fn interact(
    app: &mut App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
    painter: &egui::Painter,
    mods: (bool, bool),
    handle_info: Option<&HandleSet>,
) {
    let (shift, command) = mods;
    let multi = shift || command;
    handle_clicks(app, frame, resp, multi);
    handle_drag_start(app, frame, resp, multi, handle_info);
    if resp.dragged_by(egui::PointerButton::Primary)
        && let (Some(from), Some(p)) = (app.ui.graph.drag_from, resp.interact_pointer_pos())
    {
        let d = frame.to_pt(p) - from;
        if let Some(r) = app.ui.graph.resize.as_mut() {
            r.delta = d;
        } else if let Some((_, off)) = app.ui.graph.drag.as_mut() {
            *off = d;
        } else if let Some((_, cur)) = app.ui.graph.marquee.as_mut() {
            *cur = frame.to_pt(p);
        }
    }
    paint_drag_previews(app, frame, painter, shift);
    if resp.drag_stopped() {
        finish_drag(app, frame, shift, multi);
    }
    if crate::app::double_clicked(resp) {
        handle_double_click(app, frame, resp);
    }
    resp.context_menu(|ui| {
        let sel = app.ui.graph.selected;
        let entry = app.ui.graph.extra.iter().copied().find(|t| matches!(t, Tag::LegendEntry(_)));
        match sel {
            Some(Tag::Annotation(_) | Tag::LayoutItem(_)) => object_menu(ui, app),
            Some(t)
                if frame.kind == Some(SheetKind::Graph)
                    && FormatFocus::of(t).is_some()
                    && t != Tag::PlotArea =>
            {
                element_menu(ui, app, frame.id, entry.unwrap_or(t));
            }
            _ => {
                if let Some(k) = frame.kind {
                    sheet_menu(ui, app, k);
                }
            }
        }
    });
}

/// Updates selection on primary and secondary mouse clicks.
fn handle_clicks(app: &mut App, frame: &CanvasFrame<'_>, resp: &egui::Response, multi: bool) {
    if resp.clicked()
        && let Some(p) = resp.interact_pointer_pos()
    {
        match (frame.hit(p), multi) {
            (Some(t), true) => {
                if app.ui.graph.is_selected(t) {
                    if app.ui.graph.selected == Some(t) {
                        app.ui.graph.selected = app.ui.graph.extra.first().copied();
                        if !app.ui.graph.extra.is_empty() {
                            app.ui.graph.extra.remove(0);
                        }
                    } else {
                        app.ui.graph.extra.retain(|x| *x != t);
                    }
                } else if app.ui.graph.selected.is_none() {
                    app.ui.graph.selected = Some(t);
                } else {
                    app.ui.graph.extra.push(t);
                }
            }
            (Some(t), false) => {
                app.ui.graph.select(t);
                if let Some(Tag::LegendEntry(i)) = frame.hit_raw(p) {
                    app.ui.graph.focus = Some(FormatFocus::DataSet(i));
                }
            }
            (None, _) => app.ui.graph.clear(),
        }
    }
    if resp.secondary_clicked()
        && let Some(p) = resp.interact_pointer_pos()
    {
        match frame.hit_raw(p) {
            Some(raw) => {
                let t = object_of(raw);
                if !app.ui.graph.is_selected(t) {
                    app.ui.graph.select(t);
                }
                // The menu of a legend entry formats its data set.
                if let Tag::LegendEntry(_) = raw {
                    app.ui.graph.extra.retain(|x| !matches!(x, Tag::LegendEntry(_)));
                    app.ui.graph.extra.push(raw);
                }
            }
            None => app.ui.graph.clear(),
        }
    }
}

/// Starts a resize, element drag, or marquee selection where the primary button went down.
fn handle_drag_start(
    app: &mut App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
    multi: bool,
    handle_info: Option<&HandleSet>,
) {
    // Drag: a handle resizes, a movable element moves, the background draws a rubber band.
    // Everything is decided where the button went down (egui starts a drag a few pixels
    // further).
    if !resp.drag_started_by(egui::PointerButton::Primary) {
        return;
    }
    let Some(p) = resp.ctx.input(|i| i.pointer.press_origin()) else { return };
    app.ui.graph.drag_from = Some(frame.to_pt(p));
    let on_handle = handle_info.and_then(|hs| {
        hs.handles
            .iter()
            .copied()
            .find(|&h| (frame.to_screen(handle_pos(hs.rect, hs.line, h)) - p).length() <= 6.0)
            .map(|h| Resize {
                target: hs.target,
                handle: h,
                start: hs.rect,
                line: hs.line,
                delta: egui::Vec2::ZERO,
                keep_ratio: hs.keep_ratio,
            })
    });
    if let Some(r) = on_handle {
        app.ui.graph.resize = Some(r);
        return;
    }
    match frame.hit(p) {
        Some(t) if movable(&t) => {
            if !app.ui.graph.is_selected(t) {
                if !multi {
                    app.ui.graph.clear();
                }
                if app.ui.graph.selected.is_none() {
                    app.ui.graph.select(t);
                } else {
                    app.ui.graph.extra.push(t);
                }
            }
            let tags: Vec<Tag> =
                crate::objects::selection(app).into_iter().filter(movable).collect();
            app.ui.graph.drag = Some((tags, egui::Vec2::ZERO));
        }
        Some(t) => app.ui.graph.select(t),
        None => {
            let q = frame.to_pt(p);
            app.ui.graph.marquee = Some((q, q));
        }
    }
}

/// Paints active resize-outline and rubber-band marquee previews.
fn paint_drag_previews(app: &App, frame: &CanvasFrame<'_>, painter: &egui::Painter, shift: bool) {
    if let Some(r) = &app.ui.graph.resize {
        let stroke = egui::Stroke::new(1.2, ACCENT);
        if let Some((a, b)) = r.line() {
            painter.line_segment([frame.to_screen(a), frame.to_screen(b)], stroke);
        } else {
            let b = r.rect(shift);
            painter.rect_stroke(
                egui::Rect::from_min_max(frame.to_screen(b.min), frame.to_screen(b.max)),
                0.0,
                stroke,
                egui::StrokeKind::Middle,
            );
            if r.target == ResizeTarget::PlotArea {
                painter.text(
                    frame.to_screen(b.max) + egui::vec2(6.0, 6.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:.0} × {:.0} pt", b.width(), b.height()),
                    egui::FontId::proportional(11.0),
                    ACCENT,
                );
            }
        }
    }
    if let Some((a, b)) = app.ui.graph.marquee {
        let r = egui::Rect::from_two_pos(a, b);
        let screen = egui::Rect::from_min_max(frame.to_screen(r.min), frame.to_screen(r.max));
        painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(30, 120, 255, 30));
        painter.rect_stroke(screen, 0.0, egui::Stroke::new(1.0, ACCENT), egui::StrokeKind::Middle);
    }
}

/// Commits an active resize, drag move, or rubber-band marquee selection when the drag ends.
fn finish_drag(app: &mut App, frame: &CanvasFrame<'_>, shift: bool, multi: bool) {
    app.ui.graph.drag_from = None;
    if let Some(r) = app.ui.graph.resize.take()
        && r.delta.length() > 0.01
    {
        apply_resize(app, frame.id, frame.kind, frame.dl, r, shift);
    }
    if let Some((tags, off)) = app.ui.graph.drag.take()
        && off.length() > 0.01
    {
        move_tags(app, frame.id, frame.kind, &tags, off);
    }
    if let Some((a, b)) = app.ui.graph.marquee.take() {
        let r = egui::Rect::from_two_pos(a, b);
        let mut tags: Vec<Tag> = Vec::new();
        for it in &frame.dl.items {
            let t = object_of(it.tag);
            if matches!(t, Tag::Annotation(_) | Tag::LayoutItem(_))
                && !tags.contains(&t)
                && let Some(bx) = tag_box(frame.dl, t)
                && r.contains_rect(bx)
            {
                tags.push(t);
            }
        }
        if !multi {
            app.ui.graph.clear();
        }
        for t in tags {
            if !app.ui.graph.is_selected(t) {
                if app.ui.graph.selected.is_none() {
                    app.ui.graph.selected = Some(t);
                } else {
                    app.ui.graph.extra.push(t);
                }
            }
        }
    }
}

/// Dispatches double-click on annotations, layout graphs, titles, axes, and data sets.
fn handle_double_click(app: &mut App, frame: &CanvasFrame<'_>, resp: &egui::Response) {
    let raw = frame.hit_raw(resp.interact_pointer_pos().unwrap_or_default());
    match raw {
        Some(Tag::Annotation(i)) => {
            let is_text = match app.session.project.sheet(frame.id).map(|s| &s.content) {
                Some(variance_engine::core::SheetContent::Graph(g)) => {
                    matches!(g.annotations.get(i), Some(Annotation::Text { .. }))
                }
                Some(variance_engine::core::SheetContent::Layout(l)) => {
                    matches!(l.annotations.get(i), Some(Annotation::Text { .. }))
                }
                _ => false,
            };
            if is_text {
                start_edit_annotation(app, frame.id, frame.kind, i);
            } else {
                app.ui.graph.select(Tag::Annotation(i));
                app.cmd(Cmd::FormatObject);
            }
        }
        Some(Tag::LayoutItem(i)) => {
            let item = app
                .session
                .project
                .sheet(frame.id)
                .and_then(|s| s.as_layout())
                .and_then(|l| l.items.get(i))
                .cloned();
            if let Some(it) = item {
                if it.placeholder {
                    app.ui.dialog = crate::dialogs::Dialog::PlaceGraph(Box::new(
                        crate::dialogs::PlaceGraphState::for_placeholder(&app.session, frame.id, i),
                    ));
                } else if it.is_linked() {
                    app.cmd(Cmd::Goto(it.graph));
                }
            }
        }
        Some(Tag::Title) => start_edit_title(app, frame.id, EditTarget::Title),
        Some(Tag::AxisTitle(k)) => start_edit_title(app, frame.id, EditTarget::AxisTitle(k)),
        Some(Tag::PairwiseBracket(_, _)) if frame.kind == Some(SheetKind::Graph) => {
            app.cmd(Cmd::Pairwise);
        }
        // An axis opens the Format Axes dialog on its tab.
        Some(t @ (Tag::XAxis | Tag::YAxis | Tag::Y2Axis | Tag::PlotArea))
            if (app.session.project.sheet(frame.id).and_then(|s| s.as_graph()))
                .is_some_and(|g| g.kind.has_axes()) =>
        {
            let tab = match t {
                Tag::XAxis => AxesTab::X,
                Tag::YAxis => AxesTab::Y,
                Tag::Y2Axis => AxesTab::Y2,
                _ => AxesTab::Frame,
            };
            app.cmd(Cmd::FormatAxes(Some(tab)));
        }
        Some(t) if frame.kind == Some(SheetKind::Graph) => match FormatFocus::of(t) {
            Some(f) => app.cmd(Cmd::FormatGraphAt(f)),
            None => app.cmd(Cmd::FormatGraph),
        },
        _ if frame.kind == Some(SheetKind::Graph) => app.cmd(Cmd::FormatGraph),
        _ => {}
    }
}

/// The text editor drawn over the canvas.
pub(super) fn in_place_editor(ui: &mut egui::Ui, app: &mut App, frame: &CanvasFrame<'_>) {
    let Some(mut e) = app.ui.graph.edit.take() else { return };
    // A new text is placed in annotation coordinates; the others in page coordinates.
    let at_page = match e.target {
        EditTarget::NewText { .. } => e.at + frame.origin_shift,
        _ => e.at,
    };
    let pos = frame.to_screen(at_page);
    let edit_id = egui::Id::new(("in_place_text", frame.id));
    let mut commit = false;
    let mut cancel = false;
    egui::Area::new(edit_id.with("area")).order(egui::Order::Foreground).fixed_pos(pos).show(
        ui.ctx(),
        |ui| {
            egui::Frame::new()
                .fill(egui::Color32::WHITE)
                .stroke(egui::Stroke::new(1.0, ACCENT))
                .inner_margin(egui::Margin::same(2))
                .show(ui, |ui| {
                    let font = egui::FontId::proportional((e.size * frame.zoom).clamp(8.0, 72.0));
                    let multiline =
                        matches!(e.target, EditTarget::Annotation(_) | EditTarget::NewText { .. });
                    let te = if multiline {
                        egui::TextEdit::multiline(&mut e.text).desired_rows(1).return_key(Some(
                            egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter),
                        ))
                    } else {
                        egui::TextEdit::singleline(&mut e.text)
                    };
                    let r = ui.add(
                        te.id(edit_id)
                            .font(font)
                            .text_color(egui::Color32::BLACK)
                            .background_color(egui::Color32::WHITE)
                            .desired_width(e.width * frame.zoom),
                    );
                    if !e.focused {
                        r.request_focus();
                        e.focused = true;
                    }
                    let (enter, esc) = ui.input(|i| {
                        (
                            i.key_pressed(egui::Key::Enter) && !i.modifiers.shift,
                            i.key_pressed(egui::Key::Escape),
                        )
                    });
                    if esc {
                        cancel = true;
                    } else if enter || (r.lost_focus() && e.focused) {
                        commit = true;
                    }
                });
        },
    );
    if cancel {
        app.ui.graph.edit = None;
    } else if commit {
        app.ui.graph.edit = Some(e);
        finish_edit(app, frame.id, frame.kind, true);
    } else {
        app.ui.graph.edit = Some(e);
    }
}
