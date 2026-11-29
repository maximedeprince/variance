//! Painting of display lists with egui.

use eframe::egui::{
    self, Align2, Color32, FontId, Pos2, Shape, Stroke as EStroke, StrokeKind, epaint,
};
use variance_engine::core::style::Color;
use variance_engine::render::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};

/// Converts a model color.
pub fn c32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Converts an egui color back to a model color.
pub fn from_c32(c: Color32) -> Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    Color::rgba(r, g, b, a)
}

/// Converts a render-layer [`Stroke`] into an `egui::Stroke` scaled by `zoom`.
fn stroke(s: &Stroke, zoom: f32) -> EStroke {
    EStroke::new((s.width * zoom).max(0.5), c32(s.color))
}

/// Returns whether a simple polygon's vertices turn consistently in one direction (convex).
fn is_convex(pts: &[Pos2]) -> bool {
    let n = pts.len();
    if n < 4 {
        return true;
    }
    let mut sign = 0.0f32;
    for i in 0..n {
        let (a, b, c) = (pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        let cross = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
        if cross.abs() > 1e-6 {
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross.signum() != sign {
                return false;
            }
        }
    }
    true
}

/// Ear-clipping triangulation of a simple polygon.
fn triangulate(pts: &[Pos2]) -> Vec<[usize; 3]> {
    let n = pts.len();
    let mut idx: Vec<usize> = (0..n).collect();
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    if area < 0.0 {
        idx.reverse();
    }
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if cross <= 0.0 {
                continue;
            }
            let inside = idx.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let p = pts[j];
                let d1 = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                let d2 = (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x);
                let d3 = (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x);
                d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0
            });
            if !inside {
                tris.push([ia, ib, ic]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    }
    tris
}

/// Paints a filled and/or stroked polygon, triangulating non-convex polygons into a mesh.
fn polygon(painter: &egui::Painter, pts: Vec<Pos2>, fill: Option<Color32>, st: Option<EStroke>) {
    if pts.len() < 3 {
        return;
    }
    if let Some(f) = fill.filter(|c| c.a() > 0) {
        if is_convex(&pts) {
            painter.add(Shape::convex_polygon(pts.clone(), f, EStroke::NONE));
        } else {
            let mut mesh = epaint::Mesh::default();
            for p in &pts {
                mesh.colored_vertex(*p, f);
            }
            for t in triangulate(&pts) {
                mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
            }
            painter.add(Shape::mesh(mesh));
        }
    }
    if let Some(s) = st {
        painter.add(Shape::closed_line(pts, s));
    }
}

/// Quick fingerprint of picture bytes (length and sampled bytes), used to cache textures.
fn fingerprint(data: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.len().hash(&mut h);
    data.iter().take(4096).for_each(|b| b.hash(&mut h));
    data.iter().rev().take(4096).for_each(|b| b.hash(&mut h));
    data.iter().step_by(997).for_each(|b| b.hash(&mut h));
    h.finish()
}

/// Texture of a picture, decoded once and kept in the context's memory.
fn texture(ctx: &egui::Context, data: &[u8]) -> Option<egui::TextureHandle> {
    let key = egui::Id::new(("var_picture", fingerprint(data)));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)) {
        return Some(t);
    }
    let (w, h, rgba) = variance_engine::render::picture::decode_rgba(data)?;
    let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    let tex = ctx.load_texture(format!("picture-{key:?}"), image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
    Some(tex)
}

/// Shared drawing state for painting display-list primitives with egui.
struct PaintCtx<'a> {
    /// Target egui painter.
    painter: &'a egui::Painter,
    /// Top-left page origin in screen coordinates.
    origin: Pos2,
    /// Scale factor from display-list points to screen pixels.
    zoom: f32,
}

impl PaintCtx<'_> {
    /// Transforms a point from display-list coordinates into screen coordinates.
    fn point(&self, p: (f32, f32)) -> Pos2 {
        Pos2::new(self.origin.x + p.0 * self.zoom, self.origin.y + p.1 * self.zoom)
    }

    /// Paints one display-list primitive and returns its screen-space bounding rectangle.
    fn prim(&self, prim: &Prim) -> egui::Rect {
        match prim {
            Prim::Line { points, stroke: s } => self.line(points, s),
            Prim::Polygon { points, fill, stroke: s } => {
                let pts: Vec<Pos2> = points.iter().copied().map(|p| self.point(p)).collect();
                let r = egui::Rect::from_points(&pts);
                polygon(self.painter, pts, fill.map(c32), s.as_ref().map(|s| stroke(s, self.zoom)));
                r
            }
            Prim::Rect { x, y, w, h, fill, stroke: s } => {
                let r = egui::Rect::from_min_size(
                    self.point((*x, *y)),
                    egui::vec2(w * self.zoom, h * self.zoom),
                );
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    self.painter.rect_filled(r, 0.0, c32(f));
                }
                if let Some(s) = s {
                    self.painter.rect_stroke(r, 0.0, stroke(s, self.zoom), StrokeKind::Middle);
                }
                r
            }
            Prim::Circle { cx, cy, r, fill, stroke: s } => {
                let c = self.point((*cx, *cy));
                self.painter.circle(
                    c,
                    r * self.zoom,
                    fill.map_or(Color32::TRANSPARENT, c32),
                    s.as_ref().map_or(EStroke::NONE, |s| stroke(s, self.zoom)),
                );
                egui::Rect::from_center_size(
                    c,
                    egui::vec2(2.0 * r * self.zoom, 2.0 * r * self.zoom),
                )
            }
            Prim::Image { x, y, w, h, data } => {
                let r = egui::Rect::from_min_size(
                    self.point((*x, *y)),
                    egui::vec2(w * self.zoom, h * self.zoom),
                );
                match texture(self.painter.ctx(), data) {
                    Some(tex) => {
                        self.painter.image(
                            tex.id(),
                            r,
                            egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    None => {
                        self.painter.rect_filled(r, 0.0, Color32::from_gray(225));
                    }
                }
                r
            }
            Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                self.text((*x, *y), text, font, *color, (*halign, *valign), *angle)
            }
        }
    }

    /// Paints a solid or dashed polyline.
    fn line(&self, points: &[(f32, f32)], s: &Stroke) -> egui::Rect {
        let pts: Vec<Pos2> = points.iter().copied().map(|p| self.point(p)).collect();
        if s.dash.is_empty() {
            self.painter.add(Shape::line(pts.clone(), stroke(s, self.zoom)));
        } else {
            let dash = s.dash.first().copied().unwrap_or(4.0) * self.zoom;
            let gap = s.dash.get(1).copied().unwrap_or(dash) * self.zoom;
            for sh in Shape::dashed_line(&pts, stroke(s, self.zoom), dash.max(1.0), gap.max(1.0)) {
                self.painter.add(sh);
            }
        }
        egui::Rect::from_points(&pts)
    }

    /// Paints a possibly rotated text primitive and returns its rotated bounding box.
    fn text(
        &self,
        pos: (f32, f32),
        text: &str,
        font: &variance_engine::render::Font,
        color: Color,
        align: (HAlign, VAlign),
        angle: f32,
    ) -> egui::Rect {
        let size = (font.size * self.zoom).max(1.0);
        let family = crate::theme::graph_font_family(self.painter.ctx(), &font.family, font.bold);
        let galley = self.painter.ctx().fonts(|f| {
            if font.italic {
                let mut job = egui::text::LayoutJob::single_section(
                    text.to_string(),
                    egui::TextFormat {
                        font_id: FontId::new(size, family),
                        color: c32(color),
                        italics: true,
                        ..Default::default()
                    },
                );
                job.wrap.max_width = f32::INFINITY;
                f.layout_job(job)
            } else {
                f.layout_no_wrap(text.to_string(), FontId::new(size, family), c32(color))
            }
        });
        let anchor = Align2([
            match align.0 {
                HAlign::Left => egui::Align::Min,
                HAlign::Center => egui::Align::Center,
                HAlign::Right => egui::Align::Max,
            },
            match align.1 {
                VAlign::Top => egui::Align::Min,
                VAlign::Middle => egui::Align::Center,
                VAlign::Baseline | VAlign::Bottom => egui::Align::Max,
            },
        ]);
        let target = self.point(pos);
        let a0 = anchor.pos_in_rect(&galley.rect).to_vec2();
        let r = egui::Rect::from_min_size(target - a0, galley.size());
        let turn = -angle.to_radians();
        let shape = epaint::TextShape::new(target - a0, galley, c32(color))
            .with_angle_and_anchor(turn, anchor);
        self.painter.add(shape);
        // Box of the text as drawn: turned around its anchor (vertical axis titles).
        let (sin, cos) = turn.sin_cos();
        let corners = [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].map(|c| {
            let v = c - target;
            target + egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
        });
        egui::Rect::from_points(&corners)
    }
}

/// Paints a display list with its origin at `origin` and the given zoom, drawing
/// selection boxes around the items carrying one of the `highlight` tags.
pub fn paint(
    painter: &egui::Painter,
    dl: &DisplayList,
    origin: Pos2,
    zoom: f32,
    highlight: &[Tag],
) {
    let page = egui::Rect::from_min_size(origin, egui::vec2(dl.width * zoom, dl.height * zoom));
    if let Some(bg) = dl.background {
        painter.rect_filled(page, 0.0, c32(bg));
    }
    let draw = PaintCtx { painter, origin, zoom };
    let mut sel_rects: Vec<(Tag, egui::Rect)> = Vec::new();
    for it in &dl.items {
        let bounds = draw.prim(&it.prim);
        // The entries of the legend are selected with the legend.
        let tag = match it.tag {
            Tag::LegendEntry(_) => Tag::Legend,
            t => t,
        };
        if tag != Tag::None && highlight.contains(&tag) {
            match sel_rects.iter_mut().find(|(t, _)| *t == tag) {
                Some((_, r)) => *r = r.union(bounds),
                None => sel_rects.push((tag, bounds)),
            }
        }
    }
    for (k, (_, r)) in sel_rects.iter().enumerate() {
        // The primary selection is drawn thicker.
        let width = if k == 0 { 1.8 } else { 1.0 };
        painter.rect_stroke(
            r.expand(3.0),
            2.0,
            EStroke::new(width, Color32::from_rgb(30, 120, 255)),
            StrokeKind::Outside,
        );
    }
}
