//! Column graphs: scatter plots, bars, box and violin plots, before-after and estimation
//! plots.

use super::{
    BarStyle, Plane, bar, dot_offsets, error_bar, is_horizontal, low_high, symbol, symbol_of,
    symbol_with, violin_outline,
};
use crate::display::{DisplayList, HAlign, Prim, Stroke, Tag, VAlign};
use crate::graph::{Axes, Ctx};
use crate::series::{Dist, column_dists_in, kde, summarize};
use variance_core::graph::{DataSetFormat, GraphKind};
use variance_core::style::{Color, SymbolShape};
use variance_stats::dist::Continuous;

/// Distinct symbol shapes cycled across biological replicates in a `SuperPlot`.
pub(super) const SUPERPLOT_SHAPES: [SymbolShape; 5] = [
    SymbolShape::Circle,
    SymbolShape::Square,
    SymbolShape::TriangleUp,
    SymbolShape::Diamond,
    SymbolShape::TriangleDown,
];

/// Draws a column graph: one mark per data set (bars, points, boxes, violins…), then the
/// lines that join them.
pub(super) fn draw_column(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    let spec = ctx.spec;
    let horizontal = is_horizontal(spec);
    let p = Plane { axes, horizontal };
    let dists = column_dists_in(Some(ctx.project), ctx.table, spec);
    let cw = p.width();
    let half = cw * spec.bar_width / 2.0;
    let take = if spec.kind == GraphKind::ColumnEstimation { 2 } else { dists.len() };
    if spec.kind == GraphKind::ColumnBeforeAfter {
        before_after_lines(dl, ctx, &p);
    }
    let painter = Column { ctx, p, half };
    let mut centers = Vec::new();
    for (pos, (i, _, d)) in dists.iter().take(take).enumerate() {
        let i = *i;
        let fmt = &spec.datasets[i].format;
        let c = painter.p.cat(pos as f64);
        if !d.center.is_finite() {
            continue;
        }
        let vc = painter.p.valc(d.center);
        centers.push((c, vc));
        let m = ColumnMark {
            i,
            d,
            fmt,
            color: ctx.color(i),
            tag: Tag::DataSet(i),
            c,
            base: painter.p.valc(0.0),
            vc,
            show_err: fmt.error_bars.show
                && spec.error_kind != variance_core::graph::ErrorKind::None,
        };
        painter.mark(dl, &m);
    }
    let p = &painter.p;
    if spec.kind == GraphKind::ColumnMeanError && centers.len() >= 2 {
        let pts: Vec<(f32, f32)> = centers.iter().map(|&(c, v)| p.pt(c, v)).collect();
        dl.polyline(pts, Stroke::solid(Color::rgb(80, 80, 80), 1.0), Tag::None);
    }
    if spec.kind == GraphKind::ColumnEstimation && dists.len() >= 2 {
        draw_estimation(dl, ctx, p, &dists[0].2, &dists[1].2);
    }
}

/// Before-after graphs: one line per row (subject) across the data sets.
fn before_after_lines(dl: &mut DisplayList, ctx: &Ctx<'_>, p: &Plane<'_>) {
    let ds: Vec<usize> =
        ctx.spec.datasets.iter().filter(|d| d.visible).map(|d| d.dataset).collect();
    for r in 0..ctx.table.n_rows {
        let pts: Vec<(f32, f32)> = ds
            .iter()
            .enumerate()
            .filter_map(|(k, &d)| {
                let v = ctx.table.row_summary(d, r)?.mean;
                Some(p.pt(p.cat(k as f64), p.val(v)?))
            })
            .collect();
        if pts.len() >= 2 {
            dl.polyline(pts.clone(), Stroke::solid(Color::rgb(110, 110, 110), 0.8), Tag::None);
        }
    }
}

/// What the marks of a column graph share.
struct Column<'a> {
    ctx: &'a Ctx<'a>,
    p: Plane<'a>,
    /// Half width of a column.
    half: f32,
}

/// The mark of one data set.
struct ColumnMark<'d> {
    /// Index of the plotted data set.
    i: usize,
    d: &'d Dist,
    fmt: &'d DataSetFormat,
    color: Color,
    tag: Tag,
    /// Category position, in pixels.
    c: f32,
    /// Pixel positions of zero and of the center value.
    base: f32,
    vc: f32,
    show_err: bool,
}

impl Column<'_> {
    /// Draws the mark of a data set in the style of the graph.
    fn mark(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let spec = self.ctx.spec;
        let (p, half, d, fmt, color, tag, c, vc) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c, m.vc);
        match spec.kind {
            GraphKind::ColumnBar | GraphKind::ColumnScatterBar => self.bar(dl, m),
            GraphKind::ColumnScatter => {
                self.dots(dl, m, half);
                p.line(
                    dl,
                    c - half * 0.6,
                    vc,
                    c + half * 0.6,
                    vc,
                    Stroke::solid(Color::BLACK, 1.5),
                    tag,
                );
                if m.show_err {
                    self.error_bar(dl, m, half * 0.3, fmt.error_bars.color.unwrap_or(Color::BLACK));
                }
            }
            GraphKind::ColumnBox => self.box_plot(dl, m),
            GraphKind::ColumnViolin => self.violin(dl, m),
            GraphKind::ColumnMeanError | GraphKind::ColumnBeforeAfter => self.mean_error(dl, m),
            GraphKind::ColumnFloatingBar => {
                bar(
                    dl,
                    p,
                    (c - half, c + half),
                    (p.valc(d.min), p.valc(d.max)),
                    &BarStyle {
                        color,
                        fill: fmt.fill.or(Some(color.lighten(0.5))),
                        pattern: fmt.pattern,
                        border: fmt.border_width,
                    },
                    tag,
                );
                p.line(dl, c - half, vc, c + half, vc, Stroke::solid(Color::BLACK, 1.5), tag);
            }
            GraphKind::ColumnLowHigh => {
                low_high(dl, p, (c, half), d, color, fmt.line.width, tag);
            }
            GraphKind::ColumnBoxViolin => self.box_violin(dl, m),
            GraphKind::ColumnRaincloud => self.raincloud(dl, m),
            GraphKind::NestedSuperPlot => self.superplot(dl, m),
            GraphKind::ColumnEstimation => {
                self.dots(dl, m, half * 0.8);
                p.line(
                    dl,
                    c - half * 0.5,
                    vc,
                    c + half * 0.5,
                    vc,
                    Stroke::solid(Color::BLACK, 1.5),
                    tag,
                );
            }
            _ => {}
        }
    }

    /// The values of the data set as points spread across `width` pixels on each side,
    /// with the individual format of each point.
    fn dots(&self, dl: &mut DisplayList, m: &ColumnMark<'_>, width: f32) {
        let (ctx, p) = (self.ctx, &self.p);
        let spec = ctx.spec;
        let (i, d, fmt, color, tag, c) = (m.i, m.d, m.fmt, m.color, m.tag, m.c);
        let ds = spec.datasets.get(i).map_or(usize::MAX, |d| d.dataset);
        let pix: Vec<f32> = d.values.iter().map(|v| p.valc(*v)).collect();
        let offs = dot_offsets(&pix, fmt.symbol_size, width, spec.scatter_style, i as u64 + 7);
        for (k, (v, o)) in pix.iter().zip(&offs).enumerate() {
            let (x, y) = p.pt(c + o, *v);
            let pf = d.rows.get(k).and_then(|&r| ctx.point(ds, r));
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

    /// The error bar of the data set, `half` pixels wide on each side, in `color`.
    fn error_bar(&self, dl: &mut DisplayList, m: &ColumnMark<'_>, half: f32, color: Color) {
        let (d, eb) = (m.d, &m.fmt.error_bars);
        error_bar(dl, &self.p, (m.c, half), (d.center, d.lo, d.hi), (eb, color), m.tag);
    }

    /// A bar from zero with its error bar; the points on top for scatter and bars, or when
    /// asked.
    fn bar(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let spec = self.ctx.spec;
        let (half, fmt, color, c) = (self.half, m.fmt, m.color, m.c);
        let fill = if spec.kind == GraphKind::ColumnScatterBar {
            fmt.fill.or(Some(color.lighten(0.6)))
        } else {
            fmt.fill.or(Some(color))
        };
        bar(
            dl,
            &self.p,
            (c - half, c + half),
            (m.base, m.vc),
            &BarStyle { color, fill, pattern: fmt.pattern, border: fmt.border_width },
            m.tag,
        );
        if m.show_err {
            self.error_bar(dl, m, half * 0.4, fmt.error_bars.color.unwrap_or(color));
        }
        if spec.kind == GraphKind::ColumnScatterBar || spec.show_points {
            self.dots(dl, m, half * 0.8);
        }
    }

    /// A box from the first to the third quartile, with the median, the whiskers and their
    /// caps, and the points beyond the whiskers (or every point, when asked).
    fn box_plot(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let (p, half, d, fmt, color, tag, c) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c);
        let st = Stroke::solid(color, fmt.border_width.max(1.0));
        let (q1, q3, med) = (p.valc(d.q1), p.valc(d.q3), p.valc(d.median));
        p.rect(
            dl,
            c - half,
            c + half,
            q1,
            q3,
            Some(fmt.fill.unwrap_or(color.lighten(0.75))),
            Some(st.clone()),
            tag,
        );
        p.line(dl, c - half, med, c + half, med, Stroke::solid(color, 2.0), tag);
        let (wl, wh) = (p.valc(d.wlo), p.valc(d.whi));
        p.line(dl, c, q1, c, wl, st.clone(), tag);
        p.line(dl, c, q3, c, wh, st.clone(), tag);
        p.line(dl, c - half * 0.4, wl, c + half * 0.4, wl, st.clone(), tag);
        p.line(dl, c - half * 0.4, wh, c + half * 0.4, wh, st.clone(), tag);
        if self.ctx.spec.show_points {
            self.dots(dl, m, half * 0.8);
        } else {
            for o in &d.outliers {
                let (x, y) = p.pt(c, p.valc(*o));
                symbol(dl, SymbolShape::Circle, x, y, 4.0, color, false, tag);
            }
        }
    }

    /// The density of the values (kernel estimate) mirrored on both sides, with lines at the
    /// median and the quartiles.
    fn violin(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let (p, half, d, fmt, color, tag, c) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c);
        if d.values.len() >= 2 {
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
            dl.push(
                Prim::Polygon {
                    points: poly,
                    fill: Some(fmt.fill.unwrap_or(color.lighten(0.6))),
                    stroke: Some(Stroke::solid(color, 1.0)),
                },
                tag,
            );
            p.line(
                dl,
                c - half * 0.5,
                p.valc(d.median),
                c + half * 0.5,
                p.valc(d.median),
                Stroke::solid(Color::BLACK, 1.5),
                tag,
            );
            for q in [d.q1, d.q3] {
                p.line(
                    dl,
                    c - half * 0.35,
                    p.valc(q),
                    c + half * 0.35,
                    p.valc(q),
                    Stroke::dashed(Color::BLACK, 1.0, variance_core::style::LineDash::Dash),
                    tag,
                );
            }
        }
        if self.ctx.spec.show_points {
            self.dots(dl, m, half * 0.5);
        }
    }

    /// Mean and error: a symbol at the center with its error bar; before-after graphs show
    /// every value instead.
    fn mean_error(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let spec = self.ctx.spec;
        let (p, half, d, fmt, color, tag, c) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c);
        if spec.kind == GraphKind::ColumnMeanError && m.show_err {
            self.error_bar(dl, m, half * 0.3, fmt.error_bars.color.unwrap_or(color));
        }
        if spec.kind == GraphKind::ColumnBeforeAfter {
            for v in &d.values {
                let (x, y) = p.pt(c, p.valc(*v));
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
        } else {
            let (x, y) = p.pt(c, m.vc);
            symbol_of(
                dl,
                fmt,
                fmt.symbol,
                x,
                y,
                fmt.symbol_size + 1.0,
                color,
                fmt.symbol_filled,
                tag,
            );
        }
    }

    /// A violin with a narrow box and whiskers inside.
    fn box_violin(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let (p, half, d, fmt, color, tag, c) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c);
        if let Some(poly) = violin_outline(p, c, half, d) {
            dl.push(
                Prim::Polygon {
                    points: poly,
                    fill: Some(fmt.fill.unwrap_or(color.lighten(0.6))),
                    stroke: Some(Stroke::solid(color, 1.0)),
                },
                tag,
            );
        }
        // A narrow box and whiskers inside the violin.
        let w = half * 0.16;
        let (q1, q3, med) = (p.valc(d.q1), p.valc(d.q3), p.valc(d.median));
        let st = Stroke::solid(Color::rgb(40, 40, 40), 1.0);
        p.line(dl, c, p.valc(d.wlo), c, q1, st.clone(), tag);
        p.line(dl, c, q3, c, p.valc(d.whi), st.clone(), tag);
        p.rect(dl, c - w, c + w, q1, q3, Some(Color::rgb(60, 60, 60)), Some(st), tag);
        p.line(dl, c - w, med, c + w, med, Stroke::solid(Color::WHITE, 1.5), tag);
    }

    /// Raincloud plot (Allen et al.): half-violin density on the right, slender box plot in the
    /// middle, and jittered raw values on the left.
    fn raincloud(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let (p, half, d, fmt, color, tag, c) =
            (&self.p, self.half, m.d, m.fmt, m.color, m.tag, m.c);
        // 1. Half-violin ("cloud") on the right side [c + 0.08*half .. c + half].
        if d.values.len() >= 2 {
            let span = (d.max - d.min).max(1e-12);
            let grid: Vec<f64> =
                (0..=60).map(|k| d.min - 0.1 * span + 1.2 * span * k as f64 / 60.0).collect();
            let dens = kde(&d.values, &grid);
            let dmax = dens.iter().copied().fold(0.0, f64::max).max(1e-300);
            let base_x = c + half * 0.08;
            let cloud_w = half * 0.92;
            let mut poly: Vec<(f32, f32)> = Vec::with_capacity(grid.len() + 2);
            poly.push(p.pt(base_x, p.valc(grid[0])));
            for (g, de) in grid.iter().zip(&dens) {
                poly.push(p.pt(base_x + cloud_w * (*de / dmax) as f32, p.valc(*g)));
            }
            poly.push(p.pt(base_x, p.valc(*grid.last().unwrap_or(&grid[0]))));
            dl.push(
                Prim::Polygon {
                    points: poly,
                    fill: Some(fmt.fill.unwrap_or(color.lighten(0.62))),
                    stroke: Some(Stroke::solid(color, 1.0)),
                },
                tag,
            );
        }
        // 2. Slender box plot ("umbrella") centered at c - 0.07*half.
        let bx = c - half * 0.07;
        let bw = half * 0.09;
        let (q1, q3, med) = (p.valc(d.q1), p.valc(d.q3), p.valc(d.median));
        let st = Stroke::solid(color, fmt.border_width.max(1.0));
        p.line(dl, bx, p.valc(d.wlo), bx, q1, st.clone(), tag);
        p.line(dl, bx, q3, bx, p.valc(d.whi), st.clone(), tag);
        p.rect(
            dl,
            bx - bw,
            bx + bw,
            q1,
            q3,
            Some(fmt.fill.unwrap_or(color.lighten(0.78))),
            Some(st),
            tag,
        );
        p.line(dl, bx - bw, med, bx + bw, med, Stroke::solid(color, 2.0), tag);
        // 3. Jittered individual measurements ("rain") on the left side.
        let rain_c = c - half * 0.60;
        let rain_w = half * 0.36;
        let ds = self.ctx.spec.datasets.get(m.i).map_or(usize::MAX, |ds| ds.dataset);
        let pix: Vec<f32> = d.values.iter().map(|v| p.valc(*v)).collect();
        let sym_size = (fmt.symbol_size * 0.82).max(2.6);
        let offs = dot_offsets(&pix, sym_size, rain_w, self.ctx.spec.scatter_style, m.i as u64 + 7);
        let rain_col = Color::rgba(color.r, color.g, color.b, 200);
        for (k, (v, o)) in pix.iter().zip(&offs).enumerate() {
            let (x, y) = p.pt(rain_c + o, *v);
            let pf = d.rows.get(k).and_then(|&r| self.ctx.point(ds, r));
            symbol_of(
                dl,
                fmt,
                pf.and_then(|pt| pt.symbol).unwrap_or(fmt.symbol),
                x,
                y,
                pf.and_then(|pt| pt.size).unwrap_or(sym_size),
                pf.and_then(|pt| pt.color).unwrap_or(rain_col),
                fmt.symbol_filled,
                tag,
            );
        }
    }

    /// `SuperPlot` (Lord et al., J Cell Biol 2020): individual technical measurements colored by
    /// biological replicate (subcolumn) behind biological-replicate means and the grand summary
    /// computed across replicate means.
    fn superplot(&self, dl: &mut DisplayList, m: &ColumnMark<'_>) {
        let (ctx, p, half, fmt, tag, c) = (self.ctx, &self.p, self.half, m.fmt, m.tag, m.c);
        let spec = ctx.spec;
        let Some(pds) = spec.datasets.get(m.i) else {
            return;
        };
        let table = ctx.table_of(pds);
        let Some(ds) = table.datasets.get(pds.dataset) else {
            return;
        };

        // Collect values per biological replicate (subcolumn).
        let mut tech_points: Vec<(usize, f64)> = Vec::new();
        let mut rep_means: Vec<(usize, f64)> = Vec::new();
        for (sub, col) in ds.subcolumns.iter().enumerate() {
            let vals: Vec<f64> = col.iter().filter_map(variance_core::table::Cell::num).collect();
            if vals.is_empty() {
                continue;
            }
            for &v in &vals {
                tech_points.push((sub, v));
            }
            let (rc, _, _) = summarize(&vals, spec.center, variance_core::graph::ErrorKind::None);
            if rc.is_finite() {
                rep_means.push((sub, rc));
            }
        }

        // Fall back to regular dot plot if there is only one subcolumn.
        if ds.subcolumns.len() <= 1 || rep_means.is_empty() {
            self.dots(dl, m, half);
            p.line(
                dl,
                c - half * 0.55,
                m.vc,
                c + half * 0.55,
                m.vc,
                Stroke::solid(Color::BLACK, 1.8),
                tag,
            );
            if m.show_err {
                self.error_bar(dl, m, half * 0.3, fmt.error_bars.color.unwrap_or(Color::BLACK));
            }
            return;
        }

        // 1. Background cloud: technical measurements colored and shaped by biological replicate.
        let tech_pix: Vec<f32> = tech_points.iter().map(|&(_, v)| p.valc(v)).collect();
        let tech_size = (fmt.symbol_size * 0.72).max(2.6);
        let tech_offs =
            dot_offsets(&tech_pix, tech_size, half * 0.85, spec.scatter_style, m.i as u64 + 19);
        for (&(sub, _), (&vp, &off)) in tech_points.iter().zip(tech_pix.iter().zip(&tech_offs)) {
            let base_col = ctx.scheme.color(sub);
            let light = base_col.lighten(0.32);
            let fill_col = Color::rgba(light.r, light.g, light.b, 185);
            let shape = SUPERPLOT_SHAPES[sub % SUPERPLOT_SHAPES.len()];
            let (x, y) = p.pt(c + off, vp);
            symbol_with(dl, shape, x, y, tech_size, fill_col, true, base_col, 0.4, tag);
        }

        // 2. Grand summary & error bar computed across the N biological replicate means.
        let mean_vals: Vec<f64> = rep_means.iter().map(|&(_, v)| v).collect();
        let (grand, lo, hi) = summarize(&mean_vals, spec.center, spec.error_kind);
        let summary_col = fmt.error_bars.color.unwrap_or(Color::BLACK);
        if grand.is_finite() {
            let vg = p.valc(grand);
            p.line(
                dl,
                c - half * 0.52,
                vg,
                c + half * 0.52,
                vg,
                Stroke::solid(summary_col, 1.8),
                tag,
            );
            if m.show_err && lo.is_finite() && hi.is_finite() {
                error_bar(
                    dl,
                    p,
                    (c, half * 0.28),
                    (grand, lo, hi),
                    (&fmt.error_bars, summary_col),
                    tag,
                );
            }
        }

        // 3. Foreground: large bold symbols for each biological replicate mean.
        let rep_size = (fmt.symbol_size * 1.45).max(7.2);
        let rep_pix: Vec<f32> = rep_means.iter().map(|&(_, v)| p.valc(v)).collect();
        let rep_offs = dot_offsets(
            &rep_pix,
            rep_size,
            half * 0.46,
            variance_core::graph::ScatterStyle::Standard,
            m.i as u64 + 97,
        );
        for (&(sub, _), (&vp, &off)) in rep_means.iter().zip(rep_pix.iter().zip(&rep_offs)) {
            let rep_col = ctx.scheme.color(sub);
            let shape = SUPERPLOT_SHAPES[sub % SUPERPLOT_SHAPES.len()];
            let (x, y) = p.pt(c + off, vp);
            symbol_with(dl, shape, x, y, rep_size, rep_col, true, Color::BLACK, 1.05, tag);
        }
    }
}

/// Gardner-Altman estimation plot: difference of means with its 95 % CI on a floating
/// axis aligned with the mean of the first group.
fn draw_estimation(dl: &mut DisplayList, ctx: &Ctx<'_>, p: &Plane<'_>, a: &Dist, b: &Dist) {
    let diff = b.center - a.center;
    let (na, nb) = (a.values.len() as f64, b.values.len() as f64);
    if na < 2.0 || nb < 2.0 {
        return;
    }
    let va = variance_stats::descriptive::variance(&a.values);
    let vb = variance_stats::descriptive::variance(&b.values);
    let df = na + nb - 2.0;
    let se = (((na - 1.0) * va + (nb - 1.0) * vb) / df * (1.0 / na + 1.0 / nb)).sqrt();
    let tcrit = variance_stats::dist::StudentT::new(df).quantile(0.975);
    let x = p.cat(2.0) - p.width() * 0.2;
    let fg = ctx.spec.foreground;
    let to = |d: f64| p.valc(a.center + d);
    dl.line(
        (p.cat(0.0), to(0.0)),
        (x + 30.0, to(0.0)),
        Stroke::dashed(Color::rgb(120, 120, 120), 0.75, variance_core::style::LineDash::Dot),
        Tag::None,
    );
    dl.line(
        (p.cat(1.0), to(diff)),
        (x + 30.0, to(diff)),
        Stroke::dashed(Color::rgb(120, 120, 120), 0.75, variance_core::style::LineDash::Dot),
        Tag::None,
    );
    dl.line(
        (x, to(diff - tcrit * se)),
        (x, to(diff + tcrit * se)),
        Stroke::solid(fg, 1.5),
        Tag::None,
    );
    symbol(dl, SymbolShape::Circle, x, to(diff), 7.0, fg, true, Tag::None);
    // Floating axis.
    let ax = x + 30.0;
    let lo = diff.min(0.0) - tcrit * se;
    let hi = diff.max(0.0) + tcrit * se;
    dl.line((ax, to(lo)), (ax, to(hi)), Stroke::solid(fg, 1.0), Tag::None);
    let step = crate::scale::nice_step(hi - lo, 4.0);
    let mut v = (lo / step).ceil() * step;
    while v <= hi + 1e-9 {
        dl.line((ax, to(v)), (ax + 4.0, to(v)), Stroke::solid(fg, 1.0), Tag::None);
        dl.text(
            ax + 6.0,
            to(v),
            variance_core::format::format_sig(v, 3),
            ctx.font(9.0),
            fg,
            HAlign::Left,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
        v += step;
    }
    dl.text(
        ax + 2.0,
        to(hi) - 6.0,
        "Difference",
        ctx.font(9.0),
        fg,
        HAlign::Center,
        VAlign::Bottom,
        0.0,
        Tag::None,
    );
}
