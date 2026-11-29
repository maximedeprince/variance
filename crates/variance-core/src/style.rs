//! Visual vocabulary: colors, color schemes, color maps, symbols, line dashes and fill
//! patterns.

use serde::{Deserialize, Serialize};

/// RGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha (255 = opaque).
    pub a: u8,
}

impl Color {
    /// Opaque color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Color with alpha.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Black.
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    /// White.
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    /// Fully transparent.
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);

    /// Parses `#RRGGBB` or `#RRGGBBAA`.
    pub fn from_hex(s: &str) -> Option<Color> {
        let s = s.trim().trim_start_matches('#');
        let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        match s.len() {
            6 => Some(Color::rgb(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Color::rgba(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            _ => None,
        }
    }

    /// `#RRGGBB` (alpha omitted when opaque).
    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// Same color with another alpha.
    #[must_use]
    pub fn with_alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }

    /// Linear interpolation between two colors.
    #[must_use]
    pub fn lerp(self, other: Color, t: f64) -> Color {
        let t = t.clamp(0.0, 1.0);
        let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
        Color {
            r: m(self.r, other.r),
            g: m(self.g, other.g),
            b: m(self.b, other.b),
            a: m(self.a, other.a),
        }
    }

    /// Lighter version (mix with white).
    #[must_use]
    pub fn lighten(self, t: f64) -> Color {
        self.lerp(Color::WHITE.with_alpha(self.a), t)
    }
}

/// Named highlight colors of sheets and floating notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Highlight {
    /// No highlight.
    #[default]
    None,
    /// Yellow.
    Yellow,
    /// Red.
    Red,
    /// Blue.
    Blue,
    /// Green.
    Green,
    /// Purple.
    Purple,
    /// Orange.
    Orange,
    /// Gray.
    Gray,
    /// Tan (cell backgrounds only).
    Tan,
}

impl Highlight {
    /// All values usable for sheets (in menu order).
    pub const SHEET: [Highlight; 8] = [
        Highlight::Yellow,
        Highlight::Red,
        Highlight::Blue,
        Highlight::Green,
        Highlight::Purple,
        Highlight::Orange,
        Highlight::Gray,
        Highlight::None,
    ];
    /// All values usable for cell backgrounds (in menu order).
    pub const CELL: [Highlight; 9] = [
        Highlight::Yellow,
        Highlight::Red,
        Highlight::Blue,
        Highlight::Green,
        Highlight::Purple,
        Highlight::Orange,
        Highlight::Tan,
        Highlight::Gray,
        Highlight::None,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            Highlight::None => "None",
            Highlight::Yellow => "Yellow",
            Highlight::Red => "Red",
            Highlight::Blue => "Blue",
            Highlight::Green => "Green",
            Highlight::Purple => "Purple",
            Highlight::Orange => "Orange",
            Highlight::Gray => "Gray",
            Highlight::Tan => "Tan",
        }
    }

    /// Pastel color used for display.
    pub fn color(self) -> Option<Color> {
        Some(match self {
            Highlight::None => return None,
            Highlight::Yellow => Color::rgb(255, 245, 157),
            Highlight::Red => Color::rgb(255, 183, 178),
            Highlight::Blue => Color::rgb(179, 213, 255),
            Highlight::Green => Color::rgb(190, 237, 180),
            Highlight::Purple => Color::rgb(222, 196, 255),
            Highlight::Orange => Color::rgb(255, 212, 163),
            Highlight::Gray => Color::rgb(215, 215, 215),
            Highlight::Tan => Color::rgb(232, 214, 180),
        })
    }
}

/// A categorical color scheme: colors assigned to data sets in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorScheme {
    /// Name.
    pub name: String,
    /// Data set colors (cycled).
    pub colors: Vec<Color>,
    /// Graph background.
    pub background: Color,
    /// Axis and text color.
    pub foreground: Color,
}

impl ColorScheme {
    /// Color of data set `i`.
    pub fn color(&self, i: usize) -> Color {
        if self.colors.is_empty() { Color::BLACK } else { self.colors[i % self.colors.len()] }
    }
}

/// Colors written `#RRGGBB`.
fn hexes(list: &[&str]) -> Vec<Color> {
    list.iter().filter_map(|h| Color::from_hex(h)).collect()
}

/// Background of a built-in color scheme.
#[derive(Clone, Copy)]
enum Ground {
    Light,
    Dark,
}

/// The built-in palettes, in menu order: name, background and colors (`#RRGGBB`).
const PALETTES: &[(&str, Ground, &[&str])] = &[
    (
        "Standard",
        Ground::Light,
        &[
            "#1F5FAD", "#D62728", "#2CA02C", "#FF7F0E", "#9467BD", "#8C564B", "#E377C2", "#17BECF",
            "#7F7F7F", "#BCBD22",
        ],
    ),
    (
        "Grayscale",
        Ground::Light,
        &[
            "#000000", "#555555", "#888888", "#AAAAAA", "#000000", "#555555", "#888888", "#AAAAAA",
            "#333333", "#777777",
        ],
    ),
    (
        "Classic Light",
        Ground::Light,
        &[
            "#4E79A7", "#F28E2B", "#E15759", "#76B7B2", "#59A14F", "#EDC948", "#B07AA1", "#FF9DA7",
            "#9C755F", "#BAB0AC",
        ],
    ),
    (
        "Classic Dark",
        Ground::Dark,
        &[
            "#8AB4F8", "#F6AE6D", "#F28B82", "#81C995", "#FDD663", "#C58AF9", "#78D9EC", "#FF8BCB",
            "#E6C9A8", "#DADCE0",
        ],
    ),
    (
        "Okabe-Ito",
        Ground::Light,
        &["#000000", "#E69F00", "#56B4E9", "#009E73", "#F0E442", "#0072B2", "#D55E00", "#CC79A7"],
    ),
    (
        "Tol Bright",
        Ground::Light,
        &["#4477AA", "#EE6677", "#228833", "#CCBB44", "#66CCEE", "#AA3377", "#BBBBBB"],
    ),
    (
        "Tol Muted",
        Ground::Light,
        &[
            "#332288", "#88CCEE", "#44AA99", "#117733", "#999933", "#DDCC77", "#CC6677", "#882255",
            "#AA4499",
        ],
    ),
    ("Accessible Vivid", Ground::Light, &["#648FFF", "#785EF0", "#DC267F", "#FE6100", "#FFB000"]),
    (
        "Blossom",
        Ground::Light,
        &["#C2185B", "#7B1FA2", "#F06292", "#689F38", "#FBC02D", "#BA68C8", "#AED581", "#F48FB1"],
    ),
    (
        "Ocean",
        Ground::Light,
        &["#01579B", "#0288D1", "#26C6DA", "#00897B", "#4DB6AC", "#81D4FA", "#006064", "#80CBC4"],
    ),
    (
        "Pastel Night",
        Ground::Dark,
        &["#FFF59D", "#90CAF9", "#CE93D8", "#FFCC80", "#A5D6A7", "#EF9A9A", "#B0BEC5", "#80DEEA"],
    ),
    (
        "Mineral",
        Ground::Light,
        &["#8D6E63", "#90A4AE", "#B39DDB", "#A1887F", "#80CBC4", "#F8BBD0", "#C5CAE9", "#BCAAA4"],
    ),
    ("Retro 1", Ground::Light, &["#E65100", "#F9A825", "#558B2F", "#00838F", "#6A1B9A", "#C62828"]),
    ("Retro 2", Ground::Light, &["#8D6E63", "#EF6C00", "#9E9D24", "#5D4037", "#F9A825", "#4E342E"]),
    ("Retro 3", Ground::Light, &["#E91E63", "#00BCD4", "#FFEB3B", "#9C27B0", "#76FF03", "#FF5722"]),
    ("Retro 4", Ground::Light, &["#00695C", "#AD1457", "#283593", "#F57F17", "#4E342E", "#37474F"]),
    ("Retro 5", Ground::Light, &["#1565C0", "#2E7D32", "#C62828", "#6A1B9A", "#EF6C00", "#00838F"]),
    ("Retro 6", Ground::Light, &["#3949AB", "#00ACC1", "#7CB342", "#FB8C00", "#E53935", "#8E24AA"]),
];

/// Built-in color schemes.
pub fn builtin_schemes() -> Vec<ColorScheme> {
    let mut v: Vec<ColorScheme> = PALETTES
        .iter()
        .map(|&(name, ground, colors)| {
            let (background, foreground) = match ground {
                Ground::Light => (Color::WHITE, Color::BLACK),
                Ground::Dark => (Color::rgb(30, 30, 34), Color::rgb(235, 235, 235)),
            };
            ColorScheme { name: name.into(), colors: hexes(colors), background, foreground }
        })
        .collect();
    for map in ["Viridis", "Magma", "Inferno", "Plasma"] {
        let cm = ColorMap::from_name(map).unwrap_or(ColorMap::Viridis);
        let colors: Vec<Color> = (0..8).map(|i| cm.color(i as f64 / 7.0 * 0.9)).collect();
        v.push(ColorScheme {
            name: map.into(),
            colors,
            background: Color::WHITE,
            foreground: Color::BLACK,
        });
    }
    let translucent: Vec<ColorScheme> =
        ["Standard", "Viridis", "Magma", "Inferno", "Plasma", "Blossom", "Classic Light", "Ocean"]
            .iter()
            .filter_map(|n| v.iter().find(|s| s.name == *n))
            .map(|s| ColorScheme {
                name: format!("{} (translucent)", s.name),
                colors: s.colors.iter().map(|c| c.with_alpha(140)).collect(),
                ..s.clone()
            })
            .collect();
    v.extend(translucent);
    v
}

/// Finds a scheme by name among the user schemes, then the built-in ones (falls back to
/// "Standard").
pub fn find_scheme(user: &[ColorScheme], name: &str) -> ColorScheme {
    user.iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))
        .cloned()
        .unwrap_or_else(|| scheme_by_name(name))
}

/// Finds a built-in scheme by name (falls back to "Standard").
pub fn scheme_by_name(name: &str) -> ColorScheme {
    let all = builtin_schemes();
    all.iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))
        .cloned()
        .unwrap_or_else(|| all[0].clone())
}

/// Continuous color maps for heat maps and gradient legends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ColorMap {
    /// Viridis.
    #[default]
    Viridis,
    /// Magma.
    Magma,
    /// Inferno.
    Inferno,
    /// Plasma.
    Plasma,
    /// Gray scale.
    Gray,
    /// White to blue.
    Blue,
    /// Rainbow.
    Rainbow,
    /// Blue - white - red (double gradient).
    BlueWhiteRed,
}

impl ColorMap {
    /// All maps.
    pub const ALL: [ColorMap; 8] = [
        ColorMap::Viridis,
        ColorMap::Magma,
        ColorMap::Inferno,
        ColorMap::Plasma,
        ColorMap::Gray,
        ColorMap::Blue,
        ColorMap::Rainbow,
        ColorMap::BlueWhiteRed,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ColorMap::Viridis => "Viridis",
            ColorMap::Magma => "Magma",
            ColorMap::Inferno => "Inferno",
            ColorMap::Plasma => "Plasma",
            ColorMap::Gray => "Gray",
            ColorMap::Blue => "Blue",
            ColorMap::Rainbow => "Rainbow",
            ColorMap::BlueWhiteRed => "Double gradient",
        }
    }

    /// Looks a map up by name.
    pub fn from_name(name: &str) -> Option<ColorMap> {
        Self::ALL.iter().copied().find(|m| m.label().eq_ignore_ascii_case(name))
    }

    /// Colors at evenly spaced points of the map, interpolated in between.
    fn anchors(self) -> &'static [(u8, u8, u8)] {
        match self {
            ColorMap::Viridis => &[
                (68, 1, 84),
                (72, 40, 120),
                (62, 74, 137),
                (49, 104, 142),
                (38, 130, 142),
                (31, 158, 137),
                (53, 183, 121),
                (109, 205, 89),
                (180, 222, 44),
                (253, 231, 37),
            ],
            ColorMap::Magma => &[
                (0, 0, 4),
                (28, 16, 68),
                (79, 18, 123),
                (129, 37, 129),
                (181, 54, 122),
                (229, 80, 100),
                (251, 135, 97),
                (254, 194, 135),
                (252, 253, 191),
            ],
            ColorMap::Inferno => &[
                (0, 0, 4),
                (31, 12, 72),
                (85, 15, 109),
                (136, 34, 106),
                (186, 54, 85),
                (227, 89, 51),
                (249, 140, 10),
                (249, 201, 50),
                (252, 255, 164),
            ],
            ColorMap::Plasma => &[
                (13, 8, 135),
                (84, 2, 163),
                (139, 10, 165),
                (185, 50, 137),
                (219, 92, 104),
                (244, 136, 73),
                (254, 188, 43),
                (240, 249, 33),
            ],
            ColorMap::Gray => &[(255, 255, 255), (0, 0, 0)],
            ColorMap::Blue => &[(247, 251, 255), (107, 174, 214), (8, 48, 107)],
            ColorMap::Rainbow => &[
                (110, 64, 170),
                (40, 120, 230),
                (30, 190, 190),
                (90, 200, 90),
                (230, 210, 50),
                (240, 120, 40),
                (210, 40, 40),
            ],
            ColorMap::BlueWhiteRed => {
                &[(33, 102, 172), (146, 197, 222), (247, 247, 247), (244, 165, 130), (178, 24, 43)]
            }
        }
    }

    /// Color at position `t` ∈ [0, 1].
    pub fn color(self, t: f64) -> Color {
        let a = self.anchors();
        let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
        let x = t * (a.len() - 1) as f64;
        let i = (x.floor() as usize).min(a.len() - 2);
        let f = x - i as f64;
        let (c0, c1) = (a[i], a[i + 1]);
        Color::rgb(c0.0, c0.1, c0.2).lerp(Color::rgb(c1.0, c1.1, c1.2), f)
    }
}

/// Symbol shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SymbolShape {
    /// Circle.
    #[default]
    Circle,
    /// Square.
    Square,
    /// Upward triangle.
    TriangleUp,
    /// Downward triangle.
    TriangleDown,
    /// Diamond.
    Diamond,
    /// Plus sign.
    Plus,
    /// Diagonal cross.
    Cross,
    /// Five-pointed star.
    Star,
    /// Hexagon.
    Hexagon,
    /// Horizontal bar (dash).
    Dash,
    /// No symbol.
    None,
}

impl SymbolShape {
    /// Shapes cycled for successive data sets.
    pub const CYCLE: [SymbolShape; 8] = [
        SymbolShape::Circle,
        SymbolShape::Square,
        SymbolShape::TriangleUp,
        SymbolShape::Diamond,
        SymbolShape::TriangleDown,
        SymbolShape::Hexagon,
        SymbolShape::Star,
        SymbolShape::Plus,
    ];

    /// All shapes.
    pub const ALL: [SymbolShape; 11] = [
        SymbolShape::Circle,
        SymbolShape::Square,
        SymbolShape::TriangleUp,
        SymbolShape::TriangleDown,
        SymbolShape::Diamond,
        SymbolShape::Plus,
        SymbolShape::Cross,
        SymbolShape::Star,
        SymbolShape::Hexagon,
        SymbolShape::Dash,
        SymbolShape::None,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            SymbolShape::Circle => "Circle",
            SymbolShape::Square => "Square",
            SymbolShape::TriangleUp => "Triangle up",
            SymbolShape::TriangleDown => "Triangle down",
            SymbolShape::Diamond => "Diamond",
            SymbolShape::Plus => "Plus",
            SymbolShape::Cross => "Cross",
            SymbolShape::Star => "Star",
            SymbolShape::Hexagon => "Hexagon",
            SymbolShape::Dash => "Dash",
            SymbolShape::None => "None",
        }
    }
}

/// Line dash style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LineDash {
    /// Solid.
    #[default]
    Solid,
    /// Dashed.
    Dash,
    /// Dotted.
    Dot,
    /// Dash-dot.
    DashDot,
    /// Dash-dot-dot.
    DashDotDot,
}

impl LineDash {
    /// All styles.
    pub const ALL: [LineDash; 5] =
        [LineDash::Solid, LineDash::Dash, LineDash::Dot, LineDash::DashDot, LineDash::DashDotDot];

    /// Dash pattern in multiples of the line width (empty = solid).
    pub fn pattern(self) -> &'static [f32] {
        match self {
            LineDash::Solid => &[],
            LineDash::Dash => &[5.0, 3.0],
            LineDash::Dot => &[1.0, 2.0],
            LineDash::DashDot => &[5.0, 2.0, 1.0, 2.0],
            LineDash::DashDotDot => &[5.0, 2.0, 1.0, 2.0, 1.0, 2.0],
        }
    }

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            LineDash::Solid => "Solid",
            LineDash::Dash => "Dash",
            LineDash::Dot => "Dot",
            LineDash::DashDot => "Dash-Dot",
            LineDash::DashDotDot => "Dash-Dot-Dot",
        }
    }
}

/// Fill patterns of bars and areas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FillPattern {
    /// Solid fill.
    #[default]
    Solid,
    /// No fill.
    Hollow,
    /// Fine dots.
    FineDots,
    /// Medium dots.
    MediumDots,
    /// Large dots.
    LargeDots,
    /// Horizontal lines.
    Horizontal,
    /// Vertical lines.
    Vertical,
    /// Forward diagonal lines.
    ForwardDiagonal,
    /// Backward diagonal lines.
    BackwardDiagonal,
    /// Horizontal and vertical cross.
    Cross,
    /// Diagonal cross.
    DiagonalCross,
    /// Thick horizontal lines.
    ThickHorizontal,
    /// Thick vertical lines.
    ThickVertical,
    /// Thick forward diagonal lines.
    ThickForwardDiagonal,
    /// Thick backward diagonal lines.
    ThickBackwardDiagonal,
    /// Bricks.
    Bricks,
    /// Checks.
    Checks,
}

impl FillPattern {
    /// All patterns.
    pub const ALL: [FillPattern; 17] = [
        FillPattern::Solid,
        FillPattern::Hollow,
        FillPattern::FineDots,
        FillPattern::MediumDots,
        FillPattern::LargeDots,
        FillPattern::Horizontal,
        FillPattern::Vertical,
        FillPattern::ForwardDiagonal,
        FillPattern::BackwardDiagonal,
        FillPattern::Cross,
        FillPattern::DiagonalCross,
        FillPattern::ThickHorizontal,
        FillPattern::ThickVertical,
        FillPattern::ThickForwardDiagonal,
        FillPattern::ThickBackwardDiagonal,
        FillPattern::Bricks,
        FillPattern::Checks,
    ];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            FillPattern::Solid => "Solid",
            FillPattern::Hollow => "Hollow",
            FillPattern::FineDots => "Fine dots",
            FillPattern::MediumDots => "Medium dots",
            FillPattern::LargeDots => "Large dots",
            FillPattern::Horizontal => "Horizontal",
            FillPattern::Vertical => "Vertical",
            FillPattern::ForwardDiagonal => "Diagonal /",
            FillPattern::BackwardDiagonal => "Diagonal \\",
            FillPattern::Cross => "Cross",
            FillPattern::DiagonalCross => "Diagonal cross",
            FillPattern::ThickHorizontal => "Bold horizontal",
            FillPattern::ThickVertical => "Bold vertical",
            FillPattern::ThickForwardDiagonal => "Bold diagonal /",
            FillPattern::ThickBackwardDiagonal => "Bold diagonal \\",
            FillPattern::Bricks => "Bricks",
            FillPattern::Checks => "Checks",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_and_schemes() {
        let c = Color::from_hex("#1F5FAD").unwrap();
        assert_eq!(c.to_hex(), "#1F5FAD");
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 0.5), Color::rgb(128, 128, 128));
        let all = builtin_schemes();
        assert!(all.len() > 20);
        assert_eq!(scheme_by_name("viridis").name, "Viridis");
        assert_eq!(ColorMap::Gray.color(0.0), Color::WHITE);
    }
}
