//! Grouped graphs: interleaved, stacked and separated bars, scatter plots, boxes, violins
//! and areas.

use super::{
    BarStyle, Plane, bar, dot_offsets, error_bar, is_horizontal, low_high, separated, superimposed,
    symbol, symbol_of, violin_outline,
};
use crate::display::{DisplayList, Prim, Stroke, Tag};
use crate::graph::{Axes, Ctx};
use crate::series::{Dist, GroupedSet, grouped_dists_in};
use variance_core::graph::{DataSetFormat, GraphKind, SeriesPlacement};
use variance_core::style::Color;

/// Draws a grouped graph: a mark for each row of each data set, then the lines, areas and
/// replicate lines that join them.
pub(super) fn draw_grouped(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes) {
    let spec = ctx.spec;
    let p = Plane { axes, horizontal: is_horizontal(spec) };
    let (rows, sets) = grouped_dists_in(Some(ctx.project), ctx.table, spec);
    let n = sets.len().max(1);
    let cw = p.width();
    let group_w = cw * spec.bar_width;
    let bw = group_w / n as f32;
    let base = p.valc(0.0);
    let mut g = Grouped {
        ctx,
        p,
        // Transposed graphs have one set per row, possibly more than the plotted data sets.
        default_format: DataSetFormat::default(),
        n_rows: rows.len(),
        group_w,
        bw,
        base,
        stack_pos: vec![0.0f64; rows.len()],
        stack_neg: vec![0.0f64; rows.len()],
        line_pts: vec![Vec::new(); sets.len()],
        area_pts: vec![Vec::new(); sets.len()],
        rep_pts: vec![Vec::new(); sets.len()],
    };
    for (k, (i, _, dists)) in sets.iter().enumerate() {
        for (r, d) in dists.iter().enumerate() {
            if d.center.is_finite() {
                g.mark(dl, (k, *i), r, d);
            }
        }
    }
    match spec.kind {
        GraphKind::GroupedArea => g.areas(dl, &sets),
        GraphKind::GroupedReplicatesConnected => g.replicate_lines(dl, &sets),
        GraphKind::GroupedPointsLines => g.points_lines(dl, &sets),
        _ => {}
    }
}

/// The state of a grouped graph being drawn.
struct Grouped<'a> {
    ctx: &'a Ctx<'a>,
    p: Plane<'a>,
    /// Format of the sets that have no plotted data set (transposed graphs).
    default_format: DataSetFormat,
    n_rows: usize,
    /// Width of a group of bars, and of one bar of the group.
    group_w: f32,
    bw: f32,
    /// Pixel position of the value zero.
    base: f32,
    /// Running tops of the positive and negative stacks of each row.
    stack_pos: Vec<f64>,
    stack_neg: Vec<f64>,
    /// Points of each set joined by a line (points and lines, areas).
    line_pts: Vec<Vec<(f32, f32)>>,
    /// Areas: (category position, value position) of each point.
    area_pts: Vec<Vec<(f32, f32)>>,
    /// Repeated measures: the points of each replicate of each set.
    rep_pts: Vec<Vec<Vec<(f32, f32)>>>,
}

/// The mark of one row of one data set.
struct Mark<'d> {
    /// Rank of the set among those drawn.
    k: usize,
    /// Row.
    r: usize,
    d: &'d Dist,
    fmt: &'d DataSetFormat,
    /// Color, after the individual format of the point.
    color: Color,
    /// The individual format of the point sets its color.
    point_color: bool,
    tag: Tag,
    /// Category position (pixels) and half width of the mark.
    c: f32,
    half: f32,
    /// Pixel position of the center value.
    vc: f32,
    show_err: bool,
}

impl Grouped<'_> {
    /// The format of the plotted data set `i`, or the default one.
    fn format_of(&self, i: usize) -> &DataSetFormat {
        self.ctx.spec.datasets.get(i).map_or(&self.default_format, |d| &d.format)
    }

    /// Places the mark of row `r` of the set of rank `k` (data set `i`) and draws it.
    fn mark(&mut self, dl: &mut DisplayList, (k, i): (usize, usize), r: usize, d: &Dist) {
        let (ctx, p) = (self.ctx, &self.p);
        let spec = ctx.spec;
        let default_format = DataSetFormat::default();
        let fmt = spec.datasets.get(i).map_or(&default_format, |d| &d.format);
        let eb = &fmt.error_bars;
        let show_err = eb.show && spec.error_kind != variance_core::graph::ErrorKind::None;
        // Individual format of this bar or point (Format Points).
        let pf = d.cell.and_then(|(ds, row)| ctx.point(ds, row));
        let color = pf.and_then(|p| p.color).unwrap_or(ctx.color(i));
        let placement = spec.datasets.get(i).map_or(SeriesPlacement::Auto, |d| d.placement);
        let stacked_here =
            spec.kind == GraphKind::GroupedStacked || placement == SeriesPlacement::Stacked;
        let super_here =
            superimposed(spec.kind) || stacked_here || placement == SeriesPlacement::Superimposed;
        let c = if separated(spec.kind) && placement == SeriesPlacement::Auto {
            p.cat((k * self.n_rows + r) as f64)
        } else if super_here {
            p.cat(r as f64)
        } else {
            p.cat(r as f64) - self.group_w / 2.0 + self.bw * (k as f32 + 0.5)
        };
        let half = if (separated(spec.kind) && placement == SeriesPlacement::Auto)
            || stacked_here
            || placement == SeriesPlacement::Superimposed
            || matches!(spec.kind, GraphKind::GroupedStacked | GraphKind::GroupedSuperimposed)
        {
            self.group_w / 2.0
        } else {
            self.bw / 2.0 * 0.92
        };
        let m = Mark {
            k,
            r,
            d,
            fmt,
            color,
            point_color: pf.is_some_and(|p| p.color.is_some()),
            tag: Tag::DataSet(i),
            c,
            half,
            vc: p.valc(d.center),
            show_err,
        };
        if stacked_here {
            self.stacked(dl, &m);
            return;
        }
        match spec.kind {
            GraphKind::GroupedInterleaved | GraphKind::GroupedSeparated => self.bar(dl, &m),
            GraphKind::GroupedStacked => self.stacked(dl, &m),
            GraphKind::GroupedScatter
            | GraphKind::GroupedScatterBars
            | GraphKind::GroupedSuperimposed
            | GraphKind::GroupedSeparatedScatter => self.scatter(dl, &m),
            GraphKind::GroupedPointsLines => {
                if m.show_err {
                    error_bar(
                        dl,
                        &self.p,
                        (m.c, 4.0),
                        (d.center, d.lo, d.hi),
                        (eb, eb.color.unwrap_or(color)),
                        m.tag,
                    );
                }
                self.line_pts[k].push(self.p.pt(m.c, m.vc));
            }
            GraphKind::GroupedLowHigh => {
                low_high(dl, &self.p, (m.c, m.half), d, color, fmt.line.width, m.tag);
            }
            GraphKind::GroupedViolin => self.violin(dl, &m),
            GraphKind::GroupedArea => {
                self.area_pts[k].push((m.c, m.vc));
                self.line_pts[k].push(self.p.pt(m.c, m.vc));
            }
            GraphKind::GroupedReplicatesConnected => self.replicates(&m),
            GraphKind::GroupedBox => self.box_plot(dl, &m),
            _ => {}
        }
    }

    /// A bar from zero, with its error bar and, when asked, its points.
    fn bar(&self, dl: &mut DisplayList, m: &Mark<'_>) {
        let (p, d, fmt, color, tag, c, half) = (&self.p, m.d, m.fmt, m.color, m.tag, m.c, m.half);
        let eb = &fmt.error_bars;
        bar(
            dl,
            p,
            (c - half, c + half),
            (self.base, m.vc),
            &BarStyle {
                color,
                fill: if m.point_color { Some(color) } else { fmt.fill.or(Some(color)) },
                pattern: fmt.pattern,
                border: fmt.border_width,
            },
            tag,
        );
        if m.show_err {
            error_bar(
                dl,
                p,
                (c, half * 0.4),
                (d.center, d.lo, d.hi),
                (eb, eb.color.unwrap_or(Color::BLACK)),
                tag,
            );
        }
        if self.ctx.spec.show_points {
            for v in &d.values {
                let (x, y) = p.pt(c, p.valc(*v));
                symbol(dl, fmt.symbol, x, y, fmt.symbol_size * 0.8, Color::BLACK, false, tag);
            }
        }
    }

    /// A segment of the stack of the row: above the positive values, below the negative
    /// ones.
    fn stacked(&mut self, dl: &mut DisplayList, m: &Mark<'_>) {
        let (d, r) = (m.d, m.r);
        let (lo, hi) = if d.center >= 0.0 {
            let lo = self.stack_pos[r];
            self.stack_pos[r] += d.center;
            (lo, self.stack_pos[r])
        } else {
            let lo = self.stack_neg[r];
            self.stack_neg[r] += d.center;
            (lo, self.stack_neg[r])
        };
        let p = &self.p;
        bar(
            dl,
            p,
            (m.c - m.half, m.c + m.half),
            (p.valc(lo), p.valc(hi)),
            &BarStyle {
                color: m.color,
                fill: m.fmt.fill.or(Some(m.color)),
                pattern: m.fmt.pattern,
                border: m.fmt.border_width,
            },
            m.tag,
        );
    }

    /// The points of the row spread across the mark, with a line at the center, its error
    /// bar and, for scatter and bars, a bar behind them.
    fn scatter(&self, dl: &mut DisplayList, m: &Mark<'_>) {
        let spec = self.ctx.spec;
        let (p, d, fmt, color, tag, c, half, vc) =
            (&self.p, m.d, m.fmt, m.color, m.tag, m.c, m.half, m.vc);
        let eb = &fmt.error_bars;
        if spec.kind == GraphKind::GroupedScatterBars {
            bar(
                dl,
                p,
                (c - half, c + half),
                (self.base, vc),
                &BarStyle {
                    color,
                    fill: Some(fmt.fill.unwrap_or(color.lighten(0.55))),
                    pattern: fmt.pattern,
                    border: fmt.border_width,
                },
                tag,
            );
        }
        let pix: Vec<f32> = d.values.iter().map(|v| p.valc(*v)).collect();
        let offs =
            dot_offsets(&pix, fmt.symbol_size, half, spec.scatter_style, (m.k * 31 + m.r) as u64);
        for (v, o) in pix.iter().zip(&offs) {
            let (x, y) = p.pt(c + o, *v);
            symbol_of(dl, fmt, fmt.symbol, x, y, fmt.symbol_size, color, fmt.symbol_filled, tag);
        }
        p.line(dl, c - half * 0.7, vc, c + half * 0.7, vc, Stroke::solid(Color::BLACK, 1.5), tag);
        if m.show_err {
            let style = (eb, eb.color.unwrap_or(Color::BLACK));
            error_bar(dl, p, (c, half * 0.3), (d.center, d.lo, d.hi), style, tag);
        }
    }

    /// The outline of the distribution of the row, with a line at its median.
    fn violin(&self, dl: &mut DisplayList, m: &Mark<'_>) {
        let (p, d, color, c, half) = (&self.p, m.d, m.color, m.c, m.half);
        if let Some(poly) = violin_outline(p, c, half, d) {
            dl.push(
                Prim::Polygon {
                    points: poly,
                    fill: Some(m.fmt.fill.unwrap_or(color.lighten(0.6))),
                    stroke: Some(Stroke::solid(color, 1.0)),
                },
                m.tag,
            );
        }
        let med = p.valc(d.median);
        p.line(
            dl,
            c - half * 0.5,
            med,
            c + half * 0.5,
            med,
            Stroke::solid(Color::BLACK, 1.5),
            m.tag,
        );
    }

    /// Collects the replicates of the row, subcolumn by subcolumn, for the lines that join
    /// each replicate across the rows.
    fn replicates(&mut self, m: &Mark<'_>) {
        let (ctx, d) = (self.ctx, m.d);
        // The replicates of the row, subcolumn by subcolumn.
        let values: Vec<Option<f64>> = match d.cell {
            Some((ds, row)) => {
                let n = ctx.table.datasets.get(ds).map_or(0, |x| x.subcolumns.len());
                (0..n).map(|s| ctx.table.value(ds, s, row)).collect()
            }
            None => d.values.iter().map(|v| Some(*v)).collect(),
        };
        let k = m.k;
        if self.rep_pts[k].len() < values.len() {
            self.rep_pts[k].resize(values.len(), Vec::new());
        }
        for (s, v) in values.iter().enumerate() {
            if let Some(v) = v.filter(|v| v.is_finite()) {
                let pt = self.p.pt(m.c, self.p.valc(v));
                self.rep_pts[k][s].push(pt);
            }
        }
    }

    /// A box from the first to the third quartile, with the median and the whiskers.
    fn box_plot(&self, dl: &mut DisplayList, m: &Mark<'_>) {
        let (p, d, color, tag, c, half) = (&self.p, m.d, m.color, m.tag, m.c, m.half);
        let st = Stroke::solid(color, m.fmt.border_width.max(1.0));
        let fill = m.fmt.fill.unwrap_or(color.lighten(0.7));
        let (q1, q3, med) = (p.valc(d.q1), p.valc(d.q3), p.valc(d.median));
        p.rect(dl, c - half, c + half, q1, q3, Some(fill), Some(st.clone()), tag);
        p.line(dl, c - half, med, c + half, med, Stroke::solid(color, 2.0), tag);
        p.line(dl, c, q1, c, p.valc(d.wlo), st.clone(), tag);
        p.line(dl, c, q3, c, p.valc(d.whi), st, tag);
    }

    /// The area under the line of each set, the line and its symbols.
    fn areas(&self, dl: &mut DisplayList, sets: &[GroupedSet]) {
        let (ctx, p) = (self.ctx, &self.p);
        for (k, (i, _, _)) in sets.iter().enumerate() {
            let fmt = self.format_of(*i);
            let color = ctx.color(*i);
            let tag = Tag::DataSet(*i);
            let pts = &self.area_pts[k];
            if pts.len() >= 2 {
                let mut poly = vec![p.pt(pts[0].0, self.base)];
                poly.extend(pts.iter().map(|&(c, v)| p.pt(c, v)));
                poly.push(p.pt(pts[pts.len() - 1].0, self.base));
                let fill = fmt.fill.unwrap_or(color.with_alpha(70));
                dl.push(Prim::Polygon { points: poly, fill: Some(fill), stroke: None }, tag);
            }
            if fmt.line.show {
                dl.polyline(
                    self.line_pts[k].clone(),
                    Stroke::dashed(fmt.line.color.unwrap_or(color), fmt.line.width, fmt.line.dash),
                    tag,
                );
            }
            if fmt.show_symbols {
                for &(x, y) in &self.line_pts[k] {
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
        }
    }

    /// The line that joins each replicate of each set across the rows, with its symbols.
    fn replicate_lines(&self, dl: &mut DisplayList, sets: &[GroupedSet]) {
        let ctx = self.ctx;
        for (k, (i, _, _)) in sets.iter().enumerate() {
            let fmt = self.format_of(*i);
            let color = ctx.color(*i);
            let tag = Tag::DataSet(*i);
            for pts in &self.rep_pts[k] {
                if fmt.line.show {
                    dl.polyline(
                        pts.clone(),
                        Stroke::dashed(
                            fmt.line.color.unwrap_or(color),
                            fmt.line.width,
                            fmt.line.dash,
                        ),
                        tag,
                    );
                }
                if fmt.show_symbols {
                    for &(x, y) in pts {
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
            }
        }
    }

    /// The line through the centers of each set, with its symbols.
    fn points_lines(&self, dl: &mut DisplayList, sets: &[GroupedSet]) {
        let ctx = self.ctx;
        for (k, (i, _, _)) in sets.iter().enumerate() {
            let fmt = self.format_of(*i);
            let color = ctx.color(*i);
            if fmt.line.show {
                dl.polyline(
                    self.line_pts[k].clone(),
                    Stroke::dashed(fmt.line.color.unwrap_or(color), fmt.line.width, fmt.line.dash),
                    Tag::DataSet(*i),
                );
            }
            if !fmt.show_symbols {
                continue;
            }
            for &(x, y) in &self.line_pts[k] {
                symbol_of(
                    dl,
                    fmt,
                    fmt.symbol,
                    x,
                    y,
                    fmt.symbol_size,
                    color,
                    fmt.symbol_filled,
                    Tag::DataSet(*i),
                );
            }
        }
    }
}
