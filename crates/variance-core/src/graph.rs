//! Graph specification: what is plotted (source sheet, data sets, curves) and every
//! formatting choice (graph type, axes, symbols, error bars, legends, annotations).

use crate::ids::SheetId;
use crate::style::{Color, SymbolShape};
use crate::table::TableKind;
use serde::{Deserialize, Serialize};

mod annotation;
mod axis;
mod dataset;
mod kind;
mod kind_options;
mod setting;

pub use annotation::{
    Annotation, Arrows, LetterCase, LettersSpec, PairwiseLabel, PairwiseSpec, RiskTableSpec,
    TableSource, TextAlign,
};
pub use axis::{
    Axis, AxisGap, AxisScale, BreakStyle, ExtraTick, FrameStyle, GridStyle, TickDirection,
    TimeLabels,
};
pub use dataset::{
    AreaFill, AreaPosition, Center, DataSetFormat, DropLines, ErrorBarFormat, ErrorBarStyle,
    ErrorDirection, ErrorKind, LineFormat, LineShape, PlottedDataSet, SeriesPlacement, Whiskers,
    YAxisSide,
};
pub use kind::GraphKind;
pub use kind_options::{BubbleSpec, HeatmapSpec, PieSpec};
pub use setting::Setting;

/// Default `true` for boolean fields missing from older files.
fn yes() -> bool {
    true
}

/// A curve from a results sheet shown on the graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlottedCurve {
    /// Results sheet holding the curve.
    pub results: SheetId,
    /// Index of the curve in the result book.
    pub curve: usize,
    /// Line format (color defaults to the color of the associated data set).
    pub line: LineFormat,
    /// Draw the confidence/prediction band when available.
    pub show_band: bool,
}

/// Typeface of a text of the graph (titles, numbering, legend), as set in the Font dialog.
/// Sizes are kept with each text.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TextFont {
    /// Font family (`None` = the font of the graph).
    pub family: Option<String>,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Color (`None` = the color of the axes and texts of the graph).
    pub color: Option<Color>,
}

impl TextFont {
    /// Bold typeface (titles).
    pub fn bold() -> Self {
        TextFont { bold: true, ..Default::default() }
    }
}

/// Legend placement.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum LegendPosition {
    /// Right of the plotting area.
    #[default]
    Right,
    /// Inside, top right corner.
    InsideTopRight,
    /// Inside, top left corner.
    InsideTopLeft,
    /// Below the graph.
    Bottom,
}

/// Legend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Legend {
    /// Shown.
    pub show: bool,
    /// Position.
    pub position: LegendPosition,
    /// Font size.
    pub font_size: f32,
    /// Border.
    pub border: bool,
    /// List the entries in reverse order.
    #[serde(default)]
    pub reverse: bool,
    /// Offset from the position given by `position` (points), set by dragging the legend.
    #[serde(default)]
    pub offset: (f32, f32),
    /// Typeface of the entries.
    #[serde(default)]
    pub font: TextFont,
}

impl Default for Legend {
    fn default() -> Self {
        Self {
            show: true,
            position: LegendPosition::Right,
            font_size: 10.0,
            border: false,
            reverse: false,
            offset: (0.0, 0.0),
            font: TextFont::default(),
        }
    }
}

/// Appearance of scatter dot plots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScatterStyle {
    /// Spread according to density.
    #[default]
    Standard,
    /// Classic symmetric spread.
    Classic,
    /// Random horizontal jitter.
    Expanded,
}

impl ScatterStyle {
    /// All styles.
    pub const ALL: [ScatterStyle; 3] =
        [ScatterStyle::Standard, ScatterStyle::Classic, ScatterStyle::Expanded];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ScatterStyle::Standard => "Standard (by density)",
            ScatterStyle::Classic => "Classic",
            ScatterStyle::Expanded => "Expanded (random)",
        }
    }
}

/// Labels written above bars (or next to horizontal bars).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarLabels {
    /// Show the plotted value.
    pub value: bool,
    /// Show the number of values (n).
    pub count: bool,
    /// Decimals of the value (`None` = automatic).
    pub decimals: Option<u8>,
    /// Text before the value.
    pub prefix: String,
    /// Text after the value.
    pub suffix: String,
    /// Font size.
    pub font_size: f32,
    /// Thousands separated (1,234).
    #[serde(default)]
    pub thousands: bool,
    /// Color (`None` = color of the axes).
    #[serde(default)]
    pub color: Option<Color>,
    /// Written vertically.
    #[serde(default)]
    pub vertical: bool,
    /// Inside the top of the bar instead of above it.
    #[serde(default)]
    pub inside: bool,
}

impl Default for BarLabels {
    fn default() -> Self {
        Self {
            value: true,
            count: false,
            decimals: None,
            prefix: String::new(),
            suffix: String::new(),
            font_size: 9.0,
            thousands: false,
            color: None,
            vertical: false,
            inside: false,
        }
    }
}

/// Orientation of bar-like graphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Orientation {
    /// Vertical bars.
    #[default]
    Vertical,
    /// Horizontal bars.
    Horizontal,
}

/// Complete graph specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphSpec {
    /// Source sheet (data table, or results sheet with `source_output`).
    pub source: SheetId,
    /// Output table of the source results sheet.
    #[serde(default)]
    pub source_output: Option<usize>,
    /// Graph type.
    pub kind: GraphKind,
    /// Data sets.
    pub datasets: Vec<PlottedDataSet>,
    /// Curves from analyses.
    #[serde(default)]
    pub curves: Vec<PlottedCurve>,
    /// Title.
    pub title: String,
    /// Show the title.
    pub show_title: bool,
    /// Title font size.
    pub title_size: f32,
    /// X axis.
    pub x_axis: Axis,
    /// Left Y axis.
    pub y_axis: Axis,
    /// Right Y axis.
    pub y2_axis: Axis,
    /// Frame.
    pub frame: FrameStyle,
    /// Axis line width.
    pub axis_width: f32,
    /// Legend.
    pub legend: Legend,
    /// Width of the plotting area (points).
    pub width: f32,
    /// Height of the plotting area (points).
    pub height: f32,
    /// Color scheme name.
    pub color_scheme: String,
    /// Page background.
    pub background: Color,
    /// Plotting area background (`None` = transparent).
    pub plot_background: Option<Color>,
    /// Axis/text color.
    pub foreground: Color,
    /// Font family.
    pub font_family: String,
    /// Orientation.
    pub orientation: Orientation,
    /// Error bars.
    pub error_kind: ErrorKind,
    /// Center value.
    pub center: Center,
    /// Whiskers of box plots.
    pub whiskers: Whiskers,
    /// Y value where the X axis crosses the Y axis (`None` = the bottom of the plotting
    /// area).
    #[serde(default)]
    pub x_axis_at: Option<f64>,
    /// X value where the Y axis crosses the X axis (`None` = the left of the plotting area).
    #[serde(default)]
    pub y_axis_at: Option<f64>,
    /// Grid lines.
    #[serde(default)]
    pub grid_style: GridStyle,
    /// Scatter dot style.
    pub scatter_style: ScatterStyle,
    /// Replicates of a same X side by side (staggered) instead of aligned.
    #[serde(default)]
    pub stagger_replicates: bool,
    /// Bar width as a fraction of the category width.
    pub bar_width: f32,
    /// Show individual points on bars/boxes.
    pub show_points: bool,
    /// Annotations.
    pub annotations: Vec<Annotation>,
    /// Pairwise comparison brackets.
    #[serde(default)]
    pub pairwise: Option<PairwiseSpec>,
    /// Compact letter display.
    #[serde(default)]
    pub letters: Option<LettersSpec>,
    /// Number at risk table.
    #[serde(default)]
    pub risk_table: Option<RiskTableSpec>,
    /// Heat map options.
    #[serde(default)]
    pub heatmap: HeatmapSpec,
    /// Bubble plot options.
    #[serde(default)]
    pub bubble: BubbleSpec,
    /// Pie options.
    #[serde(default)]
    pub pie: PieSpec,
    /// Categories (rows of grouped tables) in reverse order.
    #[serde(default)]
    pub reverse_rows: bool,
    /// Grouped tables: rows become data sets and data sets become categories.
    #[serde(default)]
    pub transpose: bool,
    /// Value labels above bars.
    #[serde(default)]
    pub bar_labels: Option<BarLabels>,
    /// Line of identity (Y = X) on XY graphs.
    #[serde(default)]
    pub identity_line: bool,
    /// Offset of the title from its automatic position (points), set by dragging it.
    #[serde(default)]
    pub title_offset: (f32, f32),
    /// Typeface of the title.
    #[serde(default = "TextFont::bold")]
    pub title_font: TextFont,
}

impl GraphSpec {
    /// Applies a color scheme: its data set colors (colors fixed by hand return to the
    /// scheme), its background and its axis and text color.
    pub fn apply_color_scheme(&mut self, scheme: &crate::style::ColorScheme) {
        self.color_scheme = scheme.name.clone();
        self.background = scheme.background;
        self.foreground = scheme.foreground;
        for d in &mut self.datasets {
            d.format.color = None;
        }
    }

    /// Default graph for a table type.
    pub fn new(source: SheetId, table_kind: TableKind, datasets: &[usize]) -> Self {
        let kind = GraphKind::for_table(table_kind)[0];
        let mut g = GraphSpec {
            source,
            source_output: None,
            kind,
            datasets: Vec::new(),
            curves: Vec::new(),
            title: String::new(),
            show_title: true,
            title_size: 14.0,
            x_axis: Axis::default(),
            y_axis: Axis::default(),
            y2_axis: Axis { visible: false, ..Axis::default() },
            frame: FrameStyle::Axes,
            axis_width: 1.0,
            legend: Legend::default(),
            width: 260.0,
            height: 200.0,
            color_scheme: "Standard".into(),
            background: Color::WHITE,
            plot_background: None,
            foreground: Color::BLACK,
            font_family: "Arial".into(),
            orientation: Orientation::Vertical,
            error_kind: ErrorKind::Sd,
            center: Center::Mean,
            whiskers: Whiskers::Tukey,
            x_axis_at: None,
            y_axis_at: None,
            grid_style: GridStyle::default(),
            scatter_style: ScatterStyle::Standard,
            stagger_replicates: false,
            bar_width: 0.7,
            show_points: false,
            annotations: Vec::new(),
            pairwise: None,
            letters: None,
            risk_table: None,
            heatmap: HeatmapSpec::default(),
            bubble: BubbleSpec { x: 0, y: 1, ..Default::default() },
            pie: PieSpec::default(),
            reverse_rows: false,
            transpose: false,
            bar_labels: None,
            identity_line: false,
            title_offset: (0.0, 0.0),
            title_font: TextFont::bold(),
        };
        g.set_datasets(datasets);
        if table_kind == TableKind::Survival {
            g.y_axis.title = "Percent survival".into();
            g.y_axis.auto_range = false;
            g.y_axis.min = 0.0;
            g.y_axis.max = 100.0;
        }
        if matches!(kind, GraphKind::ColumnScatter | GraphKind::ColumnBar) {
            g.legend.show = false;
        }
        g
    }

    /// Replaces the plotted data sets (assigning default symbols in order).
    pub fn set_datasets(&mut self, datasets: &[usize]) {
        self.datasets = datasets.iter().enumerate().map(|(i, &d)| self.plotted(d, i)).collect();
    }

    /// A data set to plot, in the `slot`-th default symbol, with the lines and symbols of the
    /// type of graph.
    pub fn plotted(&self, dataset: usize, slot: usize) -> PlottedDataSet {
        let (lines, symbols) = Self::preset(self.kind);
        let mut format = DataSetFormat {
            symbol: SymbolShape::CYCLE[slot % SymbolShape::CYCLE.len()],
            show_symbols: symbols,
            ..Default::default()
        };
        format.line.show = lines;
        if self.kind == GraphKind::XyStaircase {
            format.line.shape = LineShape::Stepped;
        }
        PlottedDataSet {
            source: None,
            source_output: None,
            dataset,
            format,
            visible: true,
            in_legend: true,
            legend_text: String::new(),
            placement: SeriesPlacement::Auto,
        }
    }

    /// A data set plotted from another table (or output table of a results sheet).
    pub fn plotted_from(
        &self,
        source: SheetId,
        source_output: Option<usize>,
        dataset: usize,
        slot: usize,
    ) -> PlottedDataSet {
        let mut p = self.plotted(dataset, slot);
        if source != self.source || source_output != self.source_output {
            p.source = Some(source);
            p.source_output = source_output;
        }
        p
    }

    /// The data set whose parts a pie, a donut, a stacked bar or a dot matrix shows: the
    /// first of the list that comes from the table of the graph.
    pub fn parts_shown(&self) -> usize {
        self.datasets.iter().find(|d| d.source.is_none()).map_or(0, |d| d.dataset)
    }

    /// Shows the parts of another data set of the table: it goes first in the list.
    pub fn show_parts(&mut self, dataset: usize) {
        let place = self.datasets.iter().position(|d| d.source.is_none() && d.dataset == dataset);
        let shown = match place {
            Some(i) => self.datasets.remove(i),
            None => self.plotted(dataset, 0),
        };
        self.datasets.insert(0, shown);
    }

    /// Changes the graph type, adapting a few defaults.
    pub fn set_kind(&mut self, kind: GraphKind) {
        let before = self.kind;
        self.kind = kind;
        let (lines, symbols) = Self::preset(kind);
        for d in &mut self.datasets {
            d.format.line.show = lines;
            d.format.show_symbols = symbols;
            // The staircase is a line shape: it goes and comes back with that type.
            if kind == GraphKind::XyStaircase {
                d.format.line.shape = LineShape::Stepped;
            } else if before == GraphKind::XyStaircase {
                d.format.line.shape = LineShape::Straight;
            }
        }
    }

    /// Connecting lines and symbols shown by default by a type of graph.
    fn preset(kind: GraphKind) -> (bool, bool) {
        let lines = matches!(
            kind,
            GraphKind::XyPointsLines
                | GraphKind::XyLines
                | GraphKind::XyArea
                | GraphKind::XyReplicatesConnected
                | GraphKind::XyReplicatesMeans
                | GraphKind::XyStaircase
                | GraphKind::GroupedPointsLines
                | GraphKind::GroupedArea
                | GraphKind::GroupedReplicatesConnected
                | GraphKind::ColumnMeanError
                | GraphKind::ColumnBeforeAfter
                | GraphKind::Survival
                | GraphKind::SurvivalErrors
        );
        let symbols = !matches!(
            kind,
            GraphKind::XyLines | GraphKind::XyArea | GraphKind::XySpikes | GraphKind::XyStaircase
        );
        (lines, symbols)
    }

    /// Sheets this graph depends on (source, foreign data sets, and curve/annotation results).
    pub fn references(&self) -> Vec<SheetId> {
        let mut v = vec![self.source];
        v.extend(self.datasets.iter().filter_map(|d| d.source));
        v.extend(self.curves.iter().map(|c| c.results));
        if let Some(p) = &self.pairwise {
            v.push(p.results);
        }
        if let Some(l) = &self.letters {
            v.push(l.results);
        }
        for a in &self.annotations {
            a.references(&mut v);
        }
        v.sort();
        v.dedup();
        v
    }

    /// Replaces every sheet reference (source, foreign data sets, curves, comparisons, embedded tables).
    pub fn remap_references(&mut self, f: &dyn Fn(SheetId) -> SheetId) {
        self.source = f(self.source);
        for d in &mut self.datasets {
            if let Some(src) = d.source.as_mut() {
                *src = f(*src);
            }
        }
        for c in &mut self.curves {
            c.results = f(c.results);
        }
        if let Some(pw) = self.pairwise.as_mut() {
            pw.results = f(pw.results);
        }
        if let Some(l) = self.letters.as_mut() {
            l.results = f(l.results);
        }
        for a in &mut self.annotations {
            a.remap_references(f);
        }
    }

    /// Scales the plotting area by `factor`.
    pub fn resize(&mut self, factor: f32) {
        self.width = (self.width * factor).clamp(40.0, 2000.0);
        self.height = (self.height * factor).clamp(40.0, 2000.0);
    }

    /// Copies the parts `parts` of the formatting (not the data) of `other`, as "Match Graphs
    /// to an Example" does.
    pub fn apply_format_of(&mut self, other: &GraphSpec, parts: FormatParts) {
        if parts.axes {
            let keep =
                (self.x_axis.title.clone(), self.y_axis.title.clone(), self.y2_axis.title.clone());
            self.x_axis = other.x_axis.clone();
            self.y_axis = other.y_axis.clone();
            self.y2_axis = other.y2_axis.clone();
            self.x_axis.title = keep.0;
            self.y_axis.title = keep.1;
            self.y2_axis.title = keep.2;
            self.frame = other.frame;
            self.axis_width = other.axis_width;
        }
        if parts.sizes {
            self.width = other.width;
            self.height = other.height;
        }
        if parts.fonts {
            self.font_family = other.font_family.clone();
            self.title_size = other.title_size;
            self.legend.font_size = other.legend.font_size;
        }
        if parts.datasets {
            for (i, d) in self.datasets.iter_mut().enumerate() {
                if let Some(o) = other.datasets.get(i) {
                    d.format = o.format.clone();
                }
            }
            self.color_scheme = other.color_scheme.clone();
            self.error_kind = other.error_kind;
            self.center = other.center;
            self.background = other.background;
            self.plot_background = other.plot_background;
        }
    }
}

/// The parts of a graph's formatting that [`GraphSpec::apply_format_of`] copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatParts {
    /// The axes (but not their titles), the frame and the width of the axes.
    pub axes: bool,
    /// The size of the plotting area.
    pub sizes: bool,
    /// The font family and the sizes of the titles and of the legend.
    pub fonts: bool,
    /// The formats of the data sets, the colors, the center and error values shown, and the
    /// backgrounds.
    pub datasets: bool,
}

impl FormatParts {
    /// Every part of the formatting.
    pub const ALL: FormatParts =
        FormatParts { axes: true, sizes: true, fonts: true, datasets: true };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::ColorMap;

    #[test]
    fn heat_maps_of_standardized_values_keep_a_chosen_viridis() {
        let mut h = HeatmapSpec::default();
        assert_eq!(h.effective_colormap(true), ColorMap::BlueWhiteRed);
        assert_eq!(h.effective_colormap(false), ColorMap::Viridis);
        h.choose_colormap(ColorMap::Viridis);
        assert_eq!(h.effective_colormap(true), ColorMap::Viridis);
        // Projects saved before the choice was recorded keep their colors.
        let old: HeatmapSpec = serde_json::from_str(
            r#"{"colormap":"Viridis","show_values":false,"cell_borders":true,"dendrograms":false}"#,
        )
        .unwrap();
        assert_eq!(old.effective_colormap(true), ColorMap::BlueWhiteRed);
    }

    #[test]
    fn a_pie_shows_the_parts_of_the_data_set_put_first() {
        let sets = |g: &GraphSpec| -> Vec<usize> { g.datasets.iter().map(|d| d.dataset).collect() };
        let mut g = GraphSpec::new(SheetId(1), TableKind::PartsOfWhole, &[0, 1]);
        g.datasets[1].legend_text = "Its text".into();
        assert_eq!(g.parts_shown(), 0);
        g.show_parts(1);
        assert_eq!((g.parts_shown(), sets(&g)), (1, vec![1, 0]));
        assert_eq!(g.datasets[0].legend_text, "Its text");
        // One that the graph did not have is added; those of other tables are passed over.
        g.show_parts(2);
        assert_eq!((g.parts_shown(), sets(&g)), (2, vec![2, 1, 0]));
        let other = g.plotted_from(SheetId(9), None, 5, 0);
        g.datasets.insert(0, other);
        assert_eq!(g.parts_shown(), 2);
    }
}
