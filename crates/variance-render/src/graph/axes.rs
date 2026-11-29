//! The axes of a graph: grid lines, axis lines, ticks and their labels, axis titles.

use super::{Area, Axes, Ctx};
use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::metrics::text_width;
use crate::scale::{Scale, Tick, ticks};
use variance_core::graph::{Axis, FrameStyle, TickDirection, TimeLabels};
use variance_core::style::Color;

/// Grid lines at the major (and, when asked, minor) ticks of both axes, behind the data.
pub(super) fn draw_grid(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    axes: &Axes,
    area: Area,
    horizontal: bool,
) {
    let spec = ctx.spec;
    let gs = &spec.grid_style;
    let grid_color = gs.color.unwrap_or(Color::rgb(220, 220, 220));
    let major_stroke = Stroke::dashed(grid_color, gs.width, gs.dash);
    // Minor lines: thinner and lighter.
    let minor_stroke = Stroke::dashed(
        gs.color.map_or(Color::rgb(238, 238, 238), |c| c.lighten(0.5)),
        gs.width * 0.7,
        gs.dash,
    );
    let (val_axis, val_scale) =
        if horizontal { (&spec.y_axis, &axes.x) } else { (&spec.y_axis, &axes.y) };
    let draw_val = |dl: &mut DisplayList, v: f64, major: bool| {
        let Some(p) = val_scale.to_px(v) else { return };
        let st = if major { major_stroke.clone() } else { minor_stroke.clone() };
        if horizontal {
            dl.line((p, area.y), (p, area.bottom()), st, Tag::None);
        } else {
            dl.line((area.x, p), (area.right(), p), st, Tag::None);
        }
    };
    if val_axis.grid || val_axis.minor_grid {
        for t in ticks(val_scale, val_axis, false) {
            if (t.major && val_axis.grid) || (!t.major && val_axis.minor_grid) {
                draw_val(dl, t.value, t.major);
            }
        }
    }
    if !spec.kind.is_categorical() && spec.x_axis.grid {
        for t in ticks(&axes.x, &spec.x_axis, false).into_iter().filter(|t| t.major) {
            if let Some(p) = axes.x.to_px(t.value) {
                dl.line((p, area.y), (p, area.bottom()), major_stroke.clone(), Tag::None);
            }
        }
    }
    // Additional ticks with lines.
    for (axis, scale, vertical_line) in
        [(&spec.y_axis, &axes.y, false), (&spec.x_axis, &axes.x, true)]
    {
        for e in axis.extra.iter().filter(|e| e.line) {
            if let Some(p) = scale.to_px(e.value) {
                let st = Stroke::dashed(Color::rgb(120, 120, 120), 0.75, e.dash);
                if vertical_line {
                    dl.line((p, area.y), (p, area.bottom()), st, Tag::None);
                } else {
                    dl.line((area.x, p), (area.right(), p), st, Tag::None);
                }
            }
        }
    }
}

/// Ends of a tick `len` long in the direction asked, from the axis line outwards.
fn tick_marks(dir: TickDirection, len: f32) -> (f32, f32) {
    match dir {
        TickDirection::Out => (0.0, len),
        TickDirection::In => (-len, 0.0),
        TickDirection::Cross => (-len / 2.0, len / 2.0),
        TickDirection::None => (0.0, 0.0),
    }
}

/// Draws the axes: the bottom and left axes where the origin places them, the right Y axis, and the
/// frame.
pub(super) fn draw_axes(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    axes: &Axes,
    area: Area,
    horizontal: bool,
    angle: f32,
    fg: Color,
) {
    let spec = ctx.spec;
    let painter = AxisPainter {
        ctx,
        axes,
        area,
        horizontal,
        angle,
        fg,
        st: Stroke::solid(fg, spec.axis_width),
        offset: if spec.frame == FrameStyle::OffsetAxes { 6.0 } else { 0.0 },
    };
    let (bottom_axis, left_axis) =
        if horizontal { (&spec.y_axis, &spec.x_axis) } else { (&spec.x_axis, &spec.y_axis) };
    // The axes cross where the Frame and Origin settings place them (inside the plotting
    // area), at the bottom and on the left otherwise; their titles stay outside.
    let default_by = area.bottom() + painter.offset;
    let default_lx = area.x - painter.offset;
    let by = spec
        .x_axis_at
        .filter(|_| !horizontal)
        .and_then(|v| axes.y.to_px(v))
        .filter(|p| (area.y..=area.bottom()).contains(p))
        .unwrap_or(default_by);
    let lx = spec
        .y_axis_at
        .filter(|_| !horizontal && !spec.kind.is_categorical())
        .and_then(|v| axes.x.to_px(v))
        .filter(|p| (area.x..=area.right()).contains(p))
        .unwrap_or(default_lx);
    if bottom_axis.visible {
        painter.bottom_axis(dl, bottom_axis, (by, default_by));
    }
    if left_axis.visible {
        painter.left_axis(dl, left_axis, (lx, default_lx));
    }
    if let Some(s2) = &axes.y2 {
        painter.right_axis(dl, s2);
    }
    if matches!(spec.frame, FrameStyle::Frame | FrameStyle::FrameWithTicks) {
        painter.frame(dl);
    }
}

/// What the parts of the axes share.
struct AxisPainter<'a> {
    ctx: &'a Ctx<'a>,
    axes: &'a Axes,
    area: Area,
    /// Bars drawn horizontally: the bottom axis shows the values, the left one the
    /// categories.
    horizontal: bool,
    /// Angle of the labels of the bottom axis.
    angle: f32,
    /// Color of the axes and of their labels and titles, unless set apart.
    fg: Color,
    /// Stroke of the axis lines and ticks.
    st: Stroke,
    /// Distance between the axes and the plotting area (offset axes).
    offset: f32,
}

impl AxisPainter<'_> {
    /// The bottom axis at the height `by` (`default_by` without an origin set), with its
    /// ticks, labels and title.
    fn bottom_axis(&self, dl: &mut DisplayList, bottom_axis: &Axis, (by, default_by): (f32, f32)) {
        let (ctx, axes, area, horizontal, angle, fg) =
            (self.ctx, self.axes, self.area, self.horizontal, self.angle, self.fg);
        let spec = ctx.spec;
        let st = &self.st;
        let tag = if horizontal { Tag::YAxis } else { Tag::XAxis };
        draw_axis_line(
            dl,
            (area.x, by),
            (area.right(), by),
            (&axes.x.gaps_px(), true, bottom_axis.break_style),
            st.clone(),
            tag,
        );
        let (t0, t1) = tick_marks(bottom_axis.ticks, bottom_axis.tick_length);
        let font = ctx.styled(bottom_axis.font_size, &bottom_axis.label_font);
        let label_color = bottom_axis.label_font.color.unwrap_or(fg);
        let labels_y = by + t1.max(0.0) + 3.0;
        if spec.kind.is_categorical() && !horizontal {
            for (i, c) in axes.categories.iter().enumerate() {
                let Some(p) = axes.x.to_px(i as f64) else { continue };
                dl.line((p, by + t0), (p, by + t1), st.clone(), tag);
                let (ha, va) = if angle == 0.0 {
                    (HAlign::Center, VAlign::Top)
                } else {
                    (HAlign::Right, VAlign::Middle)
                };
                dl.text(
                    p,
                    labels_y + if angle == 0.0 { 0.0 } else { bottom_axis.font_size * 0.4 },
                    c.clone(),
                    font.clone(),
                    label_color,
                    ha,
                    va,
                    angle,
                    tag,
                );
            }
        } else {
            self.numeric_ticks(dl, bottom_axis, (by, t0, t1), labels_y, tag);
        }
        if !bottom_axis.title.is_empty() {
            let below = labels_y.max(default_by + t1.max(0.0) + 3.0);
            let ty =
                dl_height_hint(area, bottom_axis, angle, &axes.categories, ctx, horizontal) + below;
            let (dx, dy) = bottom_axis.title_offset;
            crate::richtext::draw(
                dl,
                area.x + area.w / 2.0 + dx,
                ty + dy,
                &bottom_axis.title,
                ctx.styled(bottom_axis.title_size, &bottom_axis.title_font),
                bottom_axis.title_font.color.unwrap_or(fg),
                HAlign::Center,
                VAlign::Top,
                0.0,
                Tag::AxisTitle(u8::from(horizontal)),
            );
        }
    }

    /// The left axis at `lx` (`default_lx` without an origin set), with its ticks, labels,
    /// extra ticks and title.
    fn left_axis(&self, dl: &mut DisplayList, left_axis: &Axis, (lx, default_lx): (f32, f32)) {
        let (ctx, axes, area, horizontal, fg) =
            (self.ctx, self.axes, self.area, self.horizontal, self.fg);
        let st = &self.st;
        let tag = if horizontal { Tag::XAxis } else { Tag::YAxis };
        draw_axis_line(
            dl,
            (lx, area.y),
            (lx, area.bottom()),
            (&axes.y.gaps_px(), false, left_axis.break_style),
            st.clone(),
            tag,
        );
        let (t0, t1) = tick_marks(left_axis.ticks, left_axis.tick_length);
        let font = ctx.styled(left_axis.font_size, &left_axis.label_font);
        let label_color = left_axis.label_font.color.unwrap_or(fg);
        let mut max_w: f32 = 0.0;
        if horizontal {
            for (i, c) in axes.categories.iter().enumerate() {
                let Some(p) = axes.y.to_px(i as f64) else { continue };
                dl.line((lx - t1, p), (lx - t0, p), st.clone(), tag);
                dl.text(
                    lx - t1.max(0.0) - 3.0,
                    p,
                    c.clone(),
                    font.clone(),
                    label_color,
                    HAlign::Right,
                    VAlign::Middle,
                    0.0,
                    tag,
                );
                max_w = max_w.max(text_width(c, &font));
            }
        } else {
            for t in ticks(&axes.y, left_axis, ctx.opts.true_minus) {
                let Some(p) = axes.y.to_px(t.value) else { continue };
                let len = if t.major { 1.0 } else { 0.5 };
                dl.line((lx - t1 * len, p), (lx - t0 * len, p), st.clone(), tag);
                if t.major {
                    dl.text(
                        lx - t1.max(0.0) - 3.0,
                        p,
                        t.label.clone(),
                        font.clone(),
                        label_color,
                        HAlign::Right,
                        VAlign::Middle,
                        0.0,
                        tag,
                    );
                    max_w = max_w.max(text_width(&t.label, &font));
                }
            }
            for e in &left_axis.extra {
                if let Some(p) = axes.y.to_px(e.value) {
                    let label = if e.text.is_empty() {
                        variance_core::format::format_general(e.value)
                    } else {
                        e.text.clone()
                    };
                    dl.text(
                        area.right() + 3.0,
                        p,
                        label,
                        font.clone(),
                        label_color,
                        HAlign::Left,
                        VAlign::Middle,
                        0.0,
                        tag,
                    );
                }
            }
        }
        if !left_axis.title.is_empty() {
            let x = lx.min(default_lx) - t1.max(0.0) - 6.0 - max_w - left_axis.title_size * 0.4;
            let (dx, dy) = left_axis.title_offset;
            crate::richtext::draw(
                dl,
                x + dx,
                area.y + area.h / 2.0 + dy,
                &left_axis.title,
                ctx.styled(left_axis.title_size, &left_axis.title_font),
                left_axis.title_font.color.unwrap_or(fg),
                HAlign::Center,
                VAlign::Bottom,
                90.0,
                Tag::AxisTitle(u8::from(!horizontal)),
            );
        }
    }

    /// The right Y axis, on the scale `s2`, with its ticks, labels and title.
    fn right_axis(&self, dl: &mut DisplayList, s2: &Scale) {
        let (ctx, area, fg) = (self.ctx, self.area, self.fg);
        let st = &self.st;
        let ax = &ctx.spec.y2_axis;
        let rx = area.right() + self.offset;
        dl.line((rx, area.y), (rx, area.bottom()), st.clone(), Tag::Y2Axis);
        let (t0, t1) = tick_marks(ax.ticks, ax.tick_length);
        let font = ctx.styled(ax.font_size, &ax.label_font);
        let label_color = ax.label_font.color.unwrap_or(fg);
        let mut max_w: f32 = 0.0;
        for t in ticks(s2, ax, ctx.opts.true_minus).into_iter().filter(|t| t.major) {
            let Some(p) = s2.to_px(t.value) else { continue };
            dl.line((rx + t0, p), (rx + t1, p), st.clone(), Tag::Y2Axis);
            dl.text(
                rx + t1.max(0.0) + 3.0,
                p,
                t.label.clone(),
                font.clone(),
                label_color,
                HAlign::Left,
                VAlign::Middle,
                0.0,
                Tag::Y2Axis,
            );
            max_w = max_w.max(text_width(&t.label, &font));
        }
        if !ax.title.is_empty() {
            let (dx, dy) = ax.title_offset;
            crate::richtext::draw(
                dl,
                rx + t1.max(0.0) + 8.0 + max_w + ax.title_size * 0.4 + dx,
                area.y + area.h / 2.0 + dy,
                &ax.title,
                ctx.styled(ax.title_size, &ax.title_font),
                ax.title_font.color.unwrap_or(fg),
                HAlign::Center,
                VAlign::Bottom,
                -90.0,
                Tag::AxisTitle(2),
            );
        }
    }

    /// The frame around the plotting area, with ticks inside its top and right sides when
    /// asked.
    fn frame(&self, dl: &mut DisplayList) {
        let (spec, axes, area) = (self.ctx.spec, self.axes, self.area);
        let st = &self.st;
        dl.line((area.x, area.y), (area.right(), area.y), st.clone(), Tag::None);
        if axes.y2.is_none() {
            dl.line((area.right(), area.y), (area.right(), area.bottom()), st.clone(), Tag::None);
        }
        if spec.frame == FrameStyle::FrameWithTicks && !self.horizontal {
            for t in ticks(&axes.y, &spec.y_axis, false).into_iter().filter(|t| t.major) {
                if let Some(p) = axes.y.to_px(t.value) {
                    dl.line((area.right() - 4.0, p), (area.right(), p), st.clone(), Tag::None);
                }
            }
            if !spec.kind.is_categorical() {
                for t in ticks(&axes.x, &spec.x_axis, false).into_iter().filter(|t| t.major) {
                    if let Some(p) = axes.x.to_px(t.value) {
                        dl.line((p, area.y), (p, area.y + 4.0), st.clone(), Tag::None);
                    }
                }
            }
        }
    }

    /// The ticks and labels of a numeric bottom axis, at the height `by` with ticks from
    /// `t0` to `t1`, and labels below `labels_y`; an X axis of dates or elapsed times is
    /// labelled with dates or times.
    fn numeric_ticks(
        &self,
        dl: &mut DisplayList,
        axis: &Axis,
        (by, t0, t1): (f32, f32, f32),
        labels_y: f32,
        tag: Tag,
    ) {
        let (ctx, scale, angle, st) = (self.ctx, &self.axes.x, self.angle, &self.st);
        let font = ctx.styled(axis.font_size, &axis.label_font);
        let fg = axis.label_font.color.unwrap_or(self.fg);
        let mut ts: Vec<Tick> = ticks(scale, axis, ctx.opts.true_minus);
        // An X axis of dates or elapsed times is numbered with dates or times.
        let t = ctx.table;
        if t.kind.has_x() && axis.time_labels != TimeLabels::Numbers {
            use variance_core::table::{XFormat, format_date, format_date_short, format_elapsed};
            match t.x_format {
                XFormat::Dates => {
                    let first =
                        t.x.iter()
                            .filter_map(variance_core::Cell::num)
                            .fold(f64::INFINITY, f64::min);
                    if first.is_finite() {
                        for tk in &mut ts {
                            let day = first + tk.value;
                            tk.label = match axis.time_labels {
                                TimeLabels::DayMonth => format_date_short(day, false),
                                TimeLabels::MonthYear => format_date_short(day, true),
                                _ => format_date(day),
                            };
                        }
                    }
                }
                XFormat::ElapsedTime => {
                    for tk in &mut ts {
                        tk.label = format_elapsed(tk.value);
                    }
                }
                _ => {}
            }
        }
        for t in ts {
            let Some(p) = scale.to_px(t.value) else { continue };
            let len = if t.major { 1.0 } else { 0.5 };
            dl.line((p, by + t0 * len), (p, by + t1 * len), st.clone(), tag);
            if t.major {
                let (ha, va) = if angle == 0.0 {
                    (HAlign::Center, VAlign::Top)
                } else {
                    (HAlign::Right, VAlign::Middle)
                };
                dl.text(p, labels_y, t.label, font.clone(), fg, ha, va, angle, tag);
            }
        }
        for e in &axis.extra {
            if let Some(p) = scale.to_px(e.value) {
                let label = if e.text.is_empty() {
                    variance_core::format::format_general(e.value)
                } else {
                    e.text.clone()
                };
                dl.text(
                    p,
                    labels_y - axis.font_size * 1.5 - 4.0,
                    label,
                    font.clone(),
                    fg,
                    HAlign::Center,
                    VAlign::Bottom,
                    0.0,
                    tag,
                );
            }
        }
    }
}

/// Height taken by the tick labels of the bottom axis (to place its title).
fn dl_height_hint(
    _area: Area,
    axis: &Axis,
    angle: f32,
    cats: &[String],
    ctx: &Ctx<'_>,
    horizontal: bool,
) -> f32 {
    let font = ctx.styled(axis.font_size, &axis.label_font);
    if angle == 0.0 {
        axis.font_size * 1.25
    } else {
        let w = if ctx.spec.kind.is_categorical() && !horizontal {
            cats.iter().map(|c| text_width(c, &font)).fold(0.0, f32::max)
        } else {
            axis.font_size * 3.0
        };
        w * angle.to_radians().sin() + axis.font_size * 1.2
    }
}

/// An axis line from `a` to `b` (left to right, or top to bottom), interrupted at each break
/// (pixel positions along the axis) and marked in the style chosen.
fn draw_axis_line(
    dl: &mut DisplayList,
    a: (f32, f32),
    b: (f32, f32),
    (gaps, along_x, style): (&[f32], bool, variance_core::graph::BreakStyle),
    st: Stroke,
    tag: Tag,
) {
    use variance_core::graph::BreakStyle;
    if gaps.is_empty() {
        dl.line(a, b, st, tag);
        return;
    }
    let d = 4.0;
    // A point at a position along the axis, shifted by `across` perpendicularly.
    let pt = |s: f32, across: f32| if along_x { (s, a.1 + across) } else { (a.0 + across, s) };
    let (start, end) = if along_x { (a.0, b.0) } else { (a.1, b.1) };
    let mut cuts = gaps.to_vec();
    cuts.sort_by(f32::total_cmp);
    if start > end {
        cuts.reverse();
    }
    let dir = if start > end { -1.0 } else { 1.0 };
    let mut from = start;
    for g in cuts {
        dl.line(pt(from, 0.0), pt(g - d * dir, 0.0), st.clone(), tag);
        from = g + d * dir;
        match style {
            BreakStyle::Slashes => {
                for o in [-d, d] {
                    // Strokes slanted the same way on both kinds of axes.
                    let (p, q) = if along_x {
                        (pt(g + o - 2.0, 4.0), pt(g + o + 2.0, -4.0))
                    } else {
                        (pt(g + o + 2.0, -4.0), pt(g + o - 2.0, 4.0))
                    };
                    dl.line(p, q, st.clone(), tag);
                }
            }
            BreakStyle::Zigzag => {
                let z = vec![
                    pt(g - d, 0.0),
                    pt(g - d / 2.0, -3.0),
                    pt(g, 3.0),
                    pt(g + d / 2.0, -3.0),
                    pt(g + d, 0.0),
                ];
                dl.polyline(z, st.clone(), tag);
            }
            BreakStyle::Gap => {}
        }
    }
    dl.line(pt(from, 0.0), pt(end, 0.0), st, tag);
}
