//! Objects drawn over a graph or a layout: texts, lines and arrows, shapes, pictures and
//! embedded tables; and the marks that analyses add: pairwise comparisons, compact letters
//! and number-at-risk tables.

use crate::ids::SheetId;
use crate::style::{Color, LineDash};
use serde::{Deserialize, Serialize};

/// Arrowheads of a line annotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Arrows {
    /// None.
    #[default]
    None,
    /// At the end.
    End,
    /// At the start.
    Start,
    /// Both ends.
    Both,
}

/// Horizontal justification of a text object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TextAlign {
    /// Left-aligned (the position is the left edge).
    #[default]
    Left,
    /// Centered on the position.
    Center,
    /// Right-aligned (the position is the right edge).
    Right,
}

impl TextAlign {
    /// All justifications.
    pub const ALL: [TextAlign; 3] = [TextAlign::Left, TextAlign::Center, TextAlign::Right];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            TextAlign::Left => "Left",
            TextAlign::Center => "Center",
            TextAlign::Right => "Right",
        }
    }
}

/// Which part of a sheet an embedded table shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TableSource {
    /// The data table itself (or the output table of a results sheet).
    #[default]
    Data,
    /// A tab of the results of an analysis.
    ResultsTab(usize),
}

/// A free object drawn on a graph or layout. Coordinates are in points relative to the
/// top-left corner of the plotting area (graphs) or of the page (layouts).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Annotation {
    /// Text (may contain `{info:Name}` or `{result:Sheet|Tab|Row|Col}` hooks).
    Text {
        /// Position.
        x: f32,
        /// Position.
        y: f32,
        /// Content.
        text: String,
        /// Font size.
        size: f32,
        /// Color.
        color: Color,
        /// Bold.
        bold: bool,
        /// Italic.
        italic: bool,
        /// Rotation (degrees).
        angle: f32,
        /// Draw a border around the text.
        boxed: bool,
        /// Underlined.
        #[serde(default)]
        underline: bool,
        /// Justification.
        #[serde(default)]
        align: TextAlign,
        /// Background fill (text box).
        #[serde(default)]
        fill: Option<Color>,
    },
    /// Line or arrow.
    Line {
        /// Start.
        x1: f32,
        /// Start.
        y1: f32,
        /// End.
        x2: f32,
        /// End.
        y2: f32,
        /// Color.
        color: Color,
        /// Width.
        width: f32,
        /// Dash.
        dash: LineDash,
        /// Arrowheads.
        arrows: Arrows,
        /// Text written along the middle of the line ("line with text"; empty = none).
        #[serde(default)]
        label: String,
    },
    /// Rectangle (optionally rounded).
    Rect {
        /// Top-left.
        x: f32,
        /// Top-left.
        y: f32,
        /// Width.
        w: f32,
        /// Height.
        h: f32,
        /// Border color.
        stroke: Color,
        /// Fill.
        fill: Option<Color>,
        /// Corner radius.
        radius: f32,
    },
    /// Ellipse.
    Ellipse {
        /// Bounding box.
        x: f32,
        /// Bounding box.
        y: f32,
        /// Width.
        w: f32,
        /// Height.
        h: f32,
        /// Border color.
        stroke: Color,
        /// Fill.
        fill: Option<Color>,
        /// Arc: start angle and sweep in degrees, counter-clockwise from the right
        /// (`None` = the whole ellipse). An arc is drawn open, without fill.
        #[serde(default)]
        arc: Option<(f32, f32)>,
    },
    /// Table embedded from a sheet of the project, kept up to date.
    Table {
        /// Top-left corner.
        x: f32,
        /// Top-left corner.
        y: f32,
        /// Sheet shown (data table or results).
        source: SheetId,
        /// Output table of a results sheet (with [`TableSource::Data`]).
        #[serde(default)]
        output: Option<usize>,
        /// Part of the sheet shown.
        #[serde(default)]
        part: TableSource,
        /// Font size.
        size: f32,
        /// Grid lines between cells.
        grid: bool,
        /// Bold header row.
        bold_header: bool,
        /// At most this many rows are shown.
        max_rows: usize,
    },
    /// Picture (PNG or JPEG bytes).
    Image {
        /// Top-left corner.
        x: f32,
        /// Top-left corner.
        y: f32,
        /// Width (points).
        w: f32,
        /// Height (points).
        h: f32,
        /// Encoded picture.
        #[serde(with = "crate::base64::serde_bytes")]
        data: Vec<u8>,
        /// Border around the picture.
        border: bool,
        /// Part of the picture cut off on each side (left, top, right, bottom), as
        /// fractions of its width or height.
        #[serde(default)]
        crop: [f32; 4],
        /// Clockwise quarter turns (0 to 3).
        #[serde(default)]
        quarter_turns: u8,
    },
    /// Objects moved and formatted together; a locked group cannot be moved.
    Group {
        /// Members, drawn in order.
        items: Vec<Annotation>,
        /// Locked against moving and editing.
        locked: bool,
    },
}

impl Annotation {
    /// Plain text object with default styling.
    pub fn text(x: f32, y: f32, text: impl Into<String>, size: f32) -> Self {
        Annotation::Text {
            x,
            y,
            text: text.into(),
            size,
            color: Color::BLACK,
            bold: false,
            italic: false,
            angle: 0.0,
            boxed: false,
            underline: false,
            align: TextAlign::Left,
            fill: None,
        }
    }

    /// Moves the object (and every member of a group).
    pub fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Annotation::Text { x, y, .. }
            | Annotation::Rect { x, y, .. }
            | Annotation::Ellipse { x, y, .. }
            | Annotation::Table { x, y, .. }
            | Annotation::Image { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Annotation::Line { x1, y1, x2, y2, .. } => {
                *x1 += dx;
                *x2 += dx;
                *y1 += dy;
                *y2 += dy;
            }
            Annotation::Group { items, .. } => items.iter_mut().for_each(|a| a.translate(dx, dy)),
        }
    }

    /// Reference point of the object (top-left corner, start of a line, or the first
    /// member of a group), used to align and distribute objects.
    pub fn anchor(&self) -> (f32, f32) {
        match self {
            Annotation::Text { x, y, .. }
            | Annotation::Rect { x, y, .. }
            | Annotation::Ellipse { x, y, .. }
            | Annotation::Table { x, y, .. }
            | Annotation::Image { x, y, .. } => (*x, *y),
            Annotation::Line { x1, y1, x2, y2, .. } => (x1.min(*x2), y1.min(*y2)),
            Annotation::Group { items, .. } => items
                .iter()
                .map(Annotation::anchor)
                .fold((f32::INFINITY, f32::INFINITY), |(ax, ay), (x, y)| (ax.min(x), ay.min(y))),
        }
    }

    /// Whether the object is a locked group.
    pub fn is_locked(&self) -> bool {
        matches!(self, Annotation::Group { locked: true, .. })
    }

    /// Replaces the sheets referenced by the object (embedded tables, recursively).
    pub fn remap_references(&mut self, f: &dyn Fn(SheetId) -> SheetId) {
        match self {
            Annotation::Table { source, .. } => *source = f(*source),
            Annotation::Group { items, .. } => items.iter_mut().for_each(|a| a.remap_references(f)),
            _ => {}
        }
    }

    /// Whether the object shows a sheet (an embedded table, possibly inside a group).
    pub fn references_sheet(&self, id: SheetId) -> bool {
        let mut v = Vec::new();
        self.references(&mut v);
        v.contains(&id)
    }

    /// Sheets referenced by the object (embedded tables, recursively).
    pub fn references(&self, out: &mut Vec<SheetId>) {
        match self {
            Annotation::Table { source, .. } => out.push(*source),
            Annotation::Group { items, .. } => items.iter().for_each(|a| a.references(out)),
            _ => {}
        }
    }
}

/// How pairwise comparisons are labelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PairwiseLabel {
    /// Asterisks (ns, *, **…).
    #[default]
    Asterisks,
    /// P values.
    PValues,
}

/// Pairwise comparison brackets taken from an analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairwiseSpec {
    /// Results sheet providing the comparisons.
    pub results: SheetId,
    /// Label style.
    pub label: PairwiseLabel,
    /// Only show comparisons with P ≤ threshold (`None` = all).
    pub threshold: Option<f64>,
    /// Font size.
    pub font_size: f32,
    /// Bracket line width.
    pub line_width: f32,
    /// Comparisons not shown (the two data sets compared).
    #[serde(default)]
    pub hidden: Vec<(usize, usize)>,
    /// Text before the P values.
    #[serde(default = "p_prefix")]
    pub prefix: String,
    /// Color of brackets and labels (`None` = color of the axes).
    #[serde(default)]
    pub color: Option<Color>,
    /// Per-comparison vertical drag offset in points, keyed by `(dataset_a, dataset_b)`.
    #[serde(default)]
    pub offsets: Vec<((usize, usize), f32)>,
}

impl PairwiseSpec {
    /// Returns the vertical offset in points for the comparison between `a` and `b`.
    #[must_use]
    pub fn offset(&self, a: usize, b: usize) -> f32 {
        self.offsets
            .iter()
            .find(|&((x, y), _)| (*x == a && *y == b) || (*x == b && *y == a))
            .map_or(0.0, |(_, dy)| *dy)
    }

    /// Shifts the vertical offset of the comparison between `a` and `b` by `dy` points.
    pub fn add_offset(&mut self, a: usize, b: usize, dy: f32) {
        if let Some((_, cur)) =
            self.offsets.iter_mut().find(|((x, y), _)| (*x == a && *y == b) || (*x == b && *y == a))
        {
            *cur += dy;
        } else {
            self.offsets.push(((a, b), dy));
        }
    }

    /// Resets the vertical offset of the comparison between `a` and `b` back to automatic.
    pub fn reset_offset(&mut self, a: usize, b: usize) {
        self.offsets.retain(|((x, y), _)| !((*x == a && *y == b) || (*x == b && *y == a)));
    }
}

fn p_prefix() -> String {
    "P = ".into()
}

/// How the letters of a compact letter display are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LetterCase {
    /// a, b, c…
    #[default]
    Lower,
    /// A, B, C…
    Upper,
    /// 1, 2, 3…
    Numbers,
}

impl LetterCase {
    /// Letters of a group written in this style ("ab" → "AB" or "1,2").
    pub fn write(self, letters: &str) -> String {
        match self {
            LetterCase::Lower => letters.to_lowercase(),
            LetterCase::Upper => letters.to_uppercase(),
            LetterCase::Numbers => letters
                .to_lowercase()
                .chars()
                .filter(char::is_ascii_lowercase)
                .map(|c| (c as u8 - b'a' + 1).to_string())
                .collect::<Vec<_>>()
                .join(","),
        }
    }
}

/// Compact letter display taken from an analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LettersSpec {
    /// Results sheet providing the letters.
    pub results: SheetId,
    /// Font size.
    pub font_size: f32,
    /// Place letters above the plotting area instead of above the bars.
    pub outside: bool,
    /// Letters, capitals or numbers.
    #[serde(default)]
    pub style: LetterCase,
}

/// "Number at risk" table below a survival graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskTableSpec {
    /// Font size.
    pub font_size: f32,
    /// Show the table title.
    pub show_title: bool,
    /// Numbers of each group in its color.
    #[serde(default)]
    pub color_rows: bool,
    /// Lines between the rows.
    #[serde(default)]
    pub separators: bool,
    /// Frame around the table.
    #[serde(default)]
    pub border: bool,
}
