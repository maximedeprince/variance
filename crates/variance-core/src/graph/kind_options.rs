//! Settings that only some kinds of graph use: heat maps, bubble plots, and pie and donut
//! charts.

use super::yes;
use crate::style::ColorMap;
use serde::{Deserialize, Serialize};

/// Heat map options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatmapSpec {
    /// Color map.
    pub colormap: ColorMap,
    /// Show values in cells.
    pub show_values: bool,
    /// Cell borders.
    pub cell_borders: bool,
    /// Show dendrograms (multiple-variables heat maps).
    pub dendrograms: bool,
    /// The color map was chosen by the user (otherwise the map of the kind of heat map).
    #[serde(default)]
    pub colormap_chosen: bool,
}

impl Default for HeatmapSpec {
    fn default() -> Self {
        Self {
            colormap: ColorMap::Viridis,
            show_values: false,
            cell_borders: true,
            dendrograms: false,
            colormap_chosen: false,
        }
    }
}

impl HeatmapSpec {
    /// The color map drawn. Standardized values (multiple-variables heat maps) are drawn with
    /// the diverging blue-white-red map until another map is chosen (Viridis included).
    pub fn effective_colormap(&self, standardized: bool) -> ColorMap {
        if standardized && !self.colormap_chosen && self.colormap == ColorMap::Viridis {
            ColorMap::BlueWhiteRed
        } else {
            self.colormap
        }
    }

    /// Chooses the color map.
    pub fn choose_colormap(&mut self, map: ColorMap) {
        self.colormap = map;
        self.colormap_chosen = true;
    }
}

/// Bubble plot variable assignment (indices of data sets of a multiple-variables table).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BubbleSpec {
    /// X variable.
    pub x: usize,
    /// Y variable.
    pub y: usize,
    /// Color variable (categorical or continuous).
    pub color: Option<usize>,
    /// Size variable.
    pub size: Option<usize>,
    /// Label variable.
    pub label: Option<usize>,
    /// Draw 95 % confidence ellipses per color group.
    pub ellipses: bool,
    /// Draw convex hulls per color group.
    pub hulls: bool,
    /// Gradient legend of a continuous color variable.
    #[serde(default = "yes")]
    pub color_legend: bool,
    /// Legend of bubble sizes.
    #[serde(default = "yes")]
    pub size_legend: bool,
    /// List the color legend from the highest to the lowest value.
    #[serde(default)]
    pub reverse_color_legend: bool,
    /// List the size legend from the largest to the smallest bubble.
    #[serde(default)]
    pub reverse_size_legend: bool,
}

impl Default for BubbleSpec {
    fn default() -> Self {
        Self {
            x: 0,
            y: 1,
            color: None,
            size: None,
            label: None,
            ellipses: false,
            hulls: false,
            color_legend: true,
            size_legend: true,
            reverse_color_legend: false,
            reverse_size_legend: false,
        }
    }
}

/// Pie and donut options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieSpec {
    /// Hole diameter as a fraction (donut).
    pub hole: f32,
    /// Exploded slices (row indices).
    pub exploded: Vec<usize>,
    /// Show percentages on slices.
    pub show_percent: bool,
    /// Starting angle (degrees, clockwise from 12 o'clock).
    pub start_angle: f32,
}

impl Default for PieSpec {
    fn default() -> Self {
        Self { hole: 0.5, exploded: Vec::new(), show_percent: true, start_angle: 0.0 }
    }
}
