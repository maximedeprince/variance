//! How each data set is drawn: center value and error bars, symbols, lines, drop lines,
//! area fills, and the Y axis it is plotted against.

use super::yes;
use crate::ids::SheetId;
use crate::style::{Color, FillPattern, LineDash, SymbolShape};
use serde::{Deserialize, Serialize};

/// What the error bars represent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ErrorKind {
    /// Standard deviation.
    #[default]
    Sd,
    /// Standard error of the mean.
    Sem,
    /// 95 % confidence interval.
    Ci95,
    /// Range (min to max).
    Range,
    /// Interquartile range.
    Iqr,
    /// No error bars.
    None,
}

impl ErrorKind {
    /// All kinds.
    pub const ALL: [ErrorKind; 6] = [
        ErrorKind::Sd,
        ErrorKind::Sem,
        ErrorKind::Ci95,
        ErrorKind::Range,
        ErrorKind::Iqr,
        ErrorKind::None,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ErrorKind::Sd => "SD",
            ErrorKind::Sem => "SEM",
            ErrorKind::Ci95 => "95% CI",
            ErrorKind::Range => "Range",
            ErrorKind::Iqr => "Interquartile range",
            ErrorKind::None => "None",
        }
    }
}

/// Central value shown by bars and lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Center {
    /// Mean.
    #[default]
    Mean,
    /// Median.
    Median,
    /// Geometric mean.
    GeometricMean,
}

/// Whisker definition of box plots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Whiskers {
    /// Tukey (1.5 IQR), points beyond are drawn individually.
    #[default]
    Tukey,
    /// Min to max.
    MinMax,
    /// 10th to 90th percentile.
    P10P90,
    /// 5th to 95th percentile.
    P5P95,
    /// 2.5th to 97.5th percentile.
    P2_5P97_5,
    /// 1st to 99th percentile.
    P1P99,
}

impl Whiskers {
    /// All definitions.
    pub const ALL: [Whiskers; 6] = [
        Whiskers::Tukey,
        Whiskers::MinMax,
        Whiskers::P10P90,
        Whiskers::P5P95,
        Whiskers::P2_5P97_5,
        Whiskers::P1P99,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            Whiskers::Tukey => "Tukey",
            Whiskers::MinMax => "Min to max",
            Whiskers::P10P90 => "10-90 percentile",
            Whiskers::P5P95 => "5-95 percentile",
            Whiskers::P2_5P97_5 => "2.5-97.5 percentile",
            Whiskers::P1P99 => "1-99 percentile",
        }
    }
}

/// Style of error bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ErrorBarStyle {
    /// Line with a cap ('T' bar).
    #[default]
    TBar,
    /// Shorter cap.
    ShortT,
    /// Line without cap.
    Line,
    /// Shaded band (XY graphs).
    Band,
}

impl ErrorBarStyle {
    /// All styles.
    pub const ALL: [ErrorBarStyle; 4] =
        [ErrorBarStyle::TBar, ErrorBarStyle::ShortT, ErrorBarStyle::Line, ErrorBarStyle::Band];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ErrorBarStyle::TBar => "T bar",
            ErrorBarStyle::ShortT => "Short T bar",
            ErrorBarStyle::Line => "Line",
            ErrorBarStyle::Band => "Band",
        }
    }
}

/// Direction of error bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ErrorDirection {
    /// Both directions.
    #[default]
    Both,
    /// Above only.
    Up,
    /// Below only.
    Down,
}

impl ErrorDirection {
    /// All directions.
    pub const ALL: [ErrorDirection; 3] =
        [ErrorDirection::Both, ErrorDirection::Up, ErrorDirection::Down];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ErrorDirection::Both => "Both",
            ErrorDirection::Up => "Above",
            ErrorDirection::Down => "Below",
        }
    }
}

/// Format of the error bars of a data set.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ErrorBarFormat {
    /// Shown.
    pub show: bool,
    /// Style.
    pub style: ErrorBarStyle,
    /// Direction.
    pub direction: ErrorDirection,
    /// Line width in points.
    pub width: f32,
    /// Color (`None` = data set color).
    pub color: Option<Color>,
}

impl Default for ErrorBarFormat {
    fn default() -> Self {
        Self {
            show: true,
            style: ErrorBarStyle::TBar,
            direction: ErrorDirection::Both,
            width: 1.0,
            color: None,
        }
    }
}

/// Shape of connecting lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LineShape {
    /// Straight segments.
    #[default]
    Straight,
    /// Stepped (staircase).
    Stepped,
    /// Step in the middle between points.
    HalfStepped,
}

impl LineShape {
    /// All shapes.
    pub const ALL: [LineShape; 3] =
        [LineShape::Straight, LineShape::Stepped, LineShape::HalfStepped];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            LineShape::Straight => "Straight",
            LineShape::Stepped => "Staircase",
            LineShape::HalfStepped => "Staircase in the middle",
        }
    }
}

/// Format of a line.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LineFormat {
    /// Shown.
    pub show: bool,
    /// Width in points.
    pub width: f32,
    /// Dash style.
    pub dash: LineDash,
    /// Color (`None` = data set color).
    pub color: Option<Color>,
    /// Shape.
    pub shape: LineShape,
    /// The line starts at the origin (X = 0, Y = 0) of the axes.
    #[serde(default)]
    pub start_at_origin: bool,
    /// The line stops short of each symbol.
    #[serde(default)]
    pub gap_at_symbols: bool,
}

impl Default for LineFormat {
    fn default() -> Self {
        Self {
            show: true,
            width: 1.0,
            dash: LineDash::Solid,
            color: None,
            shape: LineShape::Straight,
            start_at_origin: false,
            gap_at_symbols: false,
        }
    }
}

/// Bars, spikes or droplines drawn from each point of a data set to a baseline (XY graphs).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DropLines {
    /// Shown.
    pub show: bool,
    /// Color (`None` = data set color).
    pub color: Option<Color>,
    /// Width in points (wide ones look like bars).
    pub width: f32,
    /// Dash pattern.
    pub dash: LineDash,
    /// Y value they start from.
    pub baseline: f64,
}

impl Default for DropLines {
    fn default() -> Self {
        Self { show: false, color: None, width: 1.0, dash: LineDash::Solid, baseline: 0.0 }
    }
}

/// Side of the line of a data set filled by its area fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AreaPosition {
    /// Between the line and Y = 0 (or the bottom of the plotting area).
    #[default]
    Below,
    /// Between the line and the top of the plotting area.
    Above,
}

/// Area fill of a data set (XY graphs).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AreaFill {
    /// Shown.
    pub show: bool,
    /// Color (`None` = data set color, translucent).
    pub color: Option<Color>,
    /// Side filled.
    pub position: AreaPosition,
}

/// Which Y axis a data set uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum YAxisSide {
    /// Left Y axis.
    #[default]
    Left,
    /// Right Y axis.
    Right,
}

/// Format of one plotted data set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataSetFormat {
    /// Main color (`None` = from the color scheme).
    pub color: Option<Color>,
    /// Symbol shape.
    pub symbol: SymbolShape,
    /// Symbol size (points).
    pub symbol_size: f32,
    /// Filled (vs open) symbols.
    pub symbol_filled: bool,
    /// Show symbols.
    pub show_symbols: bool,
    /// Border color of the symbols (`None` = color of the symbols).
    #[serde(default)]
    pub symbol_border: Option<Color>,
    /// Border thickness of the symbols (points).
    #[serde(default = "one_point")]
    pub symbol_border_width: f32,
    /// Connecting line.
    pub line: LineFormat,
    /// Fill color of bars/areas (`None` = derived from the main color).
    pub fill: Option<Color>,
    /// Fill pattern.
    pub pattern: FillPattern,
    /// Border width of bars (points).
    pub border_width: f32,
    /// Error bars.
    pub error_bars: ErrorBarFormat,
    /// Y axis.
    pub axis: YAxisSide,
    /// Label each point with its row title.
    pub label_points: bool,
    /// Horizontal/vertical offset (points), used for "nudging".
    pub nudge: (f32, f32),
    /// Bars, spikes or droplines to a baseline (XY graphs).
    #[serde(default)]
    pub droplines: DropLines,
    /// Area fill (XY graphs).
    #[serde(default)]
    pub area: AreaFill,
}

fn one_point() -> f32 {
    1.0
}

impl Default for DataSetFormat {
    fn default() -> Self {
        Self {
            color: None,
            symbol: SymbolShape::Circle,
            symbol_size: 6.0,
            symbol_filled: true,
            show_symbols: true,
            symbol_border: None,
            symbol_border_width: 1.0,
            line: LineFormat::default(),
            fill: None,
            pattern: FillPattern::Solid,
            border_width: 1.0,
            error_bars: ErrorBarFormat::default(),
            axis: YAxisSide::Left,
            label_points: false,
            nudge: (0.0, 0.0),
            droplines: DropLines::default(),
            area: AreaFill::default(),
        }
    }
}

/// Per-series placement override on grouped graphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SeriesPlacement {
    /// Follow the graph type (interleaved, stacked, superimposed, or separated).
    #[default]
    Auto,
    /// Stack vertically on top of earlier stacked series in the same category.
    Stacked,
    /// Superimpose directly over the category center.
    Superimposed,
}

impl SeriesPlacement {
    /// All placement modes.
    pub const ALL: [SeriesPlacement; 3] =
        [SeriesPlacement::Auto, SeriesPlacement::Stacked, SeriesPlacement::Superimposed];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            SeriesPlacement::Auto => "Follow graph type",
            SeriesPlacement::Stacked => "Stacked",
            SeriesPlacement::Superimposed => "Superimposed",
        }
    }
}

/// A data set shown on the graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlottedDataSet {
    /// Optional source sheet when this data set comes from a table other than
    /// [`crate::graph::GraphSpec::source`]. `None` uses the graph's primary source table.
    #[serde(default)]
    pub source: Option<SheetId>,
    /// Optional output table index when `source` refers to a results sheet.
    #[serde(default)]
    pub source_output: Option<usize>,
    /// Index of the data set in its source table.
    pub dataset: usize,
    /// Format.
    pub format: DataSetFormat,
    /// Hidden data sets keep their format but are not drawn.
    #[serde(default = "yes")]
    pub visible: bool,
    /// Shown in the legend.
    #[serde(default = "yes")]
    pub in_legend: bool,
    /// Text of its legend entry (empty = the title of the data set).
    #[serde(default)]
    pub legend_text: String,
    /// Per-series placement override on grouped graphs.
    #[serde(default)]
    pub placement: SeriesPlacement,
}
