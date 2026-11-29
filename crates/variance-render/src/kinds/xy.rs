//! XY graphs: points, lines, spikes, areas, bars and replicates, and the curves fitted by
//! analyses.

use super::{BarStyle, Plane, bar, error_bar, replicate_points, symbol_of};
use crate::display::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};
use crate::graph::{Area, Axes, Ctx};
use crate::scale::Scale;
use crate::series::{PointSeries, xy_series_in};
use variance_core::graph::{
    AreaPosition, DataSetFormat, ErrorBarStyle, GraphKind, LineShape, YAxisSide,
};
use variance_core::style::Color;

// ============================================================ XY
/// The parts of a polyline inside the plotting area (Liang-Barsky clipping of each segment).
pub(super) fn clip_polyline(points: &[(f32, f32)], area: Area) -> Vec<Vec<(f32, f32)>> {
    let (x0, y0, x1, y1) = (area.x - 0.5, area.y - 0.5, area.right() + 0.5, area.bottom() + 0.5);
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut cur: Vec<(f32, f32)> = Vec::new();
    for w in points.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        // Liang-Barsky.
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let mut t0 = 0.0_f32;
        let mut t1 = 1.0_f32;
        let mut ok = true;
        for (p, q) in [(-dx, a.0 - x0), (dx, x1 - a.0), (-dy, a.1 - y0), (dy, y1 - a.1)] {
            if p == 0.0 {
                if q < 0.0 {
                    ok = false;
                }
            } else {
                let r = q / p;
                if p < 0.0 { t0 = t0.max(r) } else { t1 = t1.min(r) }
            }
        }
        if !ok
            || t0 > t1
            || !(a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite())
        {
            if cur.len() >= 2 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        let na = (a.0 + t0 * dx, a.1 + t0 * dy);
        let nb = (a.0 + t1 * dx, a.1 + t1 * dy);
        if cur.last() != Some(&na) {
            if cur.len() >= 2 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
            cur.push(na);
        }
        cur.push(nb);
        if t1 < 1.0 {
            out.push(std::mem::take(&mut cur));
        }
        a = nb;
        b = a;
        let _ = (a, b);
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out
}

/// What is left of a polyline once `start` points of its length are removed at its beginning
/// and `end` at its end (nothing when it is shorter).
fn trim_path(path: &[(f32, f32)], start: f32, end: f32) -> Vec<(f32, f32)> {
    let len = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = path.windows(2).map(|w| len(w[0], w[1])).sum();
    if total <= start + end {
        return Vec::new();
    }
    let (from, to) = (start, total - end);
    let mut out: Vec<(f32, f32)> = Vec::new();
    let mut done = 0.0;
    for w in path.windows(2) {
        let l = len(w[0], w[1]);
        if l <= 0.0 {
            continue;
        }
        let (a, b) = (from.max(done), to.min(done + l));
        if a < b {
            let at = |s: f32| {
                let t = (s - done) / l;
                (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t)
            };
            if out.is_empty() {
                out.push(at(a));
            }
            out.push(at(b));
        }
        done += l;
    }
    out
}

/// The points of a line of the given shape: straight, stepped, or stepped halfway between the
/// points.
pub(super) fn stepped(points: &[(f32, f32)], shape: LineShape) -> Vec<(f32, f32)> {
    match shape {
        LineShape::Straight => points.to_vec(),
        LineShape::Stepped => {
            let mut v = Vec::new();
            for (i, p) in points.iter().enumerate() {
                if i > 0 {
                    v.push((p.0, points[i - 1].1));
                }
                v.push(*p);
            }
            v
        }
        LineShape::HalfStepped => {
            let mut v = Vec::new();
            for (i, p) in points.iter().enumerate() {
                if i > 0 {
                    let mx = 0.5 * (points[i - 1].0 + p.0);
                    v.push((mx, points[i - 1].1));
                    v.push((mx, p.1));
                }
                v.push(*p);
            }
            v
        }
    }
}

/// Draws an XY graph: the fitted curves, then each data set (areas or bars, error bars,
/// line, symbols and labels).
pub(super) fn draw_xy(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    let spec = ctx.spec;
    let series = xy_series_in(Some(ctx.project), ctx.table, spec);
    // Curves (fits) are drawn under the data.
    draw_curves(dl, ctx, axes, area);
    let all_x: Vec<f64> = series.iter().flat_map(|s| s.points.iter().map(|p| p.x)).collect();
    let mut xs_sorted = all_x.clone();
    xs_sorted.sort_by(f64::total_cmp);
    xs_sorted.dedup();
    let min_dx = xs_sorted
        .windows(2)
        .map(|w| (axes.x.to_px(w[1]).unwrap_or(0.0) - axes.x.to_px(w[0]).unwrap_or(0.0)).abs())
        .fold(f32::INFINITY, f32::min);
    let bar_w = if min_dx.is_finite() {
        (min_dx * spec.bar_width / series.len().max(1) as f32).max(2.0)
    } else {
        12.0
    };
    for (k, s) in series.iter().enumerate() {
        let fmt = &spec.datasets[s.index].format;
        let ys = if fmt.axis == YAxisSide::Right {
            axes.y2.as_ref().unwrap_or(&axes.y)
        } else {
            &axes.y
        };
        let pts: Vec<(f32, f32, usize)> = s
            .points
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                Some((axes.x.to_px(p.x)? + fmt.nudge.0, ys.to_px(p.y)? - fmt.nudge.1, i))
            })
            .collect();
        let painter = XySeries {
            ctx,
            axes,
            area,
            s,
            fmt,
            color: ctx.color(s.index),
            tag: Tag::DataSet(s.index),
            ys,
            base: ys.to_px_clamped(0.0),
            pts,
        };
        painter.bodies(dl, (k, series.len()), bar_w);
        painter.area_fill(dl);
        painter.droplines(dl);
        let reps = painter.replicates();
        painter.error_bars(dl);
        painter.line(dl, &reps);
        painter.symbols(dl, &reps);
        painter.labels(dl);
    }
}

/// One data set of an XY graph being drawn.
struct XySeries<'a> {
    ctx: &'a Ctx<'a>,
    axes: &'a Axes,
    area: Area,
    s: &'a PointSeries,
    fmt: &'a DataSetFormat,
    color: Color,
    tag: Tag,
    /// The Y scale of the data set: left or right axis.
    ys: &'a Scale,
    /// Pixel position of Y = 0.
    base: f32,
    /// The points in pixels, each with its index in `s.points`.
    pts: Vec<(f32, f32, usize)>,
}

impl XySeries<'_> {
    /// The area under the points, or a bar or a spike at each point, for the graphs drawn
    /// that way; `k` is the rank of the data set among `n` (side-by-side bars).
    fn bodies(&self, dl: &mut DisplayList, (k, n): (usize, usize), bar_w: f32) {
        let (fmt, color, tag, base, pts) = (self.fmt, self.color, self.tag, self.base, &self.pts);
        match self.ctx.spec.kind {
            GraphKind::XyArea => {
                if pts.len() >= 2 {
                    let mut poly: Vec<(f32, f32)> = vec![(pts[0].0, base)];
                    poly.extend(pts.iter().map(|p| (p.0, p.1)));
                    poly.push((pts[pts.len() - 1].0, base));
                    let fill = fmt.fill.unwrap_or(color.with_alpha(110));
                    dl.push(Prim::Polygon { points: poly, fill: Some(fill), stroke: None }, tag);
                }
            }
            GraphKind::XyBars => {
                let plane = Plane { axes: self.axes, horizontal: false };
                let off = (k as f32 - (n as f32 - 1.0) / 2.0) * bar_w;
                for &(x, y, _) in pts {
                    let c = x + off;
                    let fill = fmt.fill.or(Some(color));
                    bar(
                        dl,
                        &plane,
                        (c - bar_w / 2.0, c + bar_w / 2.0),
                        (base, y),
                        &BarStyle { color, fill, pattern: fmt.pattern, border: fmt.border_width },
                        tag,
                    );
                }
            }
            GraphKind::XySpikes => {
                for &(x, y, _) in pts {
                    dl.line((x, base), (x, y), Stroke::solid(color, fmt.line.width.max(1.0)), tag);
                }
            }
            _ => {}
        }
    }

    /// Area fill of the other kinds of XY graphs, below or above the line.
    fn area_fill(&self, dl: &mut DisplayList) {
        let (fmt, area, pts) = (self.fmt, self.area, &self.pts);
        if fmt.area.show && self.ctx.spec.kind != GraphKind::XyArea && pts.len() >= 2 {
            let line = stepped(&pts.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), fmt.line.shape);
            let edge = match fmt.area.position {
                AreaPosition::Below => self.base,
                AreaPosition::Above => area.y,
            };
            let mut poly = vec![(line[0].0, edge)];
            poly.extend(line.iter().copied());
            poly.push((line[line.len() - 1].0, edge));
            let inside: Vec<(f32, f32)> = poly
                .into_iter()
                .map(|(x, y)| (x.clamp(area.x, area.right()), y.clamp(area.y, area.bottom())))
                .collect();
            let fill = fmt.area.color.unwrap_or(self.color.with_alpha(70));
            dl.push(Prim::Polygon { points: inside, fill: Some(fill), stroke: None }, self.tag);
        }
    }

    /// Droplines from a baseline to each point.
    fn droplines(&self, dl: &mut DisplayList) {
        let (area, drop) = (self.area, &self.fmt.droplines);
        if drop.show && !self.pts.is_empty() {
            let from = self
                .ys
                .to_px(drop.baseline)
                .map_or(area.bottom(), |b| b.clamp(area.y, area.bottom()));
            let st = Stroke::dashed(drop.color.unwrap_or(self.color), drop.width, drop.dash);
            for &(x, y, _) in &self.pts {
                if (area.x..=area.right()).contains(&x) {
                    dl.line((x, from), (x, y.clamp(area.y, area.bottom())), st.clone(), self.tag);
                }
            }
        }
    }

    /// Every replicate of the graphs of individual replicates (none for the others), side
    /// by side when staggered.
    fn replicates(&self) -> Vec<Vec<(f32, f32, usize)>> {
        let (ctx, axes, fmt, ys) = (self.ctx, self.axes, self.fmt, self.ys);
        let spec = ctx.spec;
        if !spec.kind.shows_replicates() {
            return Vec::new();
        }
        let ds = spec.datasets[self.s.index].dataset;
        let mut reps = replicate_points(
            ctx.table,
            ds,
            &self.s.points,
            &|x| axes.x.to_px(x).map(|v| v + fmt.nudge.0),
            &|y| ys.to_px(y).map(|v| v - fmt.nudge.1),
        );
        // Staggered: the replicates of a same X side by side.
        if spec.stagger_replicates && reps.len() > 1 {
            let n = reps.len() as f32;
            for (k, r) in reps.iter_mut().enumerate() {
                let dx = (k as f32 - (n - 1.0) / 2.0) * fmt.symbol_size * 0.8;
                for pt in r.iter_mut() {
                    pt.0 += dx;
                }
            }
        }
        reps
    }

    /// Error bars, or a band between the error limits; horizontal bars for X errors.
    fn error_bars(&self, dl: &mut DisplayList) {
        let (spec, axes, ys, s, tag) = (self.ctx.spec, self.axes, self.ys, self.s, self.tag);
        let eb = &self.fmt.error_bars;
        if !eb.show
            || spec.error_kind == variance_core::graph::ErrorKind::None
            || spec.kind.shows_replicates()
        {
            return;
        }
        let ecol = eb.color.unwrap_or(self.color);
        if eb.style == ErrorBarStyle::Band {
            let upper: Vec<(f32, f32)> = s
                .points
                .iter()
                .filter_map(|p| Some((axes.x.to_px(p.x)?, ys.to_px(p.hi)?)))
                .collect();
            let lower: Vec<(f32, f32)> = s
                .points
                .iter()
                .rev()
                .filter_map(|p| Some((axes.x.to_px(p.x)?, ys.to_px(p.lo)?)))
                .collect();
            let mut poly = upper;
            poly.extend(lower);
            if poly.len() >= 3 {
                dl.push(
                    Prim::Polygon { points: poly, fill: Some(ecol.with_alpha(60)), stroke: None },
                    tag,
                );
            }
            return;
        }
        for &(x, _, i) in &self.pts {
            let p = &s.points[i];
            let local = Plane {
                axes: &Axes { x: axes.x.clone(), y: ys.clone(), y2: None, categories: Vec::new() },
                horizontal: false,
            };
            error_bar(dl, &local, (x, 4.0), (p.y, p.lo, p.hi), (eb, ecol), tag);
            if p.x_err.is_finite()
                && let (Some(xl), Some(xh), Some(yp)) =
                    (axes.x.to_px(p.x - p.x_err), axes.x.to_px(p.x + p.x_err), ys.to_px(p.y))
            {
                dl.line((xl, yp), (xh, yp), Stroke::solid(ecol, eb.width), tag);
            }
        }
    }

    /// Connecting line, from the origin of the axes when asked, stopping short of the
    /// symbols when asked; one line per replicate for repeated measures (`reps`).
    fn line(&self, dl: &mut DisplayList, reps: &[Vec<(f32, f32, usize)>]) {
        let (spec, axes, area, fmt, tag) =
            (self.ctx.spec, self.axes, self.area, self.fmt, self.tag);
        let pts = &self.pts;
        if !fmt.line.show
            || matches!(spec.kind, GraphKind::XyPoints | GraphKind::XyBars | GraphKind::XySpikes)
            || pts.len() < 2
        {
            return;
        }
        let mut nodes: Vec<(f32, f32)> = pts.iter().map(|p| (p.0, p.1)).collect();
        let mut from_origin = false;
        if fmt.line.start_at_origin
            && let (Some(x0), Some(y0)) = (axes.x.to_px(0.0), self.ys.to_px(0.0))
        {
            nodes.insert(0, (x0, y0));
            from_origin = true;
        }
        let st =
            Stroke::dashed(fmt.line.color.unwrap_or(self.color), fmt.line.width, fmt.line.dash);
        let gap = if fmt.line.gap_at_symbols && fmt.show_symbols {
            fmt.symbol_size / 2.0 + 1.5
        } else {
            0.0
        };
        if spec.kind == GraphKind::XyReplicatesConnected {
            // Repeated measures: one line per replicate.
            for r in reps {
                let line: Vec<(f32, f32)> = r.iter().map(|p| (p.0, p.1)).collect();
                for seg in clip_polyline(&stepped(&line, fmt.line.shape), area) {
                    dl.polyline(seg, st.clone(), tag);
                }
            }
        } else if gap > 0.0 {
            for (k, w) in nodes.windows(2).enumerate() {
                let start = if k == 0 && from_origin { 0.0 } else { gap };
                let piece = trim_path(&stepped(w, fmt.line.shape), start, gap);
                for seg in clip_polyline(&piece, area) {
                    dl.polyline(seg, st.clone(), tag);
                }
            }
        } else {
            for seg in clip_polyline(&stepped(&nodes, fmt.line.shape), area) {
                dl.polyline(seg, st.clone(), tag);
            }
        }
    }

    /// Symbols: every replicate (`reps`), or one per point with its individual format.
    fn symbols(&self, dl: &mut DisplayList, reps: &[Vec<(f32, f32, usize)>]) {
        let (ctx, s, fmt, color, tag) = (self.ctx, self.s, self.fmt, self.color, self.tag);
        let spec = ctx.spec;
        if fmt.show_symbols && !reps.is_empty() {
            for r in reps {
                for &(x, y, _) in r {
                    symbol_of(
                        dl,
                        fmt,
                        fmt.symbol,
                        x,
                        y,
                        fmt.symbol_size,
                        color,
                        fmt.symbol_filled,
                        tag,
                    );
                }
            }
        } else if fmt.show_symbols && !matches!(spec.kind, GraphKind::XyBars) {
            let ds = spec.datasets.get(s.index).map_or(usize::MAX, |d| d.dataset);
            for &(x, y, k) in &self.pts {
                let pf = s.points.get(k).and_then(|p| ctx.point(ds, p.row));
                symbol_of(
                    dl,
                    fmt,
                    pf.and_then(|p| p.symbol).unwrap_or(fmt.symbol),
                    x,
                    y,
                    pf.and_then(|p| p.size).unwrap_or(fmt.symbol_size),
                    pf.and_then(|p| p.color).unwrap_or(color),
                    fmt.symbol_filled,
                    tag,
                );
            }
        }
    }

    /// The title of the row of each point, beside it, when asked.
    fn labels(&self, dl: &mut DisplayList) {
        let ctx = self.ctx;
        if self.fmt.label_points {
            for &(x, y, i) in &self.pts {
                let label =
                    ctx.table.row_titles.get(self.s.points[i].row).cloned().unwrap_or_default();
                dl.text(
                    x + 5.0,
                    y - 3.0,
                    label,
                    ctx.font(8.0),
                    self.color,
                    HAlign::Left,
                    VAlign::Bottom,
                    0.0,
                    self.tag,
                );
            }
        }
    }
}

/// Draws the curves fitted by analyses, with their bands when asked; survival curves as staircases.
fn draw_curves(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    for (ci, c) in ctx.spec.curves.iter().enumerate() {
        let Some(curve) = ctx.book(c.results).and_then(|b| b.curves.get(c.curve)) else { continue };
        let color = c.line.color.unwrap_or_else(|| {
            curve
                .dataset
                .and_then(|d| ctx.spec.datasets.iter().position(|p| p.dataset == d))
                .map_or(Color::rgb(90, 90, 90), |i| ctx.color(i))
        });
        let tag = Tag::Curve(ci);
        if c.show_band && !curve.lower.is_empty() && curve.lower.len() == curve.upper.len() {
            let mut poly: Vec<(f32, f32)> = curve
                .upper
                .iter()
                .filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?)))
                .collect();
            poly.extend(
                curve
                    .lower
                    .iter()
                    .rev()
                    .filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?))),
            );
            if poly.len() >= 3 {
                dl.push(
                    Prim::Polygon { points: poly, fill: Some(color.with_alpha(45)), stroke: None },
                    tag,
                );
            }
        }
        let pts: Vec<(f32, f32)> = curve
            .points
            .iter()
            .filter_map(|&(x, y)| Some((axes.x.to_px(x)?, axes.y.to_px(y)?)))
            .collect();
        let pts = if curve.staircase { stepped(&pts, LineShape::Stepped) } else { pts };
        if c.line.show {
            let st = Stroke::dashed(color, c.line.width, c.line.dash);
            for seg in clip_polyline(&pts, area) {
                dl.polyline(seg, st.clone(), tag);
            }
        }
    }
}
