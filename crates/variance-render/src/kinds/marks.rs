//! Marks shared by several graph types: the plane that maps categories and values to
//! pixels in either orientation, symbols, bars and their fill patterns, error bars,
//! replicate points, violin outlines and low-high bars.

use crate::display::{DisplayList, Prim, Stroke, Tag};
use crate::graph::Axes;
use crate::series::{Dist, kde};
use variance_core::DataTable;
use variance_core::graph::{
    DataSetFormat, ErrorBarFormat, ErrorBarStyle, ErrorDirection, ScatterStyle,
};
use variance_core::style::{Color, FillPattern, SymbolShape};
use variance_stats::random::Rng;

/// Replicate values of the points of an XY data set, one list per replicate (subcolumn):
/// screen position and index of the point. Tables of means and errors give their means.
pub(super) fn replicate_points(
    t: &DataTable,
    dataset: usize,
    points: &[crate::series::Pt],
    x_px: &dyn Fn(f64) -> Option<f32>,
    y_px: &dyn Fn(f64) -> Option<f32>,
) -> Vec<Vec<(f32, f32, usize)>> {
    let raw = t.y_format == variance_core::table::YFormat::Replicates;
    let n = if raw { t.datasets.get(dataset).map_or(1, |d| d.subcolumns.len()).max(1) } else { 1 };
    (0..n)
        .map(|sub| {
            points
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let v = if raw {
                        let cell = t.cell(variance_core::table::GridCol::Y(dataset, sub), p.row);
                        if cell.excluded {
                            return None;
                        }
                        t.value(dataset, sub, p.row)?
                    } else {
                        p.y
                    };
                    Some((x_px(p.x)?, y_px(v)?, i))
                })
                .collect()
        })
        .collect()
}

/// Outline of a violin: the density of the values on both sides of `c`.
pub(super) fn violin_outline(
    p: &Plane<'_>,
    c: f32,
    half: f32,
    d: &Dist,
) -> Option<Vec<(f32, f32)>> {
    if d.values.len() < 2 {
        return None;
    }
    let span = (d.max - d.min).max(1e-12);
    let grid: Vec<f64> =
        (0..=60).map(|k| d.min - 0.1 * span + 1.2 * span * k as f64 / 60.0).collect();
    let dens = kde(&d.values, &grid);
    let dmax = dens.iter().copied().fold(0.0, f64::max).max(1e-300);
    let mut poly: Vec<(f32, f32)> = grid
        .iter()
        .zip(&dens)
        .map(|(g, de)| p.pt(c + half * (*de / dmax) as f32, p.valc(*g)))
        .collect();
    poly.extend(
        grid.iter()
            .zip(&dens)
            .rev()
            .map(|(g, de)| p.pt(c - half * (*de / dmax) as f32, p.valc(*g))),
    );
    Some(poly)
}

/// Low-high: a line from the lowest to the highest value with short caps, a mark at the
/// center.
pub(super) fn low_high(
    dl: &mut DisplayList,
    p: &Plane<'_>,
    (c, half): (f32, f32),
    d: &Dist,
    color: Color,
    width: f32,
    tag: Tag,
) {
    let st = Stroke::solid(color, width.max(1.0));
    let (lo, hi) = (p.valc(d.min), p.valc(d.max));
    p.line(dl, c, lo, c, hi, st.clone(), tag);
    for v in [lo, hi] {
        p.line(dl, c - half * 0.25, v, c + half * 0.25, v, st.clone(), tag);
    }
    let vc = p.valc(d.center);
    p.line(
        dl,
        c - half * 0.6,
        vc,
        c + half * 0.6,
        vc,
        Stroke::solid(color, width.max(1.0) * 1.8),
        tag,
    );
}

/// Draws a symbol.
#[expect(
    clippy::too_many_arguments,
    reason = "a marker: shape, center, size, color and fill, and its tag"
)]
pub fn symbol(
    dl: &mut DisplayList,
    shape: SymbolShape,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    filled: bool,
    tag: Tag,
) {
    symbol_with(dl, shape, cx, cy, size, color, filled, color, 1.0, tag);
}

/// A symbol in the format of a data set (color and thickness of its border).
#[expect(
    clippy::too_many_arguments,
    reason = "a marker: shape, center, size, color and fill, and its tag, in the format of a data set"
)]
pub fn symbol_of(
    dl: &mut DisplayList,
    fmt: &DataSetFormat,
    shape: SymbolShape,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    filled: bool,
    tag: Tag,
) {
    let border = fmt.symbol_border.unwrap_or(color);
    symbol_with(dl, shape, cx, cy, size, color, filled, border, fmt.symbol_border_width, tag);
}

/// A symbol: filled with `color` (white when open), outlined with `border` (no outline when
/// `border_width` is 0). Symbols made of lines (+, ×, –) take the color and get thicker
/// with the border.
#[expect(
    clippy::too_many_arguments,
    reason = "a marker: shape, center, size, color and fill, and its tag, with its border"
)]
pub fn symbol_with(
    dl: &mut DisplayList,
    shape: SymbolShape,
    cx: f32,
    cy: f32,
    size: f32,
    color: Color,
    filled: bool,
    border: Color,
    border_width: f32,
    tag: Tag,
) {
    let r = size / 2.0;
    let fill = if filled { Some(color) } else { Some(Color::WHITE) };
    let st = (border_width > 0.0).then(|| Stroke::solid(border, border_width));
    let thick = border_width.max(0.5);
    let poly = |pts: Vec<(f32, f32)>| Prim::Polygon {
        points: pts.into_iter().map(|(x, y)| (cx + x * r, cy + y * r)).collect(),
        fill,
        stroke: st.clone(),
    };
    match shape {
        SymbolShape::None => {}
        SymbolShape::Circle => dl.push(Prim::Circle { cx, cy, r, fill, stroke: st }, tag),
        SymbolShape::Square => dl.push(
            Prim::Rect {
                x: cx - r * 0.9,
                y: cy - r * 0.9,
                w: 1.8 * r,
                h: 1.8 * r,
                fill,
                stroke: st,
            },
            tag,
        ),
        SymbolShape::TriangleUp => dl.push(poly(vec![(0.0, -1.1), (1.0, 0.75), (-1.0, 0.75)]), tag),
        SymbolShape::TriangleDown => {
            dl.push(poly(vec![(0.0, 1.1), (1.0, -0.75), (-1.0, -0.75)]), tag);
        }
        SymbolShape::Diamond => {
            dl.push(poly(vec![(0.0, -1.2), (1.0, 0.0), (0.0, 1.2), (-1.0, 0.0)]), tag);
        }
        SymbolShape::Hexagon => dl.push(
            poly(
                (0..6)
                    .map(|i| {
                        let a = std::f32::consts::PI / 3.0 * i as f32;
                        (a.cos(), a.sin())
                    })
                    .collect(),
            ),
            tag,
        ),
        SymbolShape::Star => dl.push(
            poly(
                (0..10)
                    .map(|i| {
                        let a = std::f32::consts::PI / 5.0 * i as f32 - std::f32::consts::FRAC_PI_2;
                        let rr = if i % 2 == 0 { 1.2 } else { 0.5 };
                        (rr * a.cos(), rr * a.sin())
                    })
                    .collect(),
            ),
            tag,
        ),
        SymbolShape::Plus => {
            dl.line((cx - r, cy), (cx + r, cy), Stroke::solid(color, 1.5 * thick), tag);
            dl.line((cx, cy - r), (cx, cy + r), Stroke::solid(color, 1.5 * thick), tag);
        }
        SymbolShape::Cross => {
            dl.line((cx - r, cy - r), (cx + r, cy + r), Stroke::solid(color, 1.5 * thick), tag);
            dl.line((cx - r, cy + r), (cx + r, cy - r), Stroke::solid(color, 1.5 * thick), tag);
        }
        SymbolShape::Dash => {
            dl.line((cx - r, cy), (cx + r, cy), Stroke::solid(color, 2.0 * thick), tag);
        }
    }
}

// ============================================================ helpers
/// Maps categories and values to pixels, for bars and boxes drawn vertically or horizontally.
pub(super) struct Plane<'a> {
    pub(super) axes: &'a Axes,
    pub(super) horizontal: bool,
}

impl Plane<'_> {
    /// Pixel position of the category `c` (its index).
    pub(super) fn cat(&self, c: f64) -> f32 {
        let s = if self.horizontal { &self.axes.y } else { &self.axes.x };
        s.to_px(c).unwrap_or(s.p0)
    }
    /// Pixel position of the value `v`, when the value axis can show it.
    pub(super) fn val(&self, v: f64) -> Option<f32> {
        if self.horizontal { self.axes.x.to_px(v) } else { self.axes.y.to_px(v) }
    }
    /// Pixel position of the value `v`, clamped to the value axis.
    pub(super) fn valc(&self, v: f64) -> f32 {
        if self.horizontal { self.axes.x.to_px_clamped(v) } else { self.axes.y.to_px_clamped(v) }
    }
    /// Width of a category, in pixels.
    pub(super) fn width(&self) -> f32 {
        (self.cat(1.0) - self.cat(0.0)).abs()
    }
    /// The point at category pixel `c` and value pixel `v`, in page coordinates.
    pub(super) fn pt(&self, c: f32, v: f32) -> (f32, f32) {
        if self.horizontal { (v, c) } else { (c, v) }
    }
    /// A rectangle between the categories `c0` and `c1` and the values `v0` and `v1`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the arguments of `DisplayList::rect`, in the coordinates of the plane"
    )]
    pub(super) fn rect(
        &self,
        dl: &mut DisplayList,
        c0: f32,
        c1: f32,
        v0: f32,
        v1: f32,
        fill: Option<Color>,
        stroke: Option<Stroke>,
        tag: Tag,
    ) {
        let (a, b) = (self.pt(c0, v0), self.pt(c1, v1));
        dl.rect(a.0, a.1, b.0 - a.0, b.1 - a.1, fill, stroke, tag);
    }
    /// A segment from (`c0`, `v0`) to (`c1`, `v1`), in category and value pixels.
    #[expect(
        clippy::too_many_arguments,
        reason = "the arguments of `DisplayList::line`, in the coordinates of the plane"
    )]
    pub(super) fn line(
        &self,
        dl: &mut DisplayList,
        c0: f32,
        v0: f32,
        c1: f32,
        v1: f32,
        st: Stroke,
        tag: Tag,
    ) {
        dl.line(self.pt(c0, v0), self.pt(c1, v1), st, tag);
    }
}

/// Error bar from `lo` to `hi` at category pixel `c` (value-axis pixels computed by the plane).
pub(super) fn error_bar(
    dl: &mut DisplayList,
    p: &Plane<'_>,
    (c, half): (f32, f32),
    (center, lo, hi): (f64, f64, f64),
    (eb, color): (&ErrorBarFormat, Color),
    tag: Tag,
) {
    let (width, style, dir) = (eb.width, eb.style, eb.direction);
    if !(lo.is_finite() && hi.is_finite()) || (lo == center && hi == center) {
        return;
    }
    let st = Stroke::solid(color, width);
    let cap = match style {
        ErrorBarStyle::TBar => half,
        ErrorBarStyle::ShortT => half * 0.5,
        _ => 0.0,
    };
    let vc = p.valc(center);
    if dir != ErrorDirection::Down {
        let vh = p.valc(hi);
        p.line(dl, c, vc, c, vh, st.clone(), tag);
        if cap > 0.0 {
            p.line(dl, c - cap, vh, c + cap, vh, st.clone(), tag);
        }
    }
    if dir != ErrorDirection::Up {
        let vl = p.valc(lo);
        p.line(dl, c, vc, c, vl, st.clone(), tag);
        if cap > 0.0 {
            p.line(dl, c - cap, vl, c + cap, vl, st, tag);
        }
    }
}

/// Hatch lines for a fill pattern inside an axis-aligned rectangle.
#[expect(
    clippy::too_many_arguments,
    reason = "a rectangle (position and size), its pattern, color and tag"
)]
fn pattern_lines(
    dl: &mut DisplayList,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    pattern: FillPattern,
    color: Color,
    tag: Tag,
) {
    let (w, x) = if w < 0.0 { (-w, x + w) } else { (w, x) };
    let (h, y) = if h < 0.0 { (-h, y + h) } else { (h, y) };
    let thick = matches!(
        pattern,
        FillPattern::ThickHorizontal
            | FillPattern::ThickVertical
            | FillPattern::ThickForwardDiagonal
            | FillPattern::ThickBackwardDiagonal
    );
    let st = Stroke::solid(color, if thick { 1.6 } else { 0.6 });
    let step = 5.0;
    let horiz = matches!(
        pattern,
        FillPattern::Horizontal
            | FillPattern::ThickHorizontal
            | FillPattern::Cross
            | FillPattern::Bricks
            | FillPattern::Checks
    );
    let vert = matches!(
        pattern,
        FillPattern::Vertical
            | FillPattern::ThickVertical
            | FillPattern::Cross
            | FillPattern::Checks
    );
    let fwd = matches!(
        pattern,
        FillPattern::ForwardDiagonal
            | FillPattern::ThickForwardDiagonal
            | FillPattern::DiagonalCross
    );
    let bwd = matches!(
        pattern,
        FillPattern::BackwardDiagonal
            | FillPattern::ThickBackwardDiagonal
            | FillPattern::DiagonalCross
    );
    if horiz {
        let mut yy = y + step;
        while yy < y + h {
            dl.line((x, yy), (x + w, yy), st.clone(), tag);
            yy += step;
        }
    }
    if vert {
        let mut xx = x + step;
        while xx < x + w {
            dl.line((xx, y), (xx, y + h), st.clone(), tag);
            xx += step;
        }
    }
    if pattern == FillPattern::Bricks {
        let mut row = 0;
        let mut yy = y;
        while yy < y + h {
            let off = if row % 2 == 0 { 0.0 } else { step };
            let mut xx = x + off;
            while xx < x + w {
                dl.line((xx, yy), (xx, (yy + step).min(y + h)), st.clone(), tag);
                xx += 2.0 * step;
            }
            yy += step;
            row += 1;
        }
    }
    let diag = |dl: &mut DisplayList, forward: bool| {
        let mut k = -h;
        while k < w {
            // Line x = x0 + k + t, y = (forward ? y+h - t : y + t), clipped to the box.
            let (t0, t1) = ((-k).max(0.0), (w - k).min(h));
            if t1 > t0 {
                let p = |t: f32| (x + k + t, if forward { y + h - t } else { y + t });
                dl.line(p(t0), p(t1), st.clone(), tag);
            }
            k += step;
        }
    };
    if fwd {
        diag(dl, true);
    }
    if bwd {
        diag(dl, false);
    }
    if matches!(pattern, FillPattern::FineDots | FillPattern::MediumDots | FillPattern::LargeDots) {
        let (r, s) = match pattern {
            FillPattern::FineDots => (0.5, 3.0),
            FillPattern::MediumDots => (0.8, 4.0),
            _ => (1.2, 5.0),
        };
        let mut yy = y + s / 2.0;
        while yy < y + h {
            let mut xx = x + s / 2.0;
            while xx < x + w {
                dl.push(Prim::Circle { cx: xx, cy: yy, r, fill: Some(color), stroke: None }, tag);
                xx += s;
            }
            yy += s;
        }
    }
}
/// The look of a bar.
#[derive(Clone, Copy)]
pub(super) struct BarStyle {
    /// Color of the outline, and of the fill when `fill` is `None`.
    pub(super) color: Color,
    pub(super) fill: Option<Color>,
    pub(super) pattern: FillPattern,
    /// Width of the border; none at zero.
    pub(super) border: f32,
}

/// Bar with fill, pattern and border.
pub(super) fn bar(
    dl: &mut DisplayList,
    p: &Plane<'_>,
    (c0, c1): (f32, f32),
    (v0, v1): (f32, f32),
    style: &BarStyle,
    tag: Tag,
) {
    let BarStyle { color, fill, pattern, border } = *style;
    let base_fill = match pattern {
        FillPattern::Solid => Some(fill.unwrap_or(color)),
        FillPattern::Hollow => None,
        _ => Some(Color::WHITE),
    };
    p.rect(dl, c0, c1, v0, v1, base_fill.or(Some(Color::TRANSPARENT)), None, tag);
    if !matches!(pattern, FillPattern::Solid | FillPattern::Hollow) {
        let (a, b) = (p.pt(c0, v0), p.pt(c1, v1));
        pattern_lines(dl, a.0, a.1, b.0 - a.0, b.1 - a.1, pattern, color, tag);
    }
    if border > 0.0 {
        p.rect(dl, c0, c1, v0, v1, None, Some(Stroke::solid(color, border)), tag);
    }
}

/// Horizontal offsets for a column of dots so that close values do not overlap.
pub(super) fn dot_offsets(
    pix: &[f32],
    size: f32,
    max_half: f32,
    style: ScatterStyle,
    seed: u64,
) -> Vec<f32> {
    let n = pix.len();
    let mut offs = vec![0.0; n];
    if style == ScatterStyle::Expanded {
        let mut rng = Rng::new(seed);
        for o in &mut offs {
            *o = (rng.uniform() as f32 - 0.5) * 2.0 * max_half * 0.8;
        }
        return offs;
    }
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| pix[a].total_cmp(&pix[b]));
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && (pix[idx[j + 1]] - pix[idx[i]]).abs() < size * 0.9 {
            j += 1;
        }
        let m = j - i + 1;
        let step = (size * 1.05).min(if m > 1 { 2.0 * max_half / (m as f32 - 1.0) } else { size });
        for k in 0..m {
            let slot = if style == ScatterStyle::Classic {
                k as f32 - (m as f32 - 1.0) / 2.0
            } else {
                let h = k.div_ceil(2) as f32;
                if k % 2 == 0 { h } else { -h }
            };
            offs[idx[i + k]] = slot * step;
        }
        i = j + 1;
    }
    offs
}
