//! Canvas rendering, rulers, alignment grid, resize handles, drawing tools, and keyboard shortcuts.

use super::interact::{add_object, in_place_editor, interact, start_new_text};
use super::{
    CanvasFrame, DrawTool, HandleSet, Resize, ResizeTarget, annotation_origin, delete_elements,
    movable, move_tags, object_of, place_graph_at, plot_area, sheet_of, translate,
};
use crate::app::App;
use crate::commands::Cmd;
use crate::objects::ObjectOp;
use eframe::egui::{self, Sense};
use variance_engine::core::graph::Annotation;
use variance_engine::core::prefs::Units;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::{DisplayList, Tag};

/// Highlight accent teal used for handles, drag previews, and drop borders.
pub(super) const ACCENT: egui::Color32 = egui::Color32::from_rgb(15, 107, 120);

/// Points per ruler unit and the label step.
fn ruler_unit(units: Units) -> (f32, &'static str) {
    match units {
        Units::Inches => (72.0, "in"),
        Units::Centimeters => (72.0 / 2.54, "cm"),
    }
}

/// Paints horizontal and vertical page rulers along the visible canvas edge.
fn draw_rulers(
    painter: &egui::Painter,
    origin: egui::Pos2,
    zoom: f32,
    page: egui::Vec2,
    units: Units,
    visible: egui::Rect,
) {
    let (page_w, page_h) = (page.x, page.y);
    let (unit, _) = ruler_unit(units);
    let thickness = 16.0;
    let bg = egui::Color32::from_gray(235);
    let fg = egui::Color32::from_gray(90);
    let top = egui::Rect::from_min_max(
        egui::pos2(visible.left(), visible.top()),
        egui::pos2(visible.right(), visible.top() + thickness),
    );
    let left = egui::Rect::from_min_max(
        egui::pos2(visible.left(), visible.top()),
        egui::pos2(visible.left() + thickness, visible.bottom()),
    );
    painter.rect_filled(top, 0.0, bg);
    painter.rect_filled(left, 0.0, bg);
    let font = egui::FontId::proportional(9.0);
    let subdivisions = 4;
    let max_units = (page_w.max(page_h) / unit).ceil() as i32 + 1;
    for k in 0..=max_units * subdivisions {
        let v = k as f32 * unit / subdivisions as f32;
        let major = k % subdivisions == 0;
        let len = if major { thickness * 0.6 } else { thickness * 0.3 };
        let x = origin.x + v * zoom;
        if x >= top.left() + thickness && x <= top.right() && v <= page_w {
            painter.line_segment(
                [egui::pos2(x, top.bottom()), egui::pos2(x, top.bottom() - len)],
                egui::Stroke::new(1.0, fg),
            );
            if major {
                painter.text(
                    egui::pos2(x + 2.0, top.top() + 1.0),
                    egui::Align2::LEFT_TOP,
                    format!("{}", k / subdivisions),
                    font.clone(),
                    fg,
                );
            }
        }
        let y = origin.y + v * zoom;
        if y >= left.top() + thickness && y <= left.bottom() && v <= page_h {
            painter.line_segment(
                [egui::pos2(left.right(), y), egui::pos2(left.right() - len, y)],
                egui::Stroke::new(1.0, fg),
            );
            if major {
                painter.text(
                    egui::pos2(left.left() + 1.0, y + 1.0),
                    egui::Align2::LEFT_TOP,
                    format!("{}", k / subdivisions),
                    font.clone(),
                    fg,
                );
            }
        }
    }
}

/// Paints a translucent half-unit alignment grid over `page`.
fn draw_grid(painter: &egui::Painter, page: egui::Rect, zoom: f32, units: Units) {
    let (unit, _) = ruler_unit(units);
    let step = unit / 2.0 * zoom;
    if step < 4.0 {
        return;
    }
    let stroke = egui::Stroke::new(0.5, egui::Color32::from_rgba_unmultiplied(80, 120, 200, 50));
    let mut x = page.left();
    while x <= page.right() {
        painter.line_segment([egui::pos2(x, page.top()), egui::pos2(x, page.bottom())], stroke);
        x += step;
    }
    let mut y = page.top();
    while y <= page.bottom() {
        painter.line_segment([egui::pos2(page.left(), y), egui::pos2(page.right(), y)], stroke);
        y += step;
    }
}

/// Handles of the primary selection: box or line endpoints, handles, and resize target.
/// Only one selected object has handles.
fn handles(app: &App, id: SheetId, kind: Option<SheetKind>, dl: &DisplayList) -> Option<HandleSet> {
    if !app.ui.graph.extra.is_empty() {
        return None;
    }
    let tag = app.ui.graph.selected?;
    let boxes: Vec<(i8, i8)> =
        vec![(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];
    let origin = annotation_origin(dl, kind);
    let sheet = app.session.project.sheet(id)?;
    match tag {
        Tag::Annotation(i) => {
            let a = match &sheet.content {
                variance_engine::core::SheetContent::Graph(g) => g.annotations.get(i)?,
                variance_engine::core::SheetContent::Layout(l) => l.annotations.get(i)?,
                _ => return None,
            };
            match a {
                Annotation::Rect { x, y, w, h, .. }
                | Annotation::Ellipse { x, y, w, h, .. }
                | Annotation::Image { x, y, w, h, .. } => Some(HandleSet {
                    target: ResizeTarget::Annotation(i),
                    rect: egui::Rect::from_min_size(
                        egui::pos2(*x, *y) + origin,
                        egui::vec2(*w, *h),
                    ),
                    line: None,
                    handles: boxes,
                    keep_ratio: matches!(a, Annotation::Image { .. }),
                }),
                Annotation::Line { x1, y1, x2, y2, .. } => {
                    let (p, q) = (egui::pos2(*x1, *y1) + origin, egui::pos2(*x2, *y2) + origin);
                    Some(HandleSet {
                        target: ResizeTarget::Annotation(i),
                        rect: egui::Rect::from_two_pos(p, q),
                        line: Some((p, q)),
                        handles: vec![(-1, 0), (1, 0)],
                        keep_ratio: false,
                    })
                }
                _ => None,
            }
        }
        Tag::LayoutItem(i) => {
            let it = sheet.as_layout()?.items.get(i)?;
            Some(HandleSet {
                target: ResizeTarget::Item(i),
                rect: egui::Rect::from_min_size(egui::pos2(it.x, it.y), egui::vec2(it.w, it.h)),
                line: None,
                handles: boxes,
                keep_ratio: true,
            })
        }
        Tag::PlotArea | Tag::XAxis | Tag::YAxis if kind == Some(SheetKind::Graph) => {
            Some(HandleSet {
                target: ResizeTarget::PlotArea,
                rect: plot_area(dl)?,
                line: None,
                handles: vec![(1, 0), (0, 1), (1, 1)],
                keep_ratio: false,
            })
        }
        _ => None,
    }
}

/// Position of a handle on a box or a line.
pub(super) fn handle_pos(
    r: egui::Rect,
    line: Option<(egui::Pos2, egui::Pos2)>,
    (hx, hy): (i8, i8),
) -> egui::Pos2 {
    if let Some((a, b)) = line {
        return if hx < 0 { a } else { b };
    }
    let x = match hx {
        -1 => r.left(),
        0 => r.center().x,
        _ => r.right(),
    };
    let y = match hy {
        -1 => r.top(),
        0 => r.center().y,
        _ => r.bottom(),
    };
    egui::pos2(x, y)
}

/// Cursor icon appropriate for hovering or dragging handle `(hx, hy)`.
fn resize_cursor((hx, hy): (i8, i8), line: bool) -> egui::CursorIcon {
    if line {
        return egui::CursorIcon::Crosshair;
    }
    match (hx, hy) {
        (0, _) => egui::CursorIcon::ResizeVertical,
        (_, 0) => egui::CursorIcon::ResizeHorizontal,
        (-1, -1) | (1, 1) => egui::CursorIcon::ResizeNwSe,
        _ => egui::CursorIcon::ResizeNeSw,
    }
}

/// Applies the result of a handle drag.
pub(super) fn apply_resize(
    app: &mut App,
    id: SheetId,
    kind: Option<SheetKind>,
    dl: &DisplayList,
    r: Resize,
    shift: bool,
) {
    let origin = annotation_origin(dl, kind);
    let rect = r.rect(shift);
    let line = r.line();
    let result = match (r.target, kind) {
        (ResizeTarget::Annotation(i), Some(k)) => {
            let set = |list: &mut Vec<Annotation>| {
                let Some(a) = list.get_mut(i) else { return };
                match a {
                    Annotation::Rect { x, y, w, h, .. }
                    | Annotation::Ellipse { x, y, w, h, .. }
                    | Annotation::Image { x, y, w, h, .. } => {
                        *x = rect.left() - origin.x;
                        *y = rect.top() - origin.y;
                        *w = rect.width();
                        *h = rect.height();
                    }
                    Annotation::Line { x1, y1, x2, y2, .. } => {
                        if let Some((p, q)) = line {
                            (*x1, *y1, *x2, *y2) =
                                (p.x - origin.x, p.y - origin.y, q.x - origin.x, q.y - origin.y);
                        }
                    }
                    _ => {}
                }
            };
            if k == SheetKind::Graph {
                app.session.edit_graph(id, "Resize object", |g| set(&mut g.annotations))
            } else {
                app.session.edit_layout(id, "Resize object", |l| set(&mut l.annotations))
            }
        }
        (ResizeTarget::Item(i), _) => app.session.edit_layout(id, "Resize graph", |l| {
            if let Some(it) = l.items.get_mut(i) {
                it.x = rect.left();
                it.y = rect.top();
                it.w = rect.width();
                it.h = rect.height();
            }
        }),
        (ResizeTarget::PlotArea, _) => app.session.edit_graph(id, "Resize graph", |g| {
            g.width = rect.width().clamp(40.0, 2000.0);
            g.height = rect.height().clamp(40.0, 2000.0);
        }),
        _ => Ok(()),
    };
    if let Err(e) = result {
        app.status(e.to_string());
    }
}

/// Keeps a line horizontal, vertical or at 45° (Shift while drawing).
pub(super) fn constrain_line(a: egui::Pos2, b: egui::Pos2) -> egui::Pos2 {
    let d = b - a;
    let angle = d.y.atan2(d.x);
    let step = std::f32::consts::FRAC_PI_4;
    let snapped = (angle / step).round() * step;
    a + egui::vec2(snapped.cos(), snapped.sin()) * d.length()
}

/// Makes a box square (Shift while drawing a shape).
pub(super) fn constrain_square(a: egui::Pos2, b: egui::Pos2) -> egui::Pos2 {
    let d = b - a;
    let s = d.x.abs().max(d.y.abs());
    a + egui::vec2(s * d.x.signum(), s * d.y.signum())
}

/// Draws a graph or layout sheet in `ui`.
pub fn show(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(dl) = app.session.render(id) else { return };
    let kind = app.session.project.sheet(id).map(variance_engine::core::Sheet::kind);
    // Only the active sheet is edited; a second pane only shows its sheet.
    let interactive = app.session.current == Some(id);
    if interactive && app.ui.graph.sheet != Some(id) {
        let tool = app.ui.graph.tool;
        app.ui.graph.reset();
        app.ui.graph.tool = tool;
        app.ui.graph.sheet = Some(id);
    }
    let zoom = app.ui.zoom;
    let p = crate::theme::ui_palette(ui);
    canvas_toolbar(ui, app, kind, interactive, p);
    let sel_tags: Vec<Tag> = if interactive { crate::objects::selection(app) } else { Vec::new() };
    let ruler_pad = if app.ui.rulers { 18.0 } else { 0.0 };
    let origin_shift = annotation_origin(&dl, kind);
    // A graph lies on a sheet of paper, as it will be printed; a layout is its own page.
    let (sheet, offset) = sheet_of(app, &dl, kind);
    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        let size = sheet * zoom + egui::vec2(40.0 + ruler_pad, 40.0 + ruler_pad);
        // The page is centered in the view when it is narrower than the view.
        let avail = ui.available_size();
        let size = egui::vec2(size.x.max(avail.x), size.y);
        let sense = if interactive { Sense::click_and_drag() } else { Sense::hover() };
        let (resp, painter) = ui.allocate_painter(size, sense);
        let left = ((resp.rect.width() - sheet.x * zoom) / 2.0).max(20.0 + ruler_pad);
        let page_origin = resp.rect.min + egui::vec2(left, 20.0 + ruler_pad);
        let page = egui::Rect::from_min_size(page_origin, sheet * zoom);
        let origin = page_origin + offset * zoom;
        paint_page(&painter, app, &dl, (page, origin, zoom), (&sel_tags, sheet, ui.clip_rect()), p);
        if !interactive {
            return;
        }
        let frame = CanvasFrame { id, kind, dl: &dl, origin, zoom, origin_shift };
        app.ui.graph.canvas = Some((origin, zoom));
        handle_layout_drop(ui, app, &frame, &resp, &painter, page);
        let handle_info = if app.ui.graph.drag.is_none() && app.ui.graph.tool.is_none() {
            handles(app, id, kind, &dl)
        } else {
            None
        };
        paint_handles(&painter, &frame, handle_info.as_ref(), app.ui.graph.resize.is_some());
        update_cursor(ui, app, &frame, &resp, handle_info.as_ref());
        let (shift, command) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
        if let Some(tool) = app.ui.graph.tool {
            handle_draw_tool(ui, app, &frame, &resp, &painter, tool, shift);
        } else {
            interact(app, &frame, &resp, &painter, (shift, command), handle_info.as_ref());
        }
        if app.ui.graph.edit.is_some() {
            in_place_editor(ui, app, &frame);
        }
        handle_canvas_keys(ui, app, &frame, &resp);
    });
}

/// Top bar above a graph or layout canvas: Format/Arrange, Export, and contextual hint.
fn canvas_toolbar(
    ui: &mut egui::Ui,
    app: &mut App,
    kind: Option<SheetKind>,
    interactive: bool,
    p: &'static crate::theme::Palette,
) {
    ui.horizontal(|ui| {
        use crate::icons::{Icon, button};
        if kind == Some(SheetKind::Graph) {
            if button(ui, Icon::FormatGraph, "Format Graph…").clicked() {
                app.cmd(Cmd::FormatGraph);
            }
        } else if button(ui, Icon::LayoutSheet, "Arrange Graphs…").clicked() {
            app.cmd(Cmd::ArrangeLayoutDialog);
        }
        if button(ui, Icon::Export, "Export…").clicked() {
            app.cmd(Cmd::Export);
        }
        ui.add_space(6.0);
        let hint = match app.ui.graph.tool.filter(|_| interactive) {
            Some(t) => t.hint(),
            None => {
                "Click to select · drag to move · handles resize · double-click to edit · \
                 right-click for more"
            }
        };
        ui.label(egui::RichText::new(crate::i18n::tr(hint)).size(11.5).color(p.text_weak));
    });
}

/// Paints the paper sheet shadow, display list (with live drag offset), grid, and rulers.
fn paint_page(
    painter: &egui::Painter,
    app: &App,
    dl: &DisplayList,
    geom: (egui::Rect, egui::Pos2, f32),
    overlay: (&[Tag], egui::Vec2, egui::Rect),
    p: &'static crate::theme::Palette,
) {
    let (page, origin, zoom) = geom;
    let (sel_tags, sheet, clip_rect) = overlay;
    // Soft shadow and thin border: the page lies on the desk.
    let shadow = egui::Shadow {
        offset: [0, 2],
        blur: 10,
        spread: 0,
        color: egui::Color32::from_black_alpha(if p.dark { 120 } else { 34 }),
    };
    painter.add(shadow.as_shape(page, 0.0));
    painter.rect_filled(page, 0.0, egui::Color32::WHITE);
    painter.rect_stroke(
        page.expand(0.5),
        0.0,
        egui::Stroke::new(1.0, p.border),
        egui::StrokeKind::Outside,
    );
    let mut shown = dl.clone();
    // Live drag preview (the legend moves as a whole; significance brackets move vertically).
    if let Some((tags, off)) = &app.ui.graph.drag {
        for it in shown.items.iter_mut().filter(|it| tags.contains(&object_of(it.tag))) {
            let dx = if matches!(it.tag, Tag::PairwiseBracket(_, _)) { 0.0 } else { off.x };
            translate(&mut it.prim, dx, off.y);
        }
    }
    crate::paint::paint(painter, &shown, origin, zoom, sel_tags);
    if app.ui.grids {
        draw_grid(painter, page, zoom, app.session.prefs.units);
    }
    if app.ui.rulers {
        draw_rulers(painter, page.min, zoom, sheet, app.session.prefs.units, clip_rect);
    }
}

/// Accepts graphs dragged from the navigator onto a layout page.
fn handle_layout_drop(
    ui: &egui::Ui,
    app: &mut App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
    painter: &egui::Painter,
    page: egui::Rect,
) {
    if frame.kind != Some(SheetKind::Layout) {
        return;
    }
    if resp.dnd_hover_payload::<crate::navigator::NavDrag>().is_some() {
        painter.rect_stroke(
            page.expand(2.0),
            0.0,
            egui::Stroke::new(2.0, ACCENT),
            egui::StrokeKind::Outside,
        );
    }
    if let Some(src) = resp.dnd_release_payload::<crate::navigator::NavDrag>()
        && let Some(at) = ui.ctx().pointer_interact_pos().map(|p| frame.to_pt(p))
    {
        place_graph_at(app, frame.id, src.0, at);
    }
}

/// Paints the square resize handles of the primary selection when not actively resizing.
fn paint_handles(
    painter: &egui::Painter,
    frame: &CanvasFrame<'_>,
    handle_info: Option<&HandleSet>,
    resizing: bool,
) {
    let Some(hs) = handle_info.filter(|_| !resizing) else { return };
    for &h in &hs.handles {
        let c = frame.to_screen(handle_pos(hs.rect, hs.line, h));
        let sq = egui::Rect::from_center_size(c, egui::vec2(7.0, 7.0));
        painter.rect_filled(sq, 1.0, egui::Color32::WHITE);
        painter.rect_stroke(sq, 1.0, egui::Stroke::new(1.2, ACCENT), egui::StrokeKind::Middle);
    }
}

/// Sets the mouse cursor icon according to the active tool, drag, resize handle, or hovered target.
fn update_cursor(
    ui: &egui::Ui,
    app: &App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
    handle_info: Option<&HandleSet>,
) {
    let Some(pos) = resp.hover_pos() else { return };
    let handle_under = handle_info.and_then(|hs| {
        hs.handles
            .iter()
            .copied()
            .find(|&h| (frame.to_screen(handle_pos(hs.rect, hs.line, h)) - pos).length() <= 6.0)
            .map(|h| (h, hs.line.is_some()))
    });
    let icon = if let Some(t) = app.ui.graph.tool {
        if t.is_text() { egui::CursorIcon::Text } else { egui::CursorIcon::Crosshair }
    } else if let Some(r) = &app.ui.graph.resize {
        resize_cursor(r.handle, r.line.is_some())
    } else if app.ui.graph.drag.is_some() {
        egui::CursorIcon::Grabbing
    } else if let Some((h, is_line)) = handle_under {
        resize_cursor(h, is_line)
    } else if let Some(t) = frame.hit(pos).filter(movable) {
        if matches!(t, Tag::PairwiseBracket(_, _)) {
            egui::CursorIcon::ResizeVertical
        } else {
            egui::CursorIcon::Move
        }
    } else {
        egui::CursorIcon::Default
    };
    ui.ctx().set_cursor_icon(icon);
}

/// Handles dragging/clicking to draw a new annotation when a [`DrawTool`] is active.
fn handle_draw_tool(
    ui: &egui::Ui,
    app: &mut App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
    painter: &egui::Painter,
    tool: DrawTool,
    shift: bool,
) {
    if resp.drag_started_by(egui::PointerButton::Primary)
        && let Some(p) = ui.input(|i| i.pointer.press_origin())
    {
        let q = frame.to_pt(p);
        app.ui.graph.drawing = Some((q, q));
    }
    if resp.dragged_by(egui::PointerButton::Primary)
        && let (Some((a, b)), Some(p)) =
            (app.ui.graph.drawing.as_mut(), resp.interact_pointer_pos())
    {
        let q = frame.to_pt(p);
        *b = if !shift {
            q
        } else if tool.is_line() {
            constrain_line(*a, q)
        } else {
            constrain_square(*a, q)
        };
    }
    if let Some((a, b)) = app.ui.graph.drawing {
        let (sa, sb) = (frame.to_screen(a), frame.to_screen(b));
        let stroke = egui::Stroke::new(1.5, ACCENT);
        if tool.is_line() {
            painter.line_segment([sa, sb], stroke);
        } else if matches!(tool, DrawTool::Ellipse | DrawTool::Arc) {
            let r = egui::Rect::from_two_pos(sa, sb);
            painter.add(egui::Shape::ellipse_stroke(r.center(), r.size() / 2.0, stroke));
        } else {
            painter.rect_stroke(
                egui::Rect::from_two_pos(sa, sb),
                0.0,
                stroke,
                egui::StrokeKind::Middle,
            );
        }
    }
    if resp.drag_stopped() {
        if let Some((a, b)) = app.ui.graph.drawing.take() {
            app.ui.graph.tool = None;
            if tool.is_text() {
                start_new_text(app, tool, a - frame.origin_shift);
            } else {
                let obj = tool.object(a - frame.origin_shift, b - frame.origin_shift);
                add_object(app, frame.id, frame.kind, obj, "Draw object");
            }
        }
    } else if resp.clicked()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let a = frame.to_pt(p) - frame.origin_shift;
        app.ui.graph.tool = None;
        if tool.is_text() {
            start_new_text(app, tool, a);
        } else {
            add_object(app, frame.id, frame.kind, tool.object(a, a), "Draw object");
        }
    }
    if resp.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.ui.graph.tool = None;
        app.ui.graph.drawing = None;
    }
}

/// Handles Delete, Escape, arrow-key nudging, and Ctrl+scroll zoom on the canvas.
fn handle_canvas_keys(
    ui: &egui::Ui,
    app: &mut App,
    frame: &CanvasFrame<'_>,
    resp: &egui::Response,
) {
    if !(resp.hovered() || resp.has_focus()) || app.ui.graph.edit.is_some() {
        return;
    }
    if !crate::app::typing(ui.ctx()) {
        let (del, esc, arrows, fine) = ui.input(|i| {
            let mut d = egui::Vec2::ZERO;
            if i.key_pressed(egui::Key::ArrowLeft) {
                d.x -= 1.0;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                d.x += 1.0;
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                d.y -= 1.0;
            }
            if i.key_pressed(egui::Key::ArrowDown) {
                d.y += 1.0;
            }
            (
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::Escape),
                d,
                !i.modifiers.shift,
            )
        });
        let tags = crate::objects::selection(app);
        let has_objects = tags.iter().any(|t| matches!(t, Tag::Annotation(_) | Tag::LayoutItem(_)));
        if del {
            if has_objects {
                app.cmd(Cmd::Object(ObjectOp::Delete));
            } else if frame.kind == Some(SheetKind::Graph) {
                delete_elements(app, frame.id, &tags);
            }
        }
        if esc {
            app.ui.graph.clear();
        }
        if arrows != egui::Vec2::ZERO {
            let step = if fine { 1.0 } else { 10.0 };
            if has_objects {
                app.cmd(Cmd::Object(ObjectOp::Nudge(arrows.x * step, arrows.y * step)));
            } else {
                let special: Vec<Tag> = tags.into_iter().filter(movable).collect();
                if !special.is_empty() {
                    move_tags(app, frame.id, frame.kind, &special, arrows * step);
                }
            }
        }
    }
    // Ctrl/Cmd + wheel and trackpad pinch zoom (egui converts command+scroll into zoom_delta).
    if app.ui.dialog.is_none() && ui.rect_contains_pointer(ui.clip_rect()) {
        let zoom_delta = ui.input(egui::InputState::zoom_delta);
        if (zoom_delta - 1.0).abs() > f32::EPSILON {
            app.ui.zoom = (app.ui.zoom * zoom_delta).clamp(0.1, 10.0);
        }
    }
}
