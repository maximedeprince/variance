//! The axes of a graph: scale, range, gaps and breaks, ticks, numbering (numbers, dates or
//! times), grid lines and the style of the frame.

use super::TextFont;
use crate::style::{Color, LineDash};
use serde::{Deserialize, Serialize};

/// How an X axis whose values are dates or elapsed times is numbered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TimeLabels {
    /// Dates (2026-01-31) or times (h:mm).
    #[default]
    Auto,
    /// Day and month (31 Jan).
    DayMonth,
    /// Month and year (Jan 2026).
    MonthYear,
    /// Plain numbers: days since the first date, hours.
    Numbers,
}

impl TimeLabels {
    /// Every choice.
    pub const ALL: [TimeLabels; 4] =
        [TimeLabels::Auto, TimeLabels::DayMonth, TimeLabels::MonthYear, TimeLabels::Numbers];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            TimeLabels::Auto => "Dates (2026-01-31) or times (h:mm)",
            TimeLabels::DayMonth => "Day and month (31 Jan)",
            TimeLabels::MonthYear => "Month and year (Jan 2026)",
            TimeLabels::Numbers => "Numbers (days since the first date, hours)",
        }
    }
}

/// Grid lines of a graph.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridStyle {
    /// Color (`None` = light gray).
    pub color: Option<Color>,
    /// Thickness (points).
    pub width: f32,
    /// Pattern.
    pub dash: LineDash,
}

impl Default for GridStyle {
    fn default() -> Self {
        Self { color: None, width: 0.5, dash: LineDash::Solid }
    }
}

/// Scale of an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AxisScale {
    /// Linear.
    #[default]
    Linear,
    /// Base-10 logarithm.
    Log10,
    /// Base-2 logarithm.
    Log2,
    /// Natural logarithm.
    Ln,
    /// Probability (normal quantile) scale, values are percentages.
    Probability,
}

impl AxisScale {
    /// All scales.
    pub const ALL: [AxisScale; 5] = [
        AxisScale::Linear,
        AxisScale::Log10,
        AxisScale::Log2,
        AxisScale::Ln,
        AxisScale::Probability,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            AxisScale::Linear => "Linear",
            AxisScale::Log10 => "Log 10",
            AxisScale::Log2 => "Log 2",
            AxisScale::Ln => "Ln",
            AxisScale::Probability => "Probability (%)",
        }
    }
}

/// Discontinuity (gap) in an axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AxisGap {
    /// Last value of the first segment.
    #[serde(with = "crate::nan_serde::f64")]
    pub from: f64,
    /// First value of the second segment.
    #[serde(with = "crate::nan_serde::f64")]
    pub to: f64,
    /// Fraction of the axis length given to the first segment.
    pub split: f32,
}

/// How the breaks of an axis are marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BreakStyle {
    /// Two short slanted strokes.
    #[default]
    Slashes,
    /// A zigzag across the break.
    Zigzag,
    /// The axis line is interrupted, without marks.
    Gap,
}

impl BreakStyle {
    /// Every style, in menu order.
    pub const ALL: [BreakStyle; 3] = [BreakStyle::Slashes, BreakStyle::Zigzag, BreakStyle::Gap];

    /// Label in the dialogs.
    pub fn label(self) -> &'static str {
        match self {
            BreakStyle::Slashes => "Slashes",
            BreakStyle::Zigzag => "Zigzag",
            BreakStyle::Gap => "Gap only",
        }
    }
}

/// Direction of tick marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TickDirection {
    /// Outward.
    #[default]
    Out,
    /// Inward.
    In,
    /// Crossing the axis.
    Cross,
    /// No ticks.
    None,
}

/// An additional tick or grid line with optional text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtraTick {
    /// Position.
    #[serde(with = "crate::nan_serde::f64")]
    pub value: f64,
    /// Text (empty = the number).
    pub text: String,
    /// Draw a line across the plotting area.
    pub line: bool,
    /// Line dash.
    pub dash: LineDash,
}

/// An axis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Axis {
    /// Title.
    pub title: String,
    /// Shown.
    pub visible: bool,
    /// Scale.
    pub scale: AxisScale,
    /// Automatic range.
    pub auto_range: bool,
    /// Minimum (manual range).
    #[serde(with = "crate::nan_serde::f64")]
    pub min: f64,
    /// Maximum (manual range).
    #[serde(with = "crate::nan_serde::f64")]
    pub max: f64,
    /// Major tick interval (`None` = automatic).
    pub major: Option<f64>,
    /// Minor ticks between major ticks.
    pub minor: u8,
    /// Reversed direction.
    pub reverse: bool,
    /// Decimals of tick labels (`None` = automatic).
    pub decimals: Option<u8>,
    /// Thousands separator.
    pub thousands: bool,
    /// Prefix of tick labels.
    pub prefix: String,
    /// Suffix of tick labels.
    pub suffix: String,
    /// Label log axes as powers of ten.
    pub power_labels: bool,
    /// Gap.
    pub gap: Option<AxisGap>,
    /// Second gap (an axis in three segments): its `split` is the position of the second
    /// break along the axis.
    #[serde(default)]
    pub gap2: Option<AxisGap>,
    /// Marks drawn at the breaks.
    #[serde(default)]
    pub break_style: BreakStyle,
    /// Major grid lines.
    pub grid: bool,
    /// Minor grid lines.
    pub minor_grid: bool,
    /// Tick direction.
    pub ticks: TickDirection,
    /// Tick length (points).
    pub tick_length: f32,
    /// Angle of tick labels (degrees).
    pub label_angle: f32,
    /// Font size of tick labels.
    pub font_size: f32,
    /// Font size of the title.
    pub title_size: f32,
    /// Additional ticks and lines.
    pub extra: Vec<ExtraTick>,
    /// Offset of the title from its automatic position (points), set by dragging it.
    #[serde(default)]
    pub title_offset: (f32, f32),
    /// Numbering of an X axis whose values are dates or times.
    #[serde(default)]
    pub time_labels: TimeLabels,
    /// Typeface of the title.
    #[serde(default = "TextFont::bold")]
    pub title_font: TextFont,
    /// Typeface of the numbers and labels of the ticks.
    #[serde(default)]
    pub label_font: TextFont,
}

impl Axis {
    /// The breaks of the axis, in order: (last value before, first value after, position of
    /// the break along the axis as a fraction of its length). The second gap counts only when
    /// it follows the first one, in values and in position.
    pub fn breaks(&self) -> Vec<(f64, f64, f32)> {
        let mut v = Vec::new();
        if let Some(g) = self.gap {
            v.push((g.from, g.to, g.split));
            if let Some(h) = self.gap2.filter(|h| h.from >= g.to && h.split > g.split + 0.02) {
                v.push((h.from, h.to, h.split));
            }
        }
        v
    }
}

impl Default for Axis {
    fn default() -> Self {
        Self {
            title: String::new(),
            visible: true,
            scale: AxisScale::Linear,
            auto_range: true,
            min: 0.0,
            max: 1.0,
            major: None,
            minor: 0,
            reverse: false,
            decimals: None,
            thousands: false,
            prefix: String::new(),
            suffix: String::new(),
            power_labels: true,
            gap: None,
            gap2: None,
            break_style: BreakStyle::Slashes,
            grid: false,
            minor_grid: false,
            ticks: TickDirection::Out,
            tick_length: 5.0,
            label_angle: 0.0,
            font_size: 11.0,
            title_size: 12.0,
            extra: Vec::new(),
            title_offset: (0.0, 0.0),
            time_labels: TimeLabels::Auto,
            title_font: TextFont::bold(),
            label_font: TextFont::default(),
        }
    }
}

/// Frame style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FrameStyle {
    /// X and Y axes only.
    #[default]
    Axes,
    /// X and Y axes offset from the plotting area.
    OffsetAxes,
    /// Plain frame around the plotting area.
    Frame,
    /// Frame with ticks mirrored on all sides.
    FrameWithTicks,
}
