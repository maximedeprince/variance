//! Arrange commands on the objects selected on a graph or a layout: duplicate, delete,
//! order, align, distribute, group, lock, nudge, position; and on the graphs of a layout:
//! center on page, equalize sizes, align axes.

use crate::app::App;
use variance_engine::core::graph::Annotation;
use variance_engine::core::{Project, SheetId, SheetKind};
use variance_engine::render::metrics::text_width;
use variance_engine::render::{Font, Prim, Tag};

/// How selected objects are aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignKind {
    /// Left edges.
    Left,
    /// Horizontal centers.
    Center,
    /// Right edges.
    Right,
    /// Top edges.
    Top,
    /// Vertical centers.
    Middle,
    /// Bottom edges.
    Bottom,
}

impl AlignKind {
    /// All alignments, in menu order.
    pub const ALL: [AlignKind; 6] = [
        AlignKind::Left,
        AlignKind::Center,
        AlignKind::Right,
        AlignKind::Top,
        AlignKind::Middle,
        AlignKind::Bottom,
    ];

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            AlignKind::Left => "Left",
            AlignKind::Center => "Center",
            AlignKind::Right => "Right",
            AlignKind::Top => "Top",
            AlignKind::Middle => "Middle",
            AlignKind::Bottom => "Bottom",
        }
    }
}

/// An object operation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObjectOp {
    /// Clone selected objects slightly offset from the originals.
    Duplicate,
    /// Remove selected objects from the graph or layout.
    Delete,
    /// Move selected objects in front of all other objects.
    ToFront,
    /// Move selected objects behind all other objects.
    ToBack,
    /// Align selected objects along one edge or center line.
    Align(AlignKind),
    /// Even spacing: horizontally (`true`) or vertically.
    Distribute(bool),
    /// Combine two or more selected annotations into one group.
    Group,
    /// Dissolve selected annotation groups back into individual objects.
    Ungroup,
    /// Toggle movement/resize locking on selected annotations.
    Lock,
    /// Shift selected objects by `(dx, dy)` points.
    Nudge(f32, f32),
    /// Position and size of the primary selection: x, y, width, height.
    Position(f32, f32, f32, f32),
    /// Center selected objects as a unit on the layout page.
    CenterOnPage,
    /// Match all selected layout items to the primary item's width and height.
    EqualizeSizes,
    /// Align the X axes (`true`) or the Y axes of the graphs selected on a layout.
    AlignAxes(bool),
    /// Line or border thickness of the selected objects.
    LineWidth(f32),
    /// Font size change of the selected text objects (points, may be negative).
    FontSize(f32),
    /// Bold, italic or underline of the selected text objects.
    ToggleStyle(TextStyle),
    /// Font size of the text objects (points).
    SetFontSize(f32),
    /// Color of the text objects.
    TextColor(variance_engine::core::style::Color),
    /// Justification of the text objects.
    TextAlign(variance_engine::core::graph::TextAlign),
}

/// Style flags of text objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    /// Bold typeface toggle.
    Bold,
    /// Italic typeface toggle.
    Italic,
    /// Underline decoration toggle.
    Underline,
}

/// Bounding box `(x0, y0, x1, y1)` of an annotation, in points.
pub fn bounds(project: &Project, a: &Annotation) -> (f32, f32, f32, f32) {
    match a {
        Annotation::Text { x, y, text, size, bold, italic, align, .. } => {
            let font = Font { family: "Arial".into(), size: *size, bold: *bold, italic: *italic };
            let t = variance_engine::render::resolve_hooks(project, text);
            let lines: Vec<&str> = t.lines().collect();
            let w = lines
                .iter()
                .map(|l| variance_engine::render::richtext::width(l, &font))
                .fold(0.0, f32::max)
                .max(size * 0.5);
            let h = if lines.is_empty() {
                size * 1.2
            } else {
                lines.iter().map(|l| variance_engine::render::richtext::line_height(l, &font)).sum()
            };
            let x0 = match align {
                variance_engine::core::graph::TextAlign::Left => *x,
                variance_engine::core::graph::TextAlign::Center => x - w / 2.0,
                variance_engine::core::graph::TextAlign::Right => x - w,
            };
            (x0, *y, x0 + w, y + h)
        }
        Annotation::Line { x1, y1, x2, y2, .. } => {
            (x1.min(*x2), y1.min(*y2), x1.max(*x2), y1.max(*y2))
        }
        Annotation::Rect { x, y, w, h, .. }
        | Annotation::Ellipse { x, y, w, h, .. }
        | Annotation::Image { x, y, w, h, .. } => (*x, *y, x + w, y + h),
        Annotation::Table { x, y, source, output, part, size, max_rows, .. } => {
            let cells = variance_engine::render::graph::embedded_cells(
                project, *source, *output, *part, *max_rows,
            );
            let font = Font::new("Arial", *size);
            let ncols = cells.iter().map(Vec::len).max().unwrap_or(0);
            let w: f32 = (0..ncols)
                .map(|c| {
                    cells
                        .iter()
                        .map(|r| r.get(c).map_or(0.0, |t| text_width(t, &font)))
                        .fold(0.0, f32::max)
                        + size * 0.8
                })
                .sum();
            (*x, *y, x + w.max(20.0), y + size * 1.45 * cells.len().max(1) as f32)
        }
        Annotation::Group { items, .. } => {
            items.iter().map(|i| bounds(project, i)).fold(
                (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
                |b, r| (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
            )
        }
    }
}

/// Every selected tag (primary first).
pub fn selection(app: &App) -> Vec<Tag> {
    let mut v: Vec<Tag> = app.ui.graph.selected.into_iter().collect();
    for t in &app.ui.graph.extra {
        if !v.contains(t) {
            v.push(*t);
        }
    }
    v
}

/// Replaces the active graph/layout selection with `tags` (first element becomes primary).
fn set_selection(app: &mut App, tags: Vec<Tag>) {
    let mut it = tags.into_iter();
    app.ui.graph.selected = it.next();
    app.ui.graph.extra = it.collect();
}

/// Plotting area of a graph placed on a layout, in page coordinates.
fn plot_area_on_page(
    app: &App,
    item: &variance_engine::core::layout::LayoutItem,
) -> Option<(f32, f32, f32, f32)> {
    let dl = app.session.render(item.graph)?;
    let s = item.w / dl.width.max(1.0);
    dl.items.iter().find_map(|it| match (&it.prim, it.tag) {
        (Prim::Rect { x, y, w, h, .. }, Tag::PlotArea) => {
            Some((item.x + x * s, item.y + y * s, w * s, h * (item.h / dl.height.max(1.0))))
        }
        _ => None,
    })
}

/// A movable box: an annotation or a graph placed on a layout.
#[derive(Clone, Copy)]
enum Target {
    /// Annotation index on a graph or layout sheet.
    Annotation(usize),
    /// Placed graph item index on a layout sheet.
    Item(usize),
}

/// Pre-edit snapshot of a graph or layout sheet used to compute object movements.
struct SheetSnapshot {
    /// Cloned project (needed to resolve text hooks and embedded tables for bounds).
    project: Project,
    /// Annotations on the active graph or layout.
    annotations: Vec<Annotation>,
    /// Placed graphs on the active layout (empty for a graph sheet).
    items: Vec<variance_engine::core::layout::LayoutItem>,
    /// Layout page dimensions `(width, height)`, or `None` for a graph sheet.
    page: Option<(f32, f32)>,
}

impl SheetSnapshot {
    /// Captures annotations, layout items, and page size for sheet `id`.
    fn capture(app: &App, id: SheetId) -> Option<Self> {
        let project = app.session.project.clone();
        let (annotations, items, page) = match project.sheet(id).map(|s| &s.content) {
            Some(variance_engine::core::SheetContent::Graph(g)) => {
                (g.annotations.clone(), Vec::new(), None)
            }
            Some(variance_engine::core::SheetContent::Layout(l)) => {
                let (w, h) = l.dimensions();
                (l.annotations.clone(), l.items.clone(), Some((w, h)))
            }
            _ => return None,
        };
        Some(Self { project, annotations, items, page })
    }

    /// Bounding box `(x0, y0, x1, y1)` of a target before the edit.
    fn box_of(&self, t: Target) -> Option<(f32, f32, f32, f32)> {
        match t {
            Target::Annotation(i) => self.annotations.get(i).map(|a| bounds(&self.project, a)),
            Target::Item(i) => self.items.get(i).map(|it| (it.x, it.y, it.x + it.w, it.y + it.h)),
        }
    }

    /// Returns whether `t` is a locked annotation group.
    fn is_locked(&self, t: Target) -> bool {
        matches!(t, Target::Annotation(i) if self.annotations.get(i).is_some_and(Annotation::is_locked))
    }
}

/// Undo label describing an [`ObjectOp`].
fn op_label(op: &ObjectOp) -> &'static str {
    match op {
        ObjectOp::Duplicate => "Duplicate object",
        ObjectOp::Delete => "Delete object",
        ObjectOp::ToFront | ObjectOp::ToBack => "Arrange object",
        ObjectOp::Align(_) => "Align objects",
        ObjectOp::Distribute(_) => "Distribute objects",
        ObjectOp::Group => "Group",
        ObjectOp::Ungroup => "Ungroup",
        ObjectOp::Lock => "Lock object",
        ObjectOp::Nudge(..) => "Nudge",
        ObjectOp::Position(..) => "Position object",
        ObjectOp::CenterOnPage => "Center on page",
        ObjectOp::EqualizeSizes => "Same size for all graphs",
        ObjectOp::AlignAxes(_) => "Align axes",
        ObjectOp::LineWidth(_) => "Line thickness",
        ObjectOp::FontSize(_) | ObjectOp::SetFontSize(_) => "Font size",
        ObjectOp::ToggleStyle(_) => "Text style",
        ObjectOp::TextColor(_) => "Text color",
        ObjectOp::TextAlign(_) => "Text alignment",
    }
}

/// Computes translation deltas `(target, dx, dy)` for alignment, distribution, nudging, and
/// layout centering/axis alignment. Returns `None` if a precondition failed (status already set).
fn compute_moves(
    app: &mut App,
    snap: &SheetSnapshot,
    targets: &[Target],
    op: ObjectOp,
) -> Option<Vec<(Target, f32, f32)>> {
    let mut moves = Vec::new();
    match op {
        ObjectOp::Align(kind) => {
            let boxes: Vec<(Target, (f32, f32, f32, f32))> =
                targets.iter().filter_map(|t| Some((*t, snap.box_of(*t)?))).collect();
            let reference = if boxes.len() == 1 {
                snap.page.map(|(w, h)| (0.0, 0.0, w, h))
            } else {
                Some(boxes.iter().fold(
                    (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
                    |b, (_, r)| (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
                ))
            };
            if let Some(r) = reference {
                for (t, b) in boxes {
                    let (dx, dy) = match kind {
                        AlignKind::Left => (r.0 - b.0, 0.0),
                        AlignKind::Right => (r.2 - b.2, 0.0),
                        AlignKind::Center => ((r.0 + r.2) / 2.0 - (b.0 + b.2) / 2.0, 0.0),
                        AlignKind::Top => (0.0, r.1 - b.1),
                        AlignKind::Bottom => (0.0, r.3 - b.3),
                        AlignKind::Middle => (0.0, (r.1 + r.3) / 2.0 - (b.1 + b.3) / 2.0),
                    };
                    moves.push((t, dx, dy));
                }
            }
        }
        ObjectOp::Distribute(horizontal) => {
            let mut boxes: Vec<(Target, (f32, f32, f32, f32))> =
                targets.iter().filter_map(|t| Some((*t, snap.box_of(*t)?))).collect();
            if boxes.len() < 3 {
                app.status("Select at least three objects to distribute them");
                return None;
            }
            let center = |b: &(f32, f32, f32, f32)| {
                if horizontal { (b.0 + b.2) / 2.0 } else { (b.1 + b.3) / 2.0 }
            };
            boxes.sort_by(|a, b| center(&a.1).total_cmp(&center(&b.1)));
            let (first, last) = (center(&boxes[0].1), center(&boxes[boxes.len() - 1].1));
            let step = (last - first) / (boxes.len() - 1) as f32;
            for (k, (t, b)) in boxes.iter().enumerate() {
                let d = first + step * k as f32 - center(b);
                moves.push(if horizontal { (*t, d, 0.0) } else { (*t, 0.0, d) });
            }
        }
        ObjectOp::Nudge(dx, dy) => moves.extend(targets.iter().map(|t| (*t, dx, dy))),
        ObjectOp::CenterOnPage => {
            let Some((pw, ph)) = snap.page else {
                app.status("Center on page applies to layouts");
                return None;
            };
            let chosen: Vec<Target> = if targets.is_empty() {
                (0..snap.items.len()).map(Target::Item).collect()
            } else {
                targets.to_vec()
            };
            let bb = chosen.iter().filter_map(|t| snap.box_of(*t)).fold(
                (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
                |b, r| (b.0.min(r.0), b.1.min(r.1), b.2.max(r.2), b.3.max(r.3)),
            );
            if bb.0.is_finite() {
                let (dx, dy) = (pw / 2.0 - (bb.0 + bb.2) / 2.0, ph / 2.0 - (bb.1 + bb.3) / 2.0);
                moves.extend(chosen.iter().map(|t| (*t, dx, dy)));
            }
        }
        ObjectOp::AlignAxes(x_axes) => {
            let sel: Vec<usize> = targets
                .iter()
                .filter_map(|t| if let Target::Item(i) = t { Some(*i) } else { None })
                .collect();
            let chosen: Vec<usize> =
                if sel.len() >= 2 { sel } else { (0..snap.items.len()).collect() };
            let areas: Vec<(usize, (f32, f32, f32, f32))> = chosen
                .iter()
                .filter_map(|&i| Some((i, plot_area_on_page(app, snap.items.get(i)?)?)))
                .collect();
            if let Some((_, r)) = areas.first().copied() {
                for (i, a) in areas {
                    // X axes: same bottom of the plotting areas; Y axes: same left edge.
                    let m = if x_axes {
                        (Target::Item(i), 0.0, (r.1 + r.3) - (a.1 + a.3))
                    } else {
                        (Target::Item(i), r.0 - a.0, 0.0)
                    };
                    moves.push(m);
                }
            }
        }
        _ => {}
    }
    Some(
        moves
            .into_iter()
            .filter(|(t, dx, dy)| !snap.is_locked(*t) && (*dx != 0.0 || *dy != 0.0))
            .collect(),
    )
}

/// Parameters passed to the transactional sheet-mutation helpers.
struct EditPlan<'a> {
    /// Pre-edit snapshot of the project (for bounding-box calculations).
    project: &'a Project,
    /// Operation to apply.
    op: ObjectOp,
    /// Selected annotation indices (in selection order).
    ann_indices: Vec<usize>,
    /// Selected layout item indices (in selection order).
    item_indices: Vec<usize>,
    /// Precomputed translations `(target, dx, dy)`.
    moves: Vec<(Target, f32, f32)>,
}

impl EditPlan<'_> {
    /// Applies the structural mutation and precomputed moves, returning whether any layout item moved.
    fn run(
        &self,
        list: &mut Vec<Annotation>,
        layout_items: Option<&mut Vec<variance_engine::core::layout::LayoutItem>>,
        new_sel: &mut Option<Vec<Tag>>,
    ) -> bool {
        let mut sorted = self.ann_indices.clone();
        sorted.sort_unstable();
        sorted.dedup();
        sorted.retain(|&i| i < list.len());
        match self.op {
            ObjectOp::Duplicate => {
                *new_sel = Some(self.duplicate(list, &sorted, layout_items));
            }
            ObjectOp::Delete => {
                self.delete(list, &sorted, layout_items);
                *new_sel = Some(Vec::new());
            }
            ObjectOp::ToFront | ObjectOp::ToBack => {
                *new_sel = Some(self.reorder(list, &sorted, layout_items));
            }
            ObjectOp::Group => {
                if sorted.len() >= 2 {
                    let members: Vec<Annotation> =
                        sorted.iter().map(|&i| list[i].clone()).collect();
                    let at = *sorted.last().unwrap_or(&0) + 1 - sorted.len();
                    for &i in sorted.iter().rev() {
                        list.remove(i);
                    }
                    list.insert(at, Annotation::Group { items: members, locked: false });
                    *new_sel = Some(vec![Tag::Annotation(at)]);
                }
            }
            ObjectOp::Ungroup => {
                let mut tags = Vec::new();
                for &i in sorted.iter().rev() {
                    if let Annotation::Group { items, .. } = list[i].clone() {
                        list.remove(i);
                        for (k, a) in items.into_iter().enumerate() {
                            list.insert(i + k, a);
                            tags.push(Tag::Annotation(i + k));
                        }
                    }
                }
                *new_sel = Some(tags);
            }
            ObjectOp::Lock => {
                for &i in &sorted {
                    list[i] = match list[i].clone() {
                        Annotation::Group { items, locked: true } if items.len() == 1 => {
                            items.into_iter().next().expect("one member")
                        }
                        Annotation::Group { items, locked } => {
                            Annotation::Group { items, locked: !locked }
                        }
                        a => Annotation::Group { items: vec![a], locked: true },
                    };
                }
            }
            ObjectOp::Position(x, y, w, h) => {
                self.position(list, layout_items, (x, y, w, h));
            }
            ObjectOp::EqualizeSizes => {
                if let Some(items) = layout_items {
                    self.equalize_sizes(items);
                }
            }
            ObjectOp::LineWidth(width) => {
                for &i in &sorted {
                    set_line_width(&mut list[i], width);
                }
            }
            ObjectOp::FontSize(delta) => {
                for &i in &sorted {
                    change_font(&mut list[i], delta);
                }
            }
            ObjectOp::ToggleStyle(style) => {
                for &i in &sorted {
                    toggle_style(&mut list[i], style);
                }
            }
            ObjectOp::SetFontSize(_) | ObjectOp::TextColor(_) | ObjectOp::TextAlign(_) => {
                for &i in &sorted {
                    set_text(&mut list[i], &self.op);
                }
            }
            _ => {}
        }
        // Moves (align, distribute, nudge, center, axes).
        let mut any_item = false;
        for (t, dx, dy) in &self.moves {
            match t {
                Target::Annotation(i) => {
                    if let Some(a) = list.get_mut(*i) {
                        a.translate(*dx, *dy);
                    }
                }
                Target::Item(_) => any_item = true,
            }
        }
        any_item
    }

    /// Duplicates selected annotations and layout items, offsetting each copy by `(10, 10)`.
    fn duplicate(
        &self,
        list: &mut Vec<Annotation>,
        sorted: &[usize],
        layout_items: Option<&mut Vec<variance_engine::core::layout::LayoutItem>>,
    ) -> Vec<Tag> {
        let mut tags = Vec::new();
        for &i in sorted {
            let mut a = list[i].clone();
            a.translate(10.0, 10.0);
            list.push(a);
            tags.push(Tag::Annotation(list.len() - 1));
        }
        // Graphs placed on a layout are duplicated too (the same graph, placed again).
        if let Some(items) = layout_items {
            let mut idx = self.item_indices.clone();
            idx.sort_unstable();
            idx.dedup();
            let n = items.len();
            for i in idx.into_iter().filter(|&i| i < n) {
                let mut it = items[i].clone();
                it.x += 10.0;
                it.y += 10.0;
                items.push(it);
                tags.push(Tag::LayoutItem(items.len() - 1));
            }
        }
        tags
    }

    /// Deletes selected annotations and layout items in reverse index order.
    fn delete(
        &self,
        list: &mut Vec<Annotation>,
        sorted: &[usize],
        layout_items: Option<&mut Vec<variance_engine::core::layout::LayoutItem>>,
    ) {
        for &i in sorted.iter().rev() {
            list.remove(i);
        }
        if let Some(items) = layout_items {
            let mut idx = self.item_indices.clone();
            idx.sort_unstable();
            idx.dedup();
            for &i in idx.iter().rev() {
                if i < items.len() {
                    items.remove(i);
                }
            }
        }
    }

    /// Moves selected annotations and layout items to the front or back of their draw list.
    fn reorder(
        &self,
        list: &mut Vec<Annotation>,
        sorted: &[usize],
        layout_items: Option<&mut Vec<variance_engine::core::layout::LayoutItem>>,
    ) -> Vec<Tag> {
        let to_front = self.op == ObjectOp::ToFront;
        let moved: Vec<Annotation> = sorted.iter().map(|&i| list[i].clone()).collect();
        for &i in sorted.iter().rev() {
            list.remove(i);
        }
        let n = moved.len();
        let mut tags: Vec<Tag> = if to_front {
            let start = list.len();
            list.extend(moved);
            (start..start + n).map(Tag::Annotation).collect()
        } else {
            for (k, a) in moved.into_iter().enumerate() {
                list.insert(k, a);
            }
            (0..n).map(Tag::Annotation).collect()
        };
        // Graphs of a layout are drawn in their order: last is in front.
        if let Some(items) = layout_items {
            let mut idx = self.item_indices.clone();
            idx.sort_unstable();
            idx.dedup();
            idx.retain(|&i| i < items.len());
            let moved: Vec<_> = idx.iter().map(|&i| items[i].clone()).collect();
            for &i in idx.iter().rev() {
                items.remove(i);
            }
            let m = moved.len();
            if to_front {
                let start = items.len();
                items.extend(moved);
                tags.extend((start..start + m).map(Tag::LayoutItem));
            } else {
                for (k, it) in moved.into_iter().enumerate() {
                    items.insert(k, it);
                }
                tags.extend((0..m).map(Tag::LayoutItem));
            }
        }
        tags
    }

    /// Applies exact `(x, y, width, height)` positioning to the primary selected object.
    fn position(
        &self,
        list: &mut [Annotation],
        layout_items: Option<&mut Vec<variance_engine::core::layout::LayoutItem>>,
        (x, y, w, h): (f32, f32, f32, f32),
    ) {
        if let Some(&i) = self.ann_indices.first().filter(|&&i| i < list.len()) {
            let (bx, by, _, _) = bounds(self.project, &list[i]);
            list[i].translate(x - bx, y - by);
            match &mut list[i] {
                Annotation::Rect { w: aw, h: ah, .. }
                | Annotation::Ellipse { w: aw, h: ah, .. }
                | Annotation::Image { w: aw, h: ah, .. } => {
                    *aw = w.max(1.0);
                    *ah = h.max(1.0);
                }
                Annotation::Line { x2, y2, x1, y1, .. } => {
                    *x2 = *x1 + w;
                    *y2 = *y1 + h;
                }
                _ => {}
            }
        } else if let (Some(&i), Some(items)) = (self.item_indices.first(), layout_items)
            && let Some(it) = items.get_mut(i)
        {
            it.x = x;
            it.y = y;
            it.w = w.max(10.0);
            it.h = h.max(10.0);
        }
    }

    /// Resizes all selected (or all) layout items to match the first item's width and height.
    fn equalize_sizes(&self, items: &mut [variance_engine::core::layout::LayoutItem]) {
        let chosen: Vec<usize> = if self.item_indices.len() >= 2 {
            self.item_indices.clone()
        } else {
            (0..items.len()).collect()
        };
        if let Some(&first) = chosen.first()
            && let Some((w, h)) = items.get(first).map(|it| (it.w, it.h))
        {
            for &i in &chosen {
                if let Some(it) = items.get_mut(i) {
                    it.w = w;
                    it.h = h;
                }
            }
        }
    }
}

/// Applies an operation to the selection of the current graph or layout.
pub fn apply(app: &mut App, op: ObjectOp) {
    let Some((id, kind)) =
        app.current().filter(|(_, k)| matches!(k, SheetKind::Graph | SheetKind::Layout))
    else {
        return;
    };
    let targets: Vec<Target> = selection(app)
        .iter()
        .filter_map(|t| match t {
            Tag::Annotation(i) => Some(Target::Annotation(*i)),
            Tag::LayoutItem(i) if kind == SheetKind::Layout => Some(Target::Item(*i)),
            _ => None,
        })
        .collect();
    let needs_selection =
        !matches!(op, ObjectOp::EqualizeSizes | ObjectOp::AlignAxes(_) | ObjectOp::CenterOnPage);
    if targets.is_empty() && needs_selection {
        app.status("Select one or more objects first (click; Shift+click adds to the selection)");
        return;
    }
    let Some(snap) = SheetSnapshot::capture(app, id) else { return };
    let Some(moves) = compute_moves(app, &snap, &targets, op) else { return };
    let label = op_label(&op);
    let plan = EditPlan {
        project: &snap.project,
        op,
        ann_indices: targets
            .iter()
            .filter_map(|t| if let Target::Annotation(i) = t { Some(*i) } else { None })
            .collect(),
        item_indices: targets
            .iter()
            .filter_map(|t| if let Target::Item(i) = t { Some(*i) } else { None })
            .collect(),
        moves,
    };
    let mut new_selection: Option<Vec<Tag>> = None;
    let r = if kind == SheetKind::Graph {
        app.session.edit_graph(id, label, |g| {
            plan.run(&mut g.annotations, None, &mut new_selection);
        })
    } else {
        app.session.edit_layout(id, label, |l| {
            if plan.run(&mut l.annotations, Some(&mut l.items), &mut new_selection) {
                for (t, dx, dy) in &plan.moves {
                    if let Target::Item(i) = t
                        && let Some(it) = l.items.get_mut(*i)
                    {
                        it.x += dx;
                        it.y += dy;
                    }
                }
            }
        })
    };
    if let Err(e) = r {
        app.status(e.to_string());
    }
    if let Some(tags) = new_selection {
        set_selection(app, tags);
    }
}

/// Sets line thickness or toggles box/grid borders recursively on `a`.
fn set_line_width(a: &mut Annotation, width: f32) {
    match a {
        Annotation::Line { width: w, .. } => *w = width.max(0.0),
        Annotation::Text { boxed, .. } => *boxed = width > 0.0,
        Annotation::Image { border, .. } | Annotation::Table { grid: border, .. } => {
            *border = width > 0.0;
        }
        Annotation::Group { items, .. } => items.iter_mut().for_each(|i| set_line_width(i, width)),
        _ => {}
    }
}

/// Adjusts text or table font size by `delta` points recursively on `a`.
fn change_font(a: &mut Annotation, delta: f32) {
    match a {
        Annotation::Text { size, .. } | Annotation::Table { size, .. } => {
            *size = (*size + delta).clamp(4.0, 144.0);
        }
        Annotation::Group { items, .. } => items.iter_mut().for_each(|i| change_font(i, delta)),
        _ => {}
    }
}

/// Size, color or justification of a text object (and of the texts of a group).
fn set_text(a: &mut Annotation, op: &ObjectOp) {
    match a {
        Annotation::Text { size, color, align, .. } => match op {
            ObjectOp::SetFontSize(s) => *size = s.clamp(4.0, 144.0),
            ObjectOp::TextColor(c) => *color = *c,
            ObjectOp::TextAlign(t) => *align = *t,
            _ => {}
        },
        Annotation::Table { size, .. } => {
            if let ObjectOp::SetFontSize(s) = op {
                *size = s.clamp(4.0, 144.0);
            }
        }
        Annotation::Group { items, .. } => items.iter_mut().for_each(|i| set_text(i, op)),
        _ => {}
    }
}

/// Toggles bold, italic, or underline flags recursively on text annotations in `a`.
fn toggle_style(a: &mut Annotation, style: TextStyle) {
    match a {
        Annotation::Text { bold, italic, underline, .. } => match style {
            TextStyle::Bold => *bold = !*bold,
            TextStyle::Italic => *italic = !*italic,
            TextStyle::Underline => *underline = !*underline,
        },
        Annotation::Group { items, .. } => items.iter_mut().for_each(|i| toggle_style(i, style)),
        _ => {}
    }
}

/// Selects every object of the current graph or layout.
pub fn select_all(app: &mut App) {
    let Some((id, _)) = app.current() else { return };
    let tags: Vec<Tag> = match app.session.project.sheet(id).map(|s| &s.content) {
        Some(variance_engine::core::SheetContent::Graph(g)) => {
            (0..g.annotations.len()).map(Tag::Annotation).collect()
        }
        Some(variance_engine::core::SheetContent::Layout(l)) => (0..l.items.len())
            .map(Tag::LayoutItem)
            .chain((0..l.annotations.len()).map(Tag::Annotation))
            .collect(),
        _ => Vec::new(),
    };
    set_selection(app, tags);
}

/// Copies the selected objects to the clipboard of the application.
pub fn copy_objects(app: &mut App) -> usize {
    let Some((id, _)) = app.current() else { return 0 };
    let list = match app.session.project.sheet(id).map(|s| &s.content) {
        Some(variance_engine::core::SheetContent::Graph(g)) => g.annotations.clone(),
        Some(variance_engine::core::SheetContent::Layout(l)) => l.annotations.clone(),
        _ => return 0,
    };
    let copied: Vec<Annotation> = selection(app)
        .into_iter()
        .filter_map(|t| if let Tag::Annotation(i) = t { list.get(i).cloned() } else { None })
        .collect();
    let n = copied.len();
    if n > 0 {
        app.ui.object_clipboard = copied;
    }
    n
}

/// Pastes copied objects on the current graph or layout.
pub fn paste_objects(app: &mut App, sheet: SheetId) -> bool {
    if app.ui.object_clipboard.is_empty() {
        return false;
    }
    let mut objects = app.ui.object_clipboard.clone();
    for a in &mut objects {
        a.translate(10.0, 10.0);
    }
    let kind = app.session.project.sheet(sheet).map(variance_engine::core::Sheet::kind);
    let n = objects.len();
    let r = match kind {
        Some(SheetKind::Graph) => {
            app.session.edit_graph(sheet, "Paste objects", |g| g.annotations.extend(objects))
        }
        Some(SheetKind::Layout) => {
            app.session.edit_layout(sheet, "Paste objects", |l| l.annotations.extend(objects))
        }
        _ => return false,
    };
    if r.is_ok() {
        let len = match app.session.project.sheet(sheet).map(|s| &s.content) {
            Some(variance_engine::core::SheetContent::Graph(g)) => g.annotations.len(),
            Some(variance_engine::core::SheetContent::Layout(l)) => l.annotations.len(),
            _ => 0,
        };
        set_selection(app, (len - n..len).map(Tag::Annotation).collect());
    }
    r.is_ok()
}
