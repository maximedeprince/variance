//! Graph and layout canvas: painting, selection (click, Shift/Ctrl+click, rubber band),
//! moving objects, the legend and the titles, resizing with handles (objects, graphs placed
//! on a layout, plotting area), drawing tools, text edited in place, keyboard nudging,
//! rulers and grid, context menus.

mod canvas;
mod interact;
mod menus;

pub use canvas::show;
pub use interact::start_edit_title;

use crate::app::App;
use crate::commands::Cmd;
use eframe::egui;
use variance_engine::core::graph::{Annotation, Arrows};
use variance_engine::core::prefs::Units;
use variance_engine::core::style::{Color, LineDash};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::{DisplayList, Prim, Tag};

/// Drawing tool chosen in the toolbar: the next drag (or click) on the canvas draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawTool {
    /// Text, typed in place after a click.
    Text,
    /// Text with a border and a white background.
    TextBox,
    /// Straight line.
    Line,
    /// Line with an arrowhead at its end.
    Arrow,
    /// Line with a text in its middle.
    LineText,
    /// Rectangle.
    Rect,
    /// Ellipse (circle with Shift).
    Ellipse,
    /// Half ellipse, open.
    Arc,
}

impl DrawTool {
    /// The tool started by an "add object" command.
    pub fn of(cmd: &Cmd) -> Option<DrawTool> {
        Some(match cmd {
            Cmd::AddText => DrawTool::Text,
            Cmd::AddTextBox => DrawTool::TextBox,
            Cmd::AddLine => DrawTool::Line,
            Cmd::AddArrow => DrawTool::Arrow,
            Cmd::AddLineText => DrawTool::LineText,
            Cmd::AddRect => DrawTool::Rect,
            Cmd::AddEllipse => DrawTool::Ellipse,
            Cmd::AddArc => DrawTool::Arc,
            _ => return None,
        })
    }

    /// Returns whether this tool creates an in-place text annotation.
    pub(super) fn is_text(self) -> bool {
        matches!(self, DrawTool::Text | DrawTool::TextBox)
    }

    /// Returns whether this tool draws a line segment (line, arrow, or labeled line).
    pub(super) fn is_line(self) -> bool {
        matches!(self, DrawTool::Line | DrawTool::Arrow | DrawTool::LineText)
    }

    /// Hint shown in the status bar while the tool is active.
    pub fn hint(self) -> &'static str {
        if self.is_text() {
            "Click where the text goes, then type it (Enter to finish, Shift+Enter for a new \
             line, Esc to cancel)"
        } else if self.is_line() {
            "Drag from the start to the end of the line (Shift: horizontal, vertical or 45°; \
             Esc to cancel)"
        } else {
            "Drag on the sheet to draw the shape (Shift: square or circle; Esc to cancel)"
        }
    }

    /// The object drawn from `a` to `b` (coordinates of the annotations of the sheet). A
    /// click without drag gives an object of default size at `a`.
    pub(super) fn object(self, a: egui::Pos2, b: egui::Pos2) -> Annotation {
        let tiny = (b - a).length() < 3.0;
        let (x1, y1, x2, y2) =
            if tiny { (a.x, a.y, a.x + 80.0, a.y) } else { (a.x, a.y, b.x, b.y) };
        let r = if tiny {
            egui::Rect::from_min_size(a, egui::vec2(80.0, 40.0))
        } else {
            egui::Rect::from_two_pos(a, b)
        };
        match self {
            DrawTool::Line | DrawTool::Arrow | DrawTool::LineText => Annotation::Line {
                x1,
                y1,
                x2,
                y2,
                color: Color::BLACK,
                width: 1.0,
                dash: LineDash::Solid,
                arrows: if self == DrawTool::Arrow { Arrows::End } else { Arrows::None },
                label: if self == DrawTool::LineText { "Text".into() } else { String::new() },
            },
            DrawTool::Rect => Annotation::Rect {
                x: r.left(),
                y: r.top(),
                w: r.width(),
                h: r.height(),
                stroke: Color::BLACK,
                fill: None,
                radius: 0.0,
            },
            DrawTool::Ellipse | DrawTool::Arc => Annotation::Ellipse {
                x: r.left(),
                y: r.top(),
                w: r.width(),
                h: r.height(),
                stroke: Color::BLACK,
                fill: None,
                arc: (self == DrawTool::Arc).then_some((0.0, 180.0)),
            },
            DrawTool::Text | DrawTool::TextBox => new_text(self == DrawTool::TextBox, a.x, a.y, ""),
        }
    }
}

/// A text object (or text box) with the default style.
pub(super) fn new_text(boxed: bool, x: f32, y: f32, text: &str) -> Annotation {
    let mut a = Annotation::text(x, y, text, 11.0);
    if boxed && let Annotation::Text { boxed, fill, .. } = &mut a {
        *boxed = true;
        *fill = Some(Color::WHITE);
    }
    a
}

/// Part of the format of a graph (inspector or Format Graph dialog) to bring forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatFocus {
    /// Type, size, frame, colors.
    Graph,
    /// Title of the graph.
    Title,
    /// Legend.
    Legend,
    /// X axis.
    XAxis,
    /// Left Y axis.
    YAxis,
    /// Right Y axis.
    Y2Axis,
    /// One data set (index in the graph's data set list).
    DataSet(usize),
    /// A curve fitted by an analysis (index in the graph's list of curves).
    Curve(usize),
    /// Labels on bars and annotations from analyses.
    Annotations,
}

impl FormatFocus {
    /// Section matching a selected element.
    pub fn of(tag: Tag) -> Option<FormatFocus> {
        Some(match tag {
            Tag::Title => FormatFocus::Title,
            Tag::Legend => FormatFocus::Legend,
            Tag::LegendEntry(i) | Tag::DataSet(i) => FormatFocus::DataSet(i),
            Tag::Curve(i) => FormatFocus::Curve(i),
            Tag::XAxis | Tag::AxisTitle(0) => FormatFocus::XAxis,
            Tag::YAxis | Tag::AxisTitle(1) => FormatFocus::YAxis,
            Tag::Y2Axis | Tag::AxisTitle(_) => FormatFocus::Y2Axis,
            Tag::PairwiseBracket(_, _) => FormatFocus::Annotations,
            Tag::PlotArea => FormatFocus::Graph,
            _ => return None,
        })
    }
}

/// What a resize handle changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResizeTarget {
    /// A drawing, a picture, a text box of the sheet.
    Annotation(usize),
    /// A graph placed on a layout.
    Item(usize),
    /// The plotting area of the graph (its width and height).
    PlotArea,
}

/// A handle being dragged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resize {
    /// Object resized.
    pub target: ResizeTarget,
    /// Side of the box: -1 (left/top), 0, 1 (right/bottom); for a line, (-1, 0) moves its
    /// start and (1, 0) its end.
    pub handle: (i8, i8),
    /// Box at the start (page points).
    pub start: egui::Rect,
    /// Line at the start (page points), for lines.
    pub line: Option<(egui::Pos2, egui::Pos2)>,
    /// Pointer movement since the start (page points).
    pub delta: egui::Vec2,
    /// Corners keep the proportions (graphs on a layout, pictures).
    pub keep_ratio: bool,
}

impl Resize {
    /// Box after the movement (`shift` keeps the proportions on a corner).
    pub(super) fn rect(&self, shift: bool) -> egui::Rect {
        let s = self.start;
        let (mut x0, mut y0, mut x1, mut y1) = (s.left(), s.top(), s.right(), s.bottom());
        let (hx, hy) = self.handle;
        let d = self.delta;
        match hx {
            -1 => x0 += d.x,
            1 => x1 += d.x,
            _ => {}
        }
        match hy {
            -1 => y0 += d.y,
            1 => y1 += d.y,
            _ => {}
        }
        if (self.keep_ratio || shift) && hx != 0 && hy != 0 && s.width() > 0.0 && s.height() > 0.0 {
            let k = (((x1 - x0) / s.width()) + ((y1 - y0) / s.height())) / 2.0;
            let (w, h) = (s.width() * k, s.height() * k);
            if hx == -1 {
                x0 = x1 - w;
            } else {
                x1 = x0 + w;
            }
            if hy == -1 {
                y0 = y1 - h;
            } else {
                y1 = y0 + h;
            }
        }
        let min = 4.0;
        if x1 - x0 < min {
            if hx == -1 { x0 = x1 - min } else { x1 = x0 + min }
        }
        if y1 - y0 < min {
            if hy == -1 { y0 = y1 - min } else { y1 = y0 + min }
        }
        egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
    }

    /// Line after the movement.
    pub(super) fn line(&self) -> Option<(egui::Pos2, egui::Pos2)> {
        let (a, b) = self.line?;
        Some(if self.handle.0 < 0 { (a + self.delta, b) } else { (a, b + self.delta) })
    }
}

/// Active resize handles for the single primary selected element.
pub(super) struct HandleSet {
    /// Element resized by dragging any handle in `handles`.
    pub target: ResizeTarget,
    /// Bounding box of the element in page points.
    pub rect: egui::Rect,
    /// Endpoints in page points when resizing a line annotation.
    pub line: Option<(egui::Pos2, egui::Pos2)>,
    /// Handle descriptors `(hx, hy)` with values in `-1..=1`.
    pub handles: Vec<(i8, i8)>,
    /// Whether corner drags preserve aspect ratio by default.
    pub keep_ratio: bool,
}

/// Text edited in place on the canvas.
#[derive(Debug, Clone, PartialEq)]
pub struct InPlaceEdit {
    /// What the text belongs to.
    pub target: EditTarget,
    /// Text being typed.
    pub text: String,
    /// Top-left corner of the editor (page points).
    pub at: egui::Pos2,
    /// Width of the editor (points).
    pub width: f32,
    /// Font size (points).
    pub size: f32,
    /// The keyboard focus was given to the editor.
    pub focused: bool,
}

/// Owner of a text edited in place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EditTarget {
    /// Title of the graph.
    Title,
    /// Title of an axis (0 = X, 1 = left Y, 2 = right Y).
    AxisTitle(u8),
    /// Text object of the sheet.
    Annotation(usize),
    /// Text object not created yet (text tools), at this position of the annotations.
    NewText {
        /// Text box (border and background).
        boxed: bool,
        /// Horizontal position in annotation coordinates.
        x: f32,
        /// Vertical position in annotation coordinates.
        y: f32,
    },
}

/// Canvas state.
#[derive(Default)]
pub struct GraphUi {
    /// Primary selected element.
    pub selected: Option<Tag>,
    /// Other selected elements (multiple selection).
    pub extra: Vec<Tag>,
    /// Drag in progress: moved tags and offset accumulated in points.
    pub drag: Option<(Vec<Tag>, egui::Vec2)>,
    /// Where the drag in progress started (page points): moves and resizes follow the
    /// pointer from there.
    pub drag_from: Option<egui::Pos2>,
    /// Rubber-band selection: start and current corner in points.
    pub marquee: Option<(egui::Pos2, egui::Pos2)>,
    /// Drawing tool waiting for a drag on the canvas.
    pub tool: Option<DrawTool>,
    /// Object being drawn: start and current point (page points).
    pub drawing: Option<(egui::Pos2, egui::Pos2)>,
    /// Handle being dragged.
    pub resize: Option<Resize>,
    /// Text edited in place.
    pub edit: Option<InPlaceEdit>,
    /// Section of the inspector to open (the selection changed).
    pub focus: Option<FormatFocus>,
    /// Sheet the selection belongs to.
    pub sheet: Option<SheetId>,
    /// Screen position of the top-left corner of the page and zoom, at the last frame.
    pub canvas: Option<(egui::Pos2, f32)>,
}

impl GraphUi {
    /// Whether a tag is selected.
    pub fn is_selected(&self, t: Tag) -> bool {
        self.selected == Some(t) || self.extra.contains(&t)
    }

    /// Clears the selection.
    pub fn clear(&mut self) {
        self.selected = None;
        self.extra.clear();
    }

    /// Forgets everything (selection, drags, tool, text being edited).
    pub fn reset(&mut self) {
        *self = GraphUi::default();
    }

    /// Selects one element only.
    pub(super) fn select(&mut self, t: Tag) {
        self.clear();
        self.selected = Some(t);
        self.focus = FormatFocus::of(t);
    }
}

/// Coordinate frame shared across canvas painting, hit testing, and mouse interaction.
pub(super) struct CanvasFrame<'a> {
    /// Active sheet identifier.
    pub id: SheetId,
    /// Kind of the active sheet (`Graph` or `Layout`).
    pub kind: Option<SheetKind>,
    /// Rendered display list for the active sheet.
    pub dl: &'a DisplayList,
    /// Top-left corner of the display list in screen pixels.
    pub origin: egui::Pos2,
    /// Current canvas zoom factor.
    pub zoom: f32,
    /// Offset from display-list origin to annotation coordinates (plot area on a graph).
    pub origin_shift: egui::Vec2,
}

impl CanvasFrame<'_> {
    /// Converts a screen position into display-list page points.
    pub(super) fn to_pt(&self, p: egui::Pos2) -> egui::Pos2 {
        egui::pos2((p.x - self.origin.x) / self.zoom, (p.y - self.origin.y) / self.zoom)
    }

    /// Converts a display-list page point into screen coordinates.
    pub(super) fn to_screen(&self, q: egui::Pos2) -> egui::Pos2 {
        self.origin + q.to_vec2() * self.zoom
    }

    /// Hit-tests `p` in screen coordinates, returning the raw display-list [`Tag`].
    pub(super) fn hit_raw(&self, p: egui::Pos2) -> Option<Tag> {
        let q = self.to_pt(p);
        let t = self.dl.hit_test(q.x, q.y, 3.0 / self.zoom.max(0.1));
        (t != Tag::None).then_some(t)
    }

    /// Hit-tests `p` in screen coordinates, collapsing legend entries into [`Tag::Legend`].
    pub(super) fn hit(&self, p: egui::Pos2) -> Option<Tag> {
        self.hit_raw(p).map(object_of)
    }
}

/// Elements moved as one: every entry of the legend belongs to the legend.
pub(super) fn object_of(t: Tag) -> Tag {
    match t {
        Tag::LegendEntry(_) => Tag::Legend,
        t => t,
    }
}

/// Elements that can be dragged.
pub(super) fn movable(t: &Tag) -> bool {
    matches!(
        t,
        Tag::Annotation(_)
            | Tag::LayoutItem(_)
            | Tag::Legend
            | Tag::Title
            | Tag::AxisTitle(_)
            | Tag::PairwiseBracket(_, _)
    )
}

/// Bounding box of the items of a tag in a display list.
pub(super) fn tag_box(dl: &DisplayList, tag: Tag) -> Option<egui::Rect> {
    let mut r: Option<egui::Rect> = None;
    for it in dl.items.iter().filter(|i| object_of(i.tag) == tag) {
        let b = match &it.prim {
            Prim::Line { points, .. } | Prim::Polygon { points, .. } => egui::Rect::from_points(
                &points.iter().map(|(x, y)| egui::pos2(*x, *y)).collect::<Vec<_>>(),
            ),
            Prim::Rect { x, y, w, h, .. } | Prim::Image { x, y, w, h, .. } => {
                egui::Rect::from_min_size(egui::pos2(*x, *y), egui::vec2(*w, *h))
            }
            Prim::Circle { cx, cy, r, .. } => {
                egui::Rect::from_center_size(egui::pos2(*cx, *cy), egui::vec2(2.0 * r, 2.0 * r))
            }
            Prim::Text { x, y, text, font, halign, valign, angle, .. } => {
                let (x0, y0, x1, y1) = variance_engine::render::metrics::text_bounds(
                    *x, *y, text, font, *halign, *valign, *angle,
                );
                egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
            }
        };
        r = Some(r.map_or(b, |a| a.union(b)));
    }
    r
}

/// Plotting area of a graph (page points).
pub(super) fn plot_area(dl: &DisplayList) -> Option<egui::Rect> {
    dl.items.iter().find_map(|it| match (&it.prim, it.tag) {
        (Prim::Rect { x, y, w, h, .. }, Tag::PlotArea) => {
            Some(egui::Rect::from_min_size(egui::pos2(*x, *y), egui::vec2(*w, *h)))
        }
        _ => None,
    })
}

/// Origin of the annotation coordinates: the plotting area of a graph, the page of a
/// layout.
pub(super) fn annotation_origin(dl: &DisplayList, kind: Option<SheetKind>) -> egui::Vec2 {
    if kind == Some(SheetKind::Graph) {
        plot_area(dl).map_or(egui::Vec2::ZERO, |r| r.min.to_vec2())
    } else {
        egui::Vec2::ZERO
    }
}

/// Paper under a sheet (points) and where the drawing lies on it: graphs are shown on a
/// portrait page (A4, or Letter with inches), larger if they need it; layouts are pages.
pub fn sheet_of(app: &App, dl: &DisplayList, kind: Option<SheetKind>) -> (egui::Vec2, egui::Vec2) {
    if kind != Some(SheetKind::Graph) {
        return (egui::vec2(dl.width, dl.height), egui::Vec2::ZERO);
    }
    let (pw, ph) = match app.session.prefs.units {
        Units::Inches => (612.0f32, 792.0f32),
        Units::Centimeters => (595.0, 842.0),
    };
    let (pw, ph) = (pw.max(dl.width + 40.0), ph.max(dl.height + 40.0));
    let offset = egui::vec2((pw - dl.width) / 2.0, ((ph - dl.height) * 0.4).max(20.0));
    (egui::vec2(pw, ph), offset)
}

/// Applies an undoable edit to a graph sheet, reporting any error to the status bar.
pub(super) fn edit_graph(
    app: &mut App,
    id: SheetId,
    label: &str,
    f: impl FnOnce(&mut variance_engine::core::graph::GraphSpec),
) {
    if let Err(e) = app.session.edit_graph(id, label, f) {
        app.status(e.to_string());
    }
}

/// Axis `k` of a graph (0 = X, 1 = left Y, 2 = right Y).
pub(super) fn axis_mut(
    g: &mut variance_engine::core::graph::GraphSpec,
    k: u8,
) -> &mut variance_engine::core::graph::Axis {
    match k {
        0 => &mut g.x_axis,
        1 => &mut g.y_axis,
        _ => &mut g.y2_axis,
    }
}

/// Places a graph on a layout, centered on `at` (page points), at most half the page wide.
pub fn place_graph_at(app: &mut App, layout: SheetId, graph: SheetId, at: egui::Pos2) {
    if app.session.project.sheet(graph).map(variance_engine::core::Sheet::kind)
        != Some(SheetKind::Graph)
    {
        app.status("Only graphs can be placed on a layout");
        return;
    }
    let Some(dl) = app.session.render(graph) else { return };
    let (w, h) = (dl.width.max(1.0), dl.height.max(1.0));
    let mut index = None;
    let r = app.session.edit_layout(layout, "Place graph", |l| {
        let (pw, ph) = l.dimensions();
        let s = (pw * 0.5 / w).min(ph * 0.5 / h).min(1.0);
        let (iw, ih) = (w * s, h * s);
        let x = (at.x - iw / 2.0).clamp(0.0, (pw - iw).max(0.0));
        let y = (at.y - ih / 2.0).clamp(0.0, (ph - ih).max(0.0));
        l.items.push(variance_engine::core::layout::LayoutItem::linked(graph, x, y, iw, ih));
        index = Some(l.items.len() - 1);
    });
    match r {
        Ok(()) => {
            if let Some(i) = index {
                app.ui.graph.select(Tag::LayoutItem(i));
            }
        }
        Err(e) => app.status(e.to_string()),
    }
}

/// Delete key on elements of the graph: hides the legend, title, or significance bracket,
/// or clears an axis title.
pub fn delete_elements(app: &mut App, id: SheetId, tags: &[Tag]) {
    let tags: Vec<Tag> = tags.to_vec();
    if !tags.iter().any(|t| {
        matches!(t, Tag::Legend | Tag::Title | Tag::AxisTitle(_) | Tag::PairwiseBracket(_, _))
    }) {
        return;
    }
    edit_graph(app, id, "Delete", |g| {
        for t in &tags {
            match t {
                Tag::Legend => g.legend.show = false,
                Tag::Title => g.show_title = false,
                Tag::AxisTitle(k) => {
                    let a = axis_mut(g, *k);
                    a.title.clear();
                    a.title_offset = (0.0, 0.0);
                }
                Tag::PairwiseBracket(a, b) => {
                    if let Some(pw) = g.pairwise.as_mut()
                        && !pw.hidden.contains(&(*a, *b))
                    {
                        pw.hidden.push((*a, *b));
                    }
                }
                _ => {}
            }
        }
    });
    app.ui.graph.clear();
}

/// Moves annotations, layout items, the legend and the titles by an offset (one undo step).
pub(super) fn move_tags(
    app: &mut App,
    id: SheetId,
    kind: Option<SheetKind>,
    tags: &[Tag],
    off: egui::Vec2,
) {
    let r = match kind {
        Some(SheetKind::Graph) => app.session.edit_graph(id, "Move object", |g| {
            let mut legend_moved = false;
            for t in tags {
                match t {
                    Tag::Annotation(i) => {
                        if let Some(a) = g.annotations.get_mut(*i).filter(|a| !a.is_locked()) {
                            a.translate(off.x, off.y);
                        }
                    }
                    Tag::Legend | Tag::LegendEntry(_) if !legend_moved => {
                        legend_moved = true;
                        g.legend.offset.0 += off.x;
                        g.legend.offset.1 += off.y;
                    }
                    Tag::Title => {
                        g.title_offset.0 += off.x;
                        g.title_offset.1 += off.y;
                    }
                    Tag::AxisTitle(k) => {
                        let a = axis_mut(g, *k);
                        a.title_offset.0 += off.x;
                        a.title_offset.1 += off.y;
                    }
                    Tag::PairwiseBracket(a, b) => {
                        if let Some(pw) = g.pairwise.as_mut() {
                            pw.add_offset(*a, *b, off.y);
                        }
                    }
                    _ => {}
                }
            }
        }),
        Some(SheetKind::Layout) => app.session.edit_layout(id, "Move object", |l| {
            for t in tags {
                match t {
                    Tag::Annotation(i) => {
                        if let Some(a) = l.annotations.get_mut(*i).filter(|a| !a.is_locked()) {
                            a.translate(off.x, off.y);
                        }
                    }
                    Tag::LayoutItem(i) => {
                        if let Some(it) = l.items.get_mut(*i) {
                            it.x += off.x;
                            it.y += off.y;
                        }
                    }
                    _ => {}
                }
            }
        }),
        _ => Ok(()),
    };
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Translates a display-list primitive in place for live drag previews.
pub(super) fn translate(p: &mut Prim, dx: f32, dy: f32) {
    match p {
        Prim::Line { points, .. } | Prim::Polygon { points, .. } => {
            for (x, y) in points.iter_mut() {
                *x += dx;
                *y += dy;
            }
        }
        Prim::Rect { x, y, .. } | Prim::Text { x, y, .. } | Prim::Image { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        Prim::Circle { cx, cy, .. } => {
            *cx += dx;
            *cy += dy;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::canvas::{constrain_line, constrain_square};
    use super::*;

    #[test]
    fn resize_box_and_ratio() {
        let r = Resize {
            target: ResizeTarget::PlotArea,
            handle: (1, 1),
            start: egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(100.0, 50.0)),
            line: None,
            delta: egui::vec2(20.0, 10.0),
            keep_ratio: false,
        };
        let b = r.rect(false);
        assert_eq!((b.width(), b.height()), (120.0, 60.0));
        // Proportions kept: 1.2 × on both sides.
        let k = Resize { keep_ratio: true, delta: egui::vec2(20.0, 0.0), ..r }.rect(false);
        assert!((k.width() / k.height() - 2.0).abs() < 1e-4);
        // A box never collapses or turns inside out.
        let tiny = Resize { delta: egui::vec2(-500.0, -500.0), ..r }.rect(false);
        assert!(tiny.width() >= 4.0 && tiny.height() >= 4.0);
        // Left handle moves the left side only.
        let left = Resize { handle: (-1, 0), delta: egui::vec2(5.0, 30.0), ..r }.rect(false);
        assert_eq!((left.left(), left.right(), left.height()), (15.0, 110.0, 50.0));
    }

    #[test]
    fn drawing_tools_make_objects() {
        let a = egui::pos2(10.0, 20.0);
        match DrawTool::Rect.object(a, egui::pos2(60.0, 0.0)) {
            Annotation::Rect { x, y, w, h, .. } => {
                assert_eq!((x, y, w, h), (10.0, 0.0, 50.0, 20.0));
            }
            other => panic!("{other:?}"),
        }
        // A click gives an object of default size.
        match DrawTool::Arrow.object(a, a) {
            Annotation::Line { x2, arrows, .. } => {
                assert_eq!(x2, 90.0);
                assert_eq!(arrows, Arrows::End);
            }
            other => panic!("{other:?}"),
        }
        let l = constrain_line(egui::pos2(0.0, 0.0), egui::pos2(10.0, 1.0));
        assert!(l.y.abs() < 1e-4);
        let s = constrain_square(egui::pos2(0.0, 0.0), egui::pos2(10.0, -4.0));
        assert_eq!((s.x, s.y), (10.0, -10.0));
    }
}
