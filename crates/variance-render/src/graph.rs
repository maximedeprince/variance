//! Graph rendering: page layout (title, axes, legend, margins), axes and ticks, legends,
//! annotations; the data themselves are drawn by [`crate::kinds`].

use crate::display::{DisplayList, Font, HAlign, Tag, VAlign};
use crate::kinds;
use crate::metrics::text_width;
use crate::scale::{Scale, auto_range, ticks};
use variance_core::graph::{
    Axis, AxisScale, GraphKind, GraphSpec, LegendPosition, Setting, YAxisSide,
};
use variance_core::style::{Color, ColorScheme, SymbolShape, scheme_by_name};
use variance_core::table::TableKind;
use variance_core::{DataTable, Project, ResultBook, SheetId};

mod annotations;
mod axes;
mod legend;

pub use annotations::{draw_annotation, embedded_cells, resolve_hooks};
use axes::{draw_axes, draw_grid};
use legend::draw_legend;

/// Rendering options.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    /// Use a true minus sign in tick labels.
    pub true_minus: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self { true_minus: true }
    }
}

/// Plotting area in canvas coordinates.
#[derive(Debug, Clone, Copy)]
pub struct Area {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

impl Area {
    /// Right edge.
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    /// Bottom edge.
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

/// A legend entry.
#[derive(Debug, Clone)]
pub struct LegendEntry {
    /// Label.
    pub label: String,
    /// Color.
    pub color: Color,
    /// Symbol (None = filled swatch).
    pub symbol: Option<SymbolShape>,
    /// Draw a line sample.
    pub line: bool,
    /// Tag of the represented element.
    pub tag: Tag,
    /// Filled (or open) symbol.
    pub filled: bool,
    /// Border of the symbol: color and thickness (`None` = its color, 1 point).
    pub border: Option<(Color, f32)>,
    /// Color and thickness of the line sample (`None` = its color, 1.5 points).
    pub line_style: Option<(Color, f32)>,
}

impl Default for LegendEntry {
    fn default() -> Self {
        Self {
            label: String::new(),
            color: Color::BLACK,
            symbol: None,
            line: false,
            tag: Tag::Legend,
            filled: true,
            border: None,
            line_style: None,
        }
    }
}

/// Everything the data painters need.
pub struct Ctx<'a> {
    /// Project (for results and info constants).
    pub project: &'a Project,
    /// Graph specification.
    pub spec: &'a GraphSpec,
    /// Source table.
    pub table: &'a DataTable,
    /// Color scheme.
    pub scheme: ColorScheme,
    /// Font family.
    pub family: String,
    /// Options.
    pub opts: RenderOptions,
    /// Individual formats of points and bars of the source (Format Points).
    pub points: Vec<variance_core::table::PointFormat>,
}

impl<'a> Ctx<'a> {
    /// Individual format of the point (data set of the table, row), if any.
    pub fn point(&self, dataset: usize, row: usize) -> Option<&variance_core::table::PointFormat> {
        self.points.iter().find(|p| p.dataset == dataset && p.row == row)
    }

    /// Color of plotted data set `i`.
    pub fn color(&self, i: usize) -> Color {
        self.spec
            .datasets
            .get(i)
            .and_then(|d| d.format.color)
            .unwrap_or_else(|| self.scheme.color(i))
    }

    /// Font of a given size.
    pub fn font(&self, size: f32) -> Font {
        Font::new(&self.family, size)
    }

    /// Font of a text with its typeface (Font dialog).
    pub fn styled(&self, size: f32, f: &variance_core::graph::TextFont) -> Font {
        let mut font = Font::new(f.family.as_deref().unwrap_or(&self.family), size);
        font.bold = f.bold;
        font.italic = f.italic;
        font
    }

    /// Results book of a sheet.
    pub fn book(&self, id: SheetId) -> Option<&ResultBook> {
        self.project.sheet(id)?.as_results()?.book.as_ref()
    }

    /// Resolves the table holding plotted data set `d` (falling back to the primary table).
    pub fn table_of(&self, d: &variance_core::graph::PlottedDataSet) -> &'a DataTable {
        d.source.and_then(|id| self.project.table(id, d.source_output)).unwrap_or(self.table)
    }
}

/// What the data painters report back for the axes.
#[derive(Debug, Clone, Default)]
pub struct Extent {
    /// X data range (numeric axes).
    pub x: (f64, f64),
    /// Left Y range.
    pub y: (f64, f64),
    /// Right Y range.
    pub y2: (f64, f64),
    /// Category labels when X is categorical.
    pub categories: Vec<String>,
    /// Whether the value axis should include zero.
    pub include_zero: bool,
    /// Extra space above data for brackets (fraction of the range).
    pub headroom: f64,
}

impl Extent {
    /// Widens the X range to `v` (finite values only).
    pub(crate) fn add_x(&mut self, v: f64) {
        if v.is_finite() {
            self.x = (self.x.0.min(v), self.x.1.max(v));
        }
    }

    /// Widens the range of the left Y axis, or of the right one, to `v` (finite values only).
    pub(crate) fn add_y(&mut self, v: f64, right: bool) {
        if v.is_finite() {
            let r = if right { &mut self.y2 } else { &mut self.y };
            *r = (r.0.min(v), r.1.max(v));
        }
    }

    /// An extent with no data yet.
    pub(crate) fn empty() -> Self {
        Self {
            x: (f64::INFINITY, f64::NEG_INFINITY),
            y: (f64::INFINITY, f64::NEG_INFINITY),
            y2: (f64::INFINITY, f64::NEG_INFINITY),
            ..Default::default()
        }
    }
}

/// Scales of a cartesian graph.
pub struct Axes {
    /// Horizontal scale (numeric or category index).
    pub x: Scale,
    /// Left Y scale.
    pub y: Scale,
    /// Right Y scale.
    pub y2: Option<Scale>,
    /// Categories (empty for numeric X).
    pub categories: Vec<String>,
}

/// Renders a graph sheet of a project.
pub fn render_graph(project: &Project, id: SheetId, opts: RenderOptions) -> DisplayList {
    match project.sheet(id).and_then(|s| s.as_graph()) {
        Some(spec) => render_spec(project, spec, opts),
        None => placeholder("Graph not found"),
    }
}

/// A small page that shows `msg` instead of a graph.
fn placeholder(msg: &str) -> DisplayList {
    let mut dl = DisplayList::new(300.0, 200.0, Some(Color::WHITE));
    dl.text(
        150.0,
        100.0,
        msg,
        Font::new("Arial", 12.0),
        Color::rgb(120, 120, 120),
        HAlign::Center,
        VAlign::Middle,
        0.0,
        Tag::None,
    );
    dl
}

/// Range of an axis: its own when set by hand, or else the data `range` widened by `headroom` and
/// rounded by [`auto_range`] (from zero when `include_zero`).
fn resolve_axis(axis: &Axis, range: (f64, f64), include_zero: bool, headroom: f64) -> (f64, f64) {
    if !axis.auto_range {
        return (axis.min, axis.max);
    }
    let (mut lo, mut hi) = if range.0.is_finite() { range } else { (0.0, 1.0) };
    if headroom > 0.0 {
        let span = (hi - lo).abs().max(hi.abs() * 0.1).max(1e-12);
        hi += span * headroom;
    }
    if axis.scale != AxisScale::Linear {
        lo = if lo > 0.0 { lo } else { f64::NAN };
    }
    auto_range(axis.scale, lo, hi, include_zero)
}

/// Drawing context of a graph (`None` when its data are not available).
fn context<'a>(project: &'a Project, spec: &'a GraphSpec, opts: RenderOptions) -> Option<Ctx<'a>> {
    let table = project.table(spec.source, spec.source_output)?;
    let scheme = project
        .color_schemes
        .iter()
        .find(|s| s.name == spec.color_scheme)
        .cloned()
        .unwrap_or_else(|| scheme_by_name(&spec.color_scheme));
    let points = match project.sheet(spec.source).map(|s| &s.content) {
        Some(variance_core::SheetContent::Results(r)) => {
            let output = spec.source_output.unwrap_or(0);
            r.point_formats.iter().filter(|(o, _)| *o == output).map(|(_, p)| p.clone()).collect()
        }
        _ => table.point_formats.clone(),
    };
    Some(Ctx { project, spec, table, scheme, family: spec.font_family.clone(), opts, points })
}

/// Ranges shown by the X, left Y and right Y axes of a graph, once the automatic ranges are
/// resolved (`None` for an axis of categories or an axis that is not drawn).
pub fn shown_ranges(project: &Project, spec: &GraphSpec) -> [Option<(f64, f64)>; 3] {
    let Some(ctx) = context(project, spec, RenderOptions::default()) else { return [None; 3] };
    if !spec.kind.has_axes() {
        return [None; 3];
    }
    let ext = kinds::extent(&ctx);
    let horizontal = kinds::is_horizontal(spec);
    let x = (!spec.kind.is_categorical() && !horizontal)
        .then(|| resolve_axis(&spec.x_axis, ext.x, false, 0.0));
    let y = Some(resolve_axis(&spec.y_axis, ext.y, ext.include_zero, ext.headroom));
    let y2 = right_axis(spec)
        .then(|| resolve_axis(&spec.y2_axis, ext.y2, ext.include_zero, ext.headroom));
    [x, y, y2]
}

/// Renders a graph specification.
pub fn render_spec(project: &Project, spec: &GraphSpec, opts: RenderOptions) -> DisplayList {
    let Some(ctx) = context(project, spec, opts) else {
        return placeholder("The data of this graph are not available");
    };
    let fg = spec.foreground;
    let mut dl = DisplayList::new(0.0, 0.0, Some(spec.background));
    let (pw, ph) = (spec.width.max(40.0), spec.height.max(40.0));
    // ---- Data extent and legend ----
    let ext = kinds::extent(&ctx);
    let legend = legend_box(&ctx);
    // ---- Margins ----
    let tfont = ctx.styled(spec.title_size, &spec.title_font);
    let mut m = Margins {
        top: 12.0
            + if spec.show_title && !spec.title.is_empty() { spec.title_size * 1.6 } else { 0.0 },
        left: 12.0,
        bottom: 12.0,
        right: 16.0,
    };
    let horizontal = kinds::is_horizontal(spec);
    let scales = if spec.kind.has_axes() {
        Some(axis_scales(&ctx, &ext, (pw, ph), &mut m))
    } else {
        m.left += 10.0;
        m.bottom += 10.0;
        if matches!(spec.kind, GraphKind::GroupedHeatmap | GraphKind::MvHeatmap) {
            let (r, b) = kinds::heatmap_margins(&ctx);
            m.right += r;
            m.bottom += b;
        }
        None
    };
    let extra_w = kinds::extra_legend_width(&ctx);
    outer_margins(&ctx, &legend, extra_w, pw, &mut m);
    let area = Area { x: m.left, y: m.top, w: pw, h: ph };
    dl.width = m.left + pw + m.right;
    dl.height = m.top + ph + m.bottom;
    if let Some(bg) = spec.plot_background {
        dl.rect(area.x, area.y, area.w, area.h, Some(bg), None, Tag::PlotArea);
    } else {
        dl.rect(area.x, area.y, area.w, area.h, Some(Color::TRANSPARENT), None, Tag::PlotArea);
    }
    if let Some(PlotScales { x: mut xs, y: mut ys, mut y2, categories: cats, angle }) = scales {
        // Move scales into canvas coordinates.
        let shift = |s: &mut Scale, off: f32| {
            s.p0 += off;
            s.p1 += off;
        };
        shift(&mut xs, area.x);
        shift(&mut ys, area.y);
        if let Some(s) = y2.as_mut() {
            shift(s, area.y);
        }
        let axes = Axes { x: xs, y: ys, y2, categories: cats };
        draw_grid(&mut dl, &ctx, &axes, area, horizontal);
        kinds::draw(&mut dl, &ctx, &axes, area);
        draw_axes(&mut dl, &ctx, &axes, area, horizontal, angle, fg);
        kinds::annotations(&mut dl, &ctx, &axes, area);
    } else {
        kinds::draw_no_axes(&mut dl, &ctx, area);
    }
    draw_legends(&mut dl, &ctx, &legend, extra_w, area, m.right);
    // ---- Title ----
    if spec.show_title && !spec.title.is_empty() {
        let (dx, dy) = spec.title_offset;
        crate::richtext::draw(
            &mut dl,
            area.x + area.w / 2.0 + dx,
            (8.0 + dy).max(0.0),
            &spec.title,
            tfont,
            spec.title_font.color.unwrap_or(fg),
            HAlign::Center,
            VAlign::Top,
            0.0,
            Tag::Title,
        );
    }
    // ---- Free annotations ----
    for (i, a) in spec.annotations.iter().enumerate() {
        draw_annotation(&mut dl, project, a, area.x, area.y, Tag::Annotation(i), &ctx.family);
    }
    dl
}

/// The space around the plotting area, in points.
struct Margins {
    top: f32,
    left: f32,
    right: f32,
    bottom: f32,
}

/// The legend of the data sets, and the room it takes.
struct LegendBox {
    /// Its entries; none when the legend is hidden.
    entries: Vec<LegendEntry>,
    w: f32,
    h: f32,
}

/// The scales of a graph with axes, in plot coordinates (before they are moved onto the
/// page), with the category labels and the angle of the X labels.
struct PlotScales {
    x: Scale,
    y: Scale,
    y2: Option<Scale>,
    categories: Vec<String>,
    angle: f32,
}

/// The entries of the legend and the room they take.
fn legend_box(ctx: &Ctx<'_>) -> LegendBox {
    let spec = ctx.spec;
    let entries = if spec.legend.show { kinds::legend_entries(ctx) } else { Vec::new() };
    let lfont = ctx.styled(spec.legend.font_size, &spec.legend.font);
    let w = entries.iter().map(|e| text_width(&e.label, &lfont)).fold(0.0, f32::max) + 30.0;
    let h = entries.len() as f32 * spec.legend.font_size * 1.5;
    LegendBox { entries, w, h }
}

/// Whether the graph shows its right Y axis: a data set is plotted against it.
fn right_axis(spec: &GraphSpec) -> bool {
    spec.uses(Setting::SecondYAxis)
        && spec.y2_axis.visible
        && spec.datasets.iter().any(|d| d.format.axis == YAxisSide::Right)
}

/// Provisional scales of the axes, on a plot of `pw` by `ph` points: X, Y and the right Y
/// axis when a data set is plotted against it.
fn provisional_scales(
    ctx: &Ctx<'_>,
    ext: &Extent,
    (pw, ph): (f32, f32),
) -> (Scale, Scale, Option<Scale>) {
    let spec = ctx.spec;
    let horizontal = kinds::is_horizontal(spec);
    let (xa, ya) =
        if horizontal { (&spec.y_axis, &spec.x_axis) } else { (&spec.x_axis, &spec.y_axis) };
    let vals_on_x = !spec.kind.is_categorical() || horizontal;
    let xr = if spec.kind.is_categorical() && !horizontal {
        (-0.5, ext.categories.len().max(1) as f64 - 0.5)
    } else {
        resolve_axis(
            xa,
            if horizontal { ext.y } else { ext.x },
            horizontal && ext.include_zero,
            if horizontal { ext.headroom } else { 0.0 },
        )
    };
    let yr = if horizontal {
        (-0.5, ext.categories.len().max(1) as f64 - 0.5)
    } else {
        resolve_axis(&spec.y_axis, ext.y, ext.include_zero, ext.headroom)
    };
    let x_scale_kind =
        if spec.kind.is_categorical() && !horizontal { AxisScale::Linear } else { xa.scale };
    let y_scale_kind = if horizontal { AxisScale::Linear } else { ya.scale };
    let mut xs = Scale::new(x_scale_kind, xr.0, xr.1, 0.0, pw);
    let mut ys = Scale::new(y_scale_kind, yr.0, yr.1, ph, 0.0);
    if vals_on_x {
        xs.set_gaps(xa.breaks());
    }
    if !horizontal {
        ys.set_gaps(ya.breaks());
    }
    if xa.reverse {
        std::mem::swap(&mut xs.p0, &mut xs.p1);
    }
    if ya.reverse {
        std::mem::swap(&mut ys.p0, &mut ys.p1);
    }
    let y2 = if right_axis(spec) {
        let r = resolve_axis(&spec.y2_axis, ext.y2, ext.include_zero, ext.headroom);
        Some(Scale::new(spec.y2_axis.scale, r.0, r.1, ph, 0.0))
    } else {
        None
    };
    (xs, ys, y2)
}

/// The scales of the axes, measured before the plot is placed on the page: the room their
/// tick labels and titles take is added to the margins `m`.
fn axis_scales(ctx: &Ctx<'_>, ext: &Extent, (pw, ph): (f32, f32), m: &mut Margins) -> PlotScales {
    let spec = ctx.spec;
    let opts = ctx.opts;
    let horizontal = kinds::is_horizontal(spec);
    let (xa, ya) =
        if horizontal { (&spec.y_axis, &spec.x_axis) } else { (&spec.x_axis, &spec.y_axis) };
    // Provisional scales to measure labels.
    let (xs, ys, y2) = provisional_scales(ctx, ext, (pw, ph));
    let cats = ext.categories.clone();
    let ytick_labels: Vec<String> = if horizontal {
        cats.clone()
    } else {
        ticks(&ys, ya, opts.true_minus).into_iter().filter(|t| t.major).map(|t| t.label).collect()
    };
    let yfont = ctx.styled(ya.font_size, &ya.label_font);
    let ylab_w = ytick_labels.iter().map(|l| text_width(l, &yfont)).fold(0.0, f32::max);
    m.left += if ya.visible {
        ylab_w + ya.tick_length + 6.0 + if ya.title.is_empty() { 0.0 } else { ya.title_size * 1.5 }
    } else {
        0.0
    };
    let xfont = ctx.styled(xa.font_size, &xa.label_font);
    let xtick_labels: Vec<String> = if spec.kind.is_categorical() && !horizontal {
        cats.clone()
    } else {
        ticks(&xs, xa, opts.true_minus).into_iter().filter(|t| t.major).map(|t| t.label).collect()
    };
    let max_xlab = xtick_labels.iter().map(|l| text_width(l, &xfont)).fold(0.0, f32::max);
    let slot = pw / xtick_labels.len().max(1) as f32;
    let angle = if xa.label_angle != 0.0 {
        xa.label_angle
    } else if spec.kind.is_categorical() && !horizontal && max_xlab > slot * 0.95 {
        45.0
    } else {
        0.0
    };
    let xlab_h = if angle == 0.0 {
        xa.font_size * 1.2
    } else {
        max_xlab * angle.to_radians().sin() + xa.font_size
    };
    m.bottom += if xa.visible {
        xlab_h + xa.tick_length + 6.0 + if xa.title.is_empty() { 0.0 } else { xa.title_size * 1.6 }
    } else {
        0.0
    };
    if let Some(s2) = &y2 {
        let labels: Vec<String> = ticks(s2, &spec.y2_axis, opts.true_minus)
            .into_iter()
            .filter(|t| t.major)
            .map(|t| t.label)
            .collect();
        m.right += labels
            .iter()
            .map(|l| text_width(l, &ctx.styled(spec.y2_axis.font_size, &spec.y2_axis.label_font)))
            .fold(0.0, f32::max)
            + spec.y2_axis.tick_length
            + 8.0
            + if spec.y2_axis.title.is_empty() { 0.0 } else { spec.y2_axis.title_size * 1.5 };
    }
    if spec.kind == GraphKind::ColumnEstimation {
        // The difference and its floating axis sit in a third slot, right of the two
        // groups: room for the slot, the axis, its labels and its title.
        let cw = pw / cats.len().max(1) as f32;
        m.right += cw * 0.3 + 84.0;
    }
    PlotScales { x: xs, y: ys, y2, categories: cats, angle }
}

/// Room for the legends, for the number-at-risk table and for a title wider than the plot
/// (`pw` points wide), added to the margins `m`.
fn outer_margins(ctx: &Ctx<'_>, legend: &LegendBox, extra_w: f32, pw: f32, m: &mut Margins) {
    let spec = ctx.spec;
    if extra_w > 0.0 && (legend.entries.is_empty() || spec.legend.position != LegendPosition::Right)
    {
        m.right += extra_w + 8.0;
    }
    if !legend.entries.is_empty() {
        match spec.legend.position {
            LegendPosition::Right => m.right += legend.w.max(extra_w) + 8.0,
            LegendPosition::Bottom => {
                m.bottom += legend.h.min(spec.legend.font_size * 1.6) + 10.0;
            }
            _ => {}
        }
    }
    // ---- Number-at-risk table (raw survival data only) ----
    if let Some(rt) = spec
        .risk_table
        .as_ref()
        .filter(|_| spec.kind.is_survival() && ctx.table.kind == TableKind::Survival)
    {
        m.bottom += (spec.datasets.len() as f32 + 1.5) * rt.font_size * 1.5;
        // Row labels sit left of the plot: make room for the widest one.
        m.left = m.left.max(
            12.0 + kinds::risk_label_width(ctx, rt)
                + kinds::risk_label_gap(&ctx.font(rt.font_size)),
        );
    }
    // A title wider than the plot widens the page on each side, so it is never cut.
    if spec.show_title && !spec.title.is_empty() {
        let tfont = ctx.styled(spec.title_size, &spec.title_font);
        let half = crate::richtext::width(&spec.title, &tfont) / 2.0 + 10.0;
        m.left += (half - (m.left + pw / 2.0)).max(0.0);
        m.right += (half - (m.right + pw / 2.0)).max(0.0);
    }
}

/// Draws the legend of the data sets and the extra legends at their place; `right` is the
/// right margin of the page.
fn draw_legends(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    legend: &LegendBox,
    extra_w: f32,
    area: Area,
    right: f32,
) {
    let spec = ctx.spec;
    if !legend.entries.is_empty() {
        let (lx, ly) = match spec.legend.position {
            LegendPosition::Right => (area.right() + right - legend.w - 4.0, area.y + 4.0),
            LegendPosition::InsideTopRight => (area.right() - legend.w - 4.0, area.y + 6.0),
            LegendPosition::InsideTopLeft => (area.x + 8.0, area.y + 6.0),
            LegendPosition::Bottom => (area.x, dl.height - spec.legend.font_size * 1.8),
        };
        // A legend dragged with the mouse keeps its offset; it never leaves the page.
        let (lx, ly) = ((lx + spec.legend.offset.0).max(0.0), (ly + spec.legend.offset.1).max(0.0));
        draw_legend(
            dl,
            ctx,
            &legend.entries,
            lx,
            ly,
            spec.legend.position == LegendPosition::Bottom,
        );
    }
    if extra_w > 0.0 {
        let below =
            if spec.legend.position == LegendPosition::Right { legend.h + 10.0 } else { 0.0 };
        let x = area.right() + right - legend.w.max(extra_w) - 4.0;
        let (dx, dy) = spec.legend.offset;
        kinds::draw_extra_legends(
            dl,
            ctx,
            (x.max(area.right() + 8.0) + dx).max(0.0),
            (area.y + 4.0 + below + dy).max(0.0),
        );
    }
}
