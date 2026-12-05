//! Backend-independent display lists. Coordinates are in points (1/72 inch) with the
//! origin at the top-left corner and Y growing downwards.

use std::sync::Arc;
use variance_core::style::Color;

/// Line style.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// Color.
    pub color: Color,
    /// Width in points.
    pub width: f32,
    /// Dash pattern in points (empty = solid).
    pub dash: Vec<f32>,
}

impl Stroke {
    /// Solid stroke.
    pub fn solid(color: Color, width: f32) -> Self {
        Self { color, width, dash: Vec::new() }
    }

    /// Stroke with a dash style (pattern scaled by the width).
    pub fn dashed(color: Color, width: f32, dash: variance_core::style::LineDash) -> Self {
        let w = width.max(0.5);
        Self { color, width, dash: dash.pattern().iter().map(|d| d * w).collect() }
    }
}

/// Font description.
#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    /// Family name.
    pub family: String,
    /// Size in points.
    pub size: f32,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
}

impl Font {
    /// Regular font.
    pub fn new(family: &str, size: f32) -> Self {
        Self { family: family.to_string(), size, bold: false, italic: false }
    }

    /// Bold variant.
    #[must_use]
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

/// Horizontal alignment of text relative to its anchor point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HAlign {
    /// Anchor at the left edge.
    Left,
    /// Anchor at the center.
    Center,
    /// Anchor at the right edge.
    Right,
}

/// Vertical alignment of text relative to its anchor point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    /// Anchor at the top.
    Top,
    /// Anchor at the middle.
    Middle,
    /// Anchor at the baseline.
    Baseline,
    /// Anchor at the bottom.
    Bottom,
}

/// What a primitive belongs to (used for hit testing and selection in the editor).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tag {
    /// Not selectable.
    #[default]
    None,
    /// Graph title.
    Title,
    /// X axis (line, ticks, labels, title).
    XAxis,
    /// Left Y axis.
    YAxis,
    /// Right Y axis.
    Y2Axis,
    /// Title of an axis: 0 = X axis, 1 = left Y axis, 2 = right Y axis (axes of the
    /// specification, whatever the orientation of the graph).
    AxisTitle(u8),
    /// Plotted data set (index in the graph's data set list).
    DataSet(usize),
    /// Curve from an analysis.
    Curve(usize),
    /// Legend.
    Legend,
    /// Entry of the legend for a data set (index in the graph's data set list): part of
    /// the legend object, which moves as a whole.
    LegendEntry(usize),
    /// Annotation (index in the graph or layout annotation list).
    Annotation(usize),
    /// Pairwise significance bracket comparing datasets `(a, b)`.
    PairwiseBracket(usize, usize),
    /// Graph placed on a layout (item index).
    LayoutItem(usize),
    /// Plotting area background.
    PlotArea,
}

/// A drawing primitive.
#[derive(Debug, Clone, PartialEq)]
pub enum Prim {
    /// Open polyline.
    Line {
        /// Points.
        points: Vec<(f32, f32)>,
        /// Stroke.
        stroke: Stroke,
    },
    /// Closed polygon.
    Polygon {
        /// Points.
        points: Vec<(f32, f32)>,
        /// Fill.
        fill: Option<Color>,
        /// Outline.
        stroke: Option<Stroke>,
    },
    /// Rectangle.
    Rect {
        /// Left.
        x: f32,
        /// Top.
        y: f32,
        /// Width.
        w: f32,
        /// Height.
        h: f32,
        /// Fill.
        fill: Option<Color>,
        /// Outline.
        stroke: Option<Stroke>,
    },
    /// Circle.
    Circle {
        /// Center.
        cx: f32,
        /// Center.
        cy: f32,
        /// Radius.
        r: f32,
        /// Fill.
        fill: Option<Color>,
        /// Outline.
        stroke: Option<Stroke>,
    },
    /// Single-line text.
    Text {
        /// Anchor point.
        x: f32,
        /// Anchor point.
        y: f32,
        /// Content.
        text: String,
        /// Font.
        font: Font,
        /// Color.
        color: Color,
        /// Horizontal alignment.
        halign: HAlign,
        /// Vertical alignment.
        valign: VAlign,
        /// Rotation in degrees (counter-clockwise).
        angle: f32,
    },
    /// Picture (PNG or JPEG bytes) stretched over a rectangle.
    Image {
        /// Left.
        x: f32,
        /// Top.
        y: f32,
        /// Width.
        w: f32,
        /// Height.
        h: f32,
        /// Encoded picture (shared: display lists are cloned often).
        data: Arc<Vec<u8>>,
    },
}

/// A tagged primitive.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// Primitive.
    pub prim: Prim,
    /// Owner.
    pub tag: Tag,
}

/// A complete drawing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DisplayList {
    /// Width in points.
    pub width: f32,
    /// Height in points.
    pub height: f32,
    /// Background (`None` = transparent).
    pub background: Option<Color>,
    /// Items in painting order.
    pub items: Vec<Item>,
}

impl DisplayList {
    /// New empty drawing.
    pub fn new(width: f32, height: f32, background: Option<Color>) -> Self {
        Self { width, height, background, items: Vec::new() }
    }

    /// Adds a primitive.
    pub fn push(&mut self, prim: Prim, tag: Tag) {
        self.items.push(Item { prim, tag });
    }

    /// Adds a line segment.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), stroke: Stroke, tag: Tag) {
        self.push(Prim::Line { points: vec![a, b], stroke }, tag);
    }

    /// Adds a polyline.
    pub fn polyline(&mut self, points: Vec<(f32, f32)>, stroke: Stroke, tag: Tag) {
        if points.len() >= 2 {
            self.push(Prim::Line { points, stroke }, tag);
        }
    }

    /// Adds a rectangle (normalising negative sizes).
    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a rectangle primitive: position, size, fill and outline, and its tag"
    )]
    pub fn rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill: Option<Color>,
        stroke: Option<Stroke>,
        tag: Tag,
    ) {
        let (x, w) = if w < 0.0 { (x + w, -w) } else { (x, w) };
        let (y, h) = if h < 0.0 { (y + h, -h) } else { (y, h) };
        self.push(Prim::Rect { x, y, w, h, fill, stroke }, tag);
    }

    /// Adds a text.
    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a text primitive: position, string, font, color, alignments and angle, and its tag"
    )]
    pub fn text(
        &mut self,
        x: f32,
        y: f32,
        text: impl Into<String>,
        font: Font,
        color: Color,
        halign: HAlign,
        valign: VAlign,
        angle: f32,
        tag: Tag,
    ) {
        let text = text.into();
        if !text.is_empty() {
            self.push(Prim::Text { x, y, text, font, color, halign, valign, angle }, tag);
        }
    }

    /// Adds a picture.
    pub fn image(&mut self, x: f32, y: f32, w: f32, h: f32, data: Arc<Vec<u8>>, tag: Tag) {
        if w > 0.0 && h > 0.0 && !data.is_empty() {
            self.push(Prim::Image { x, y, w, h, data }, tag);
        }
    }

    /// Appends another list translated by `(dx, dy)` and scaled by `s`, re-tagging its
    /// items with `tag` when given.
    pub fn append_transformed(
        &mut self,
        other: &DisplayList,
        dx: f32,
        dy: f32,
        s: f32,
        tag: Option<Tag>,
    ) {
        self.append_rotated(other, dx, dy, s, 0, tag);
    }

    /// Appends another list turned by `turns` quarter turns counter-clockwise, scaled by `s`,
    /// its top-left corner (after the turn) at (`dx`, `dy`). Texts turn with it; pictures
    /// move with it but keep their orientation.
    pub fn append_rotated(
        &mut self,
        other: &DisplayList,
        dx: f32,
        dy: f32,
        s: f32,
        turns: u8,
        tag: Option<Tag>,
    ) {
        let (gw, gh) = (other.width, other.height);
        let turn = |(x, y): (f32, f32)| match turns % 4 {
            1 => (y, gw - x),
            2 => (gw - x, gh - y),
            3 => (gh - y, x),
            _ => (x, y),
        };
        let tp = |p: (f32, f32)| {
            let (x, y) = turn(p);
            (dx + x * s, dy + y * s)
        };
        // An axis-aligned rectangle stays one after a quarter turn.
        let rect = |x: f32, y: f32, w: f32, h: f32| {
            let (ax, ay) = tp((x, y));
            let (bx, by) = tp((x + w, y + h));
            (ax.min(bx), ay.min(by), (bx - ax).abs(), (by - ay).abs())
        };
        let added_angle = 90.0 * f32::from(turns % 4);
        for it in &other.items {
            let sc = |st: &Stroke| Stroke {
                color: st.color,
                width: st.width * s,
                dash: st.dash.iter().map(|d| d * s).collect(),
            };
            let prim = match &it.prim {
                Prim::Line { points, stroke } => Prim::Line {
                    points: points.iter().copied().map(tp).collect(),
                    stroke: sc(stroke),
                },
                Prim::Polygon { points, fill, stroke } => Prim::Polygon {
                    points: points.iter().copied().map(tp).collect(),
                    fill: *fill,
                    stroke: stroke.as_ref().map(sc),
                },
                Prim::Rect { x, y, w, h, fill, stroke } => {
                    let (nx, ny, nw, nh) = rect(*x, *y, *w, *h);
                    Prim::Rect {
                        x: nx,
                        y: ny,
                        w: nw,
                        h: nh,
                        fill: *fill,
                        stroke: stroke.as_ref().map(sc),
                    }
                }
                Prim::Circle { cx, cy, r, fill, stroke } => {
                    let (nx, ny) = tp((*cx, *cy));
                    Prim::Circle {
                        cx: nx,
                        cy: ny,
                        r: r * s,
                        fill: *fill,
                        stroke: stroke.as_ref().map(sc),
                    }
                }
                Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                    let (nx, ny) = tp((*x, *y));
                    Prim::Text {
                        x: nx,
                        y: ny,
                        text: text.clone(),
                        font: Font { size: font.size * s, ..font.clone() },
                        color: *color,
                        halign: *halign,
                        valign: *valign,
                        angle: angle + added_angle,
                    }
                }
                Prim::Image { x, y, w, h, data } => {
                    let (nx, ny, nw, nh) = rect(*x, *y, *w, *h);
                    Prim::Image { x: nx, y: ny, w: nw, h: nh, data: data.clone() }
                }
            };
            self.items.push(Item { prim, tag: tag.unwrap_or(it.tag) });
        }
    }

    /// Returns a cropped view of this display list removing fractional margins
    /// `[left, top, right, bottom]` (each clamped to `0.0..=0.45`).
    #[must_use]
    pub fn crop(&self, crop: [f32; 4]) -> DisplayList {
        let l = crop[0].clamp(0.0, 0.45);
        let t = crop[1].clamp(0.0, 0.45);
        let r = crop[2].clamp(0.0, 0.45);
        let b = crop[3].clamp(0.0, 0.45);
        if l == 0.0 && t == 0.0 && r == 0.0 && b == 0.0 {
            return self.clone();
        }
        let x0 = self.width * l;
        let y0 = self.height * t;
        let cw = (self.width * (1.0 - l - r)).max(1.0);
        let ch = (self.height * (1.0 - t - b)).max(1.0);
        let mut out = DisplayList::new(cw, ch, self.background);
        for it in &self.items {
            if let Some(prim) = crop_prim(&it.prim, x0, y0, cw, ch) {
                out.items.push(Item { prim, tag: it.tag });
            }
        }
        out
    }

    /// Appends another list rotated counter-clockwise by an arbitrary angle `angle_deg` around
    /// its center, scaled by `s`, and placed with its center at `center`.
    pub fn append_angle(
        &mut self,
        other: &DisplayList,
        center: (f32, f32),
        s: f32,
        angle_deg: f32,
        tag: Option<Tag>,
    ) {
        let (ox, oy) = (other.width / 2.0, other.height / 2.0);
        let (sin, cos) = angle_deg.to_radians().sin_cos();
        let tp = |(x, y): (f32, f32)| {
            let (dx, dy) = ((x - ox) * s, (y - oy) * s);
            (center.0 + dx * cos + dy * sin, center.1 - dx * sin + dy * cos)
        };
        let sc = |st: &Stroke| Stroke {
            color: st.color,
            width: st.width * s,
            dash: st.dash.iter().map(|d| d * s).collect(),
        };
        for it in &other.items {
            let prim = match &it.prim {
                Prim::Line { points, stroke } => Prim::Line {
                    points: points.iter().copied().map(tp).collect(),
                    stroke: sc(stroke),
                },
                Prim::Polygon { points, fill, stroke } => Prim::Polygon {
                    points: points.iter().copied().map(tp).collect(),
                    fill: *fill,
                    stroke: stroke.as_ref().map(sc),
                },
                Prim::Rect { x, y, w, h, fill, stroke } => Prim::Polygon {
                    points: vec![
                        tp((*x, *y)),
                        tp((*x + *w, *y)),
                        tp((*x + *w, *y + *h)),
                        tp((*x, *y + *h)),
                    ],
                    fill: *fill,
                    stroke: stroke.as_ref().map(sc),
                },
                Prim::Circle { cx, cy, r, fill, stroke } => {
                    let (nx, ny) = tp((*cx, *cy));
                    Prim::Circle {
                        cx: nx,
                        cy: ny,
                        r: r * s,
                        fill: *fill,
                        stroke: stroke.as_ref().map(sc),
                    }
                }
                Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                    let (nx, ny) = tp((*x, *y));
                    Prim::Text {
                        x: nx,
                        y: ny,
                        text: text.clone(),
                        font: Font { size: font.size * s, ..font.clone() },
                        color: *color,
                        halign: *halign,
                        valign: *valign,
                        angle: angle + angle_deg,
                    }
                }
                Prim::Image { x, y, w, h, data } => {
                    let (cx, cy) = tp((*x + *w / 2.0, *y + *h / 2.0));
                    let (nw, nh) = (*w * s, *h * s);
                    Prim::Image {
                        x: cx - nw / 2.0,
                        y: cy - nh / 2.0,
                        w: nw,
                        h: nh,
                        data: data.clone(),
                    }
                }
            };
            self.items.push(Item { prim, tag: tag.unwrap_or(it.tag) });
        }
    }

    /// Tight visual bounding box `(min_x, min_y, max_x, max_y)` of all visible primitives.
    ///
    /// Invisible hit-test placeholders (zero-alpha fill with no stroke) are skipped so
    /// thumbnails and preview cards can center the actual artwork cleanly.
    pub fn content_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let mut x0 = f32::INFINITY;
        let mut y0 = f32::INFINITY;
        let mut x1 = f32::NEG_INFINITY;
        let mut y1 = f32::NEG_INFINITY;
        let mut include = |ax: f32, ay: f32, bx: f32, by: f32| {
            if ax.is_finite() && ay.is_finite() && bx.is_finite() && by.is_finite() {
                x0 = x0.min(ax);
                y0 = y0.min(ay);
                x1 = x1.max(bx);
                y1 = y1.max(by);
            }
        };
        let stroke_pad =
            |s: Option<&Stroke>| s.filter(|s| s.color.a > 0).map_or(0.0, |s| s.width * 0.5);
        for it in &self.items {
            match &it.prim {
                Prim::Line { points, stroke } if stroke.color.a > 0 => {
                    let pad = stroke.width * 0.5;
                    for &(px, py) in points {
                        include(px - pad, py - pad, px + pad, py + pad);
                    }
                }
                Prim::Polygon { points, fill, stroke } => {
                    let visible = fill.is_some_and(|c| c.a > 0)
                        || stroke.as_ref().is_some_and(|s| s.color.a > 0);
                    if visible {
                        let pad = stroke_pad(stroke.as_ref());
                        for &(px, py) in points {
                            include(px - pad, py - pad, px + pad, py + pad);
                        }
                    }
                }
                Prim::Rect { x, y, w, h, fill, stroke } => {
                    let visible = fill.is_some_and(|c| c.a > 0)
                        || stroke.as_ref().is_some_and(|s| s.color.a > 0);
                    if visible {
                        let pad = stroke_pad(stroke.as_ref());
                        include(*x - pad, *y - pad, *x + *w + pad, *y + *h + pad);
                    }
                }
                Prim::Circle { cx, cy, r, fill, stroke } => {
                    let visible = fill.is_some_and(|c| c.a > 0)
                        || stroke.as_ref().is_some_and(|s| s.color.a > 0);
                    if visible {
                        let pad = *r + stroke_pad(stroke.as_ref());
                        include(*cx - pad, *cy - pad, *cx + pad, *cy + pad);
                    }
                }
                Prim::Text { x, y, text, font, color, halign, valign, angle } if color.a > 0 => {
                    let (ax, ay, bx, by) =
                        crate::metrics::text_bounds(*x, *y, text, font, *halign, *valign, *angle);
                    include(ax, ay, bx, by);
                }
                Prim::Image { x, y, w, h, .. } => include(*x, *y, *x + *w, *y + *h),
                _ => {}
            }
        }
        (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
    }

    /// Topmost tag at a point (simple bounding-box hit test, tolerance in points).
    pub fn hit_test(&self, px: f32, py: f32, tol: f32) -> Tag {
        for it in self.items.iter().rev() {
            if it.tag == Tag::None {
                continue;
            }
            let hit = match &it.prim {
                Prim::Rect { x, y, w, h, .. } | Prim::Image { x, y, w, h, .. } => {
                    px >= x - tol && px <= x + w + tol && py >= y - tol && py <= y + h + tol
                }
                Prim::Circle { cx, cy, r, .. } => (px - cx).hypot(py - cy) <= r + tol,
                Prim::Line { points, stroke } => {
                    points.windows(2).any(|s| seg_dist(px, py, s[0], s[1]) <= tol + stroke.width)
                }
                Prim::Polygon { points, .. } => point_in_polygon(px, py, points),
                Prim::Text { x, y, text, font, halign, valign, angle, .. } => {
                    let (x0, y0, x1, y1) =
                        crate::metrics::text_bounds(*x, *y, text, font, *halign, *valign, *angle);
                    px >= x0 - tol && px <= x1 + tol && py >= y0 - tol && py <= y1 + tol
                }
            };
            if hit {
                return it.tag;
            }
        }
        Tag::None
    }
}

/// Distance from the point (`px`, `py`) to the segment from `a` to `b`.
fn seg_dist(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t =
        if len2 > 0.0 { (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    (px - (a.0 + t * dx)).hypot(py - (a.1 + t * dy))
}

/// Whether the point (`px`, `py`) is inside the polygon `pts` (even-odd rule).
fn point_in_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Shifts a primitive by `(-x0, -y0)` and keeps only primitives intersecting `[0, cw] × [0, ch]`.
fn crop_prim(prim: &Prim, x0: f32, y0: f32, cw: f32, ch: f32) -> Option<Prim> {
    let in_box =
        |ax: f32, ay: f32, bx: f32, by: f32| bx >= 0.0 && ax <= cw && by >= 0.0 && ay <= ch;
    match prim {
        Prim::Line { points, stroke } => {
            let shifted: Vec<(f32, f32)> = points.iter().map(|(x, y)| (x - x0, y - y0)).collect();
            let (min_x, max_x) = shifted
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), (x, _)| (a.min(*x), b.max(*x)));
            let (min_y, max_y) = shifted
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), (_, y)| (a.min(*y), b.max(*y)));
            in_box(min_x, min_y, max_x, max_y).then(|| Prim::Line {
                points: shifted
                    .into_iter()
                    .map(|(x, y)| (x.clamp(0.0, cw), y.clamp(0.0, ch)))
                    .collect(),
                stroke: stroke.clone(),
            })
        }
        Prim::Polygon { points, fill, stroke } => {
            let shifted: Vec<(f32, f32)> = points.iter().map(|(x, y)| (x - x0, y - y0)).collect();
            let (min_x, max_x) = shifted
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), (x, _)| (a.min(*x), b.max(*x)));
            let (min_y, max_y) = shifted
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), (_, y)| (a.min(*y), b.max(*y)));
            in_box(min_x, min_y, max_x, max_y).then(|| Prim::Polygon {
                points: shifted
                    .into_iter()
                    .map(|(x, y)| (x.clamp(0.0, cw), y.clamp(0.0, ch)))
                    .collect(),
                fill: *fill,
                stroke: stroke.clone(),
            })
        }
        Prim::Rect { x, y, w, h, fill, stroke } => {
            let (ax, ay) = ((x - x0).max(0.0), (y - y0).max(0.0));
            let (bx, by) = ((x + w - x0).min(cw), (y + h - y0).min(ch));
            (bx > ax && by > ay).then(|| Prim::Rect {
                x: ax,
                y: ay,
                w: bx - ax,
                h: by - ay,
                fill: *fill,
                stroke: stroke.clone(),
            })
        }
        Prim::Circle { cx, cy, r, fill, stroke } => {
            let (nx, ny) = (cx - x0, cy - y0);
            in_box(nx - r, ny - r, nx + r, ny + r).then(|| Prim::Circle {
                cx: nx,
                cy: ny,
                r: *r,
                fill: *fill,
                stroke: stroke.clone(),
            })
        }
        Prim::Text { x, y, text, font, color, halign, valign, angle } => {
            let (nx, ny) = (x - x0, y - y0);
            in_box(nx, ny, nx, ny).then(|| Prim::Text {
                x: nx,
                y: ny,
                text: text.clone(),
                font: font.clone(),
                color: *color,
                halign: *halign,
                valign: *valign,
                angle: *angle,
            })
        }
        Prim::Image { x, y, w, h, data } => {
            let (nx, ny) = (x - x0, y - y0);
            in_box(nx, ny, nx + w, ny + h).then(|| Prim::Image {
                x: nx,
                y: ny,
                w: *w,
                h: *h,
                data: data.clone(),
            })
        }
    }
}
