//! Page layouts arranging graphs, text and drawings.

use crate::graph::Annotation;
use crate::ids::SheetId;
use crate::style::Color;
use serde::{Deserialize, Serialize};

/// Paper size in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageSize {
    /// Width (portrait).
    pub width: f32,
    /// Height (portrait).
    pub height: f32,
    /// Name.
    pub name: PaperName,
}

/// Standard paper sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperName {
    /// ISO A4.
    A4,
    /// US Letter.
    Letter,
    /// US Legal.
    Legal,
    /// ISO A3.
    A3,
    /// Custom.
    Custom,
}

impl PaperName {
    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            PaperName::A4 => "A4",
            PaperName::Letter => "Letter",
            PaperName::Legal => "Legal",
            PaperName::A3 => "A3",
            PaperName::Custom => "Custom",
        }
    }
}

impl PageSize {
    /// The standard paper sizes, in the order offered to the user.
    pub const STANDARD: [PageSize; 4] =
        [PageSize::A4, PageSize::LETTER, PageSize::LEGAL, PageSize::A3];

    /// A4 (595 × 842 pt).
    pub const A4: PageSize = PageSize { width: 595.0, height: 842.0, name: PaperName::A4 };
    /// Letter (612 × 792 pt).
    pub const LETTER: PageSize = PageSize { width: 612.0, height: 792.0, name: PaperName::Letter };
    /// Legal (612 × 1008 pt).
    pub const LEGAL: PageSize = PageSize { width: 612.0, height: 1008.0, name: PaperName::Legal };
    /// A3 (842 × 1191 pt).
    pub const A3: PageSize = PageSize { width: 842.0, height: 1191.0, name: PaperName::A3 };

    /// Creates a custom page size from dimensions in millimeters.
    #[must_use]
    pub fn from_mm(width_mm: f32, height_mm: f32) -> Self {
        const PT_PER_MM: f32 = 72.0 / 25.4;
        Self { width: width_mm * PT_PER_MM, height: height_mm * PT_PER_MM, name: PaperName::Custom }
    }
}

/// Publication figure preset matching standard scientific journal column widths and typography.
#[derive(Debug, Clone, Copy)]
pub struct JournalPreset {
    /// Display name shown in preset menus.
    pub label: &'static str,
    /// Layout page width in millimeters.
    pub page_width_mm: f32,
    /// Layout page height in millimeters.
    pub page_height_mm: f32,
    /// Recommended single-graph plot area width in points.
    pub plot_width_pt: f32,
    /// Recommended single-graph plot area height in points.
    pub plot_height_pt: f32,
    /// Axis tick label font size in points.
    pub tick_font_pt: f32,
    /// Axis title font size in points.
    pub axis_title_pt: f32,
    /// Graph title font size in points.
    pub graph_title_pt: f32,
    /// Axis stroke width in points.
    pub axis_width_pt: f32,
}

impl JournalPreset {
    /// Standard scientific journal figure presets (column width, plot size, and typography)
    /// aligned with published author artwork guidelines:
    /// - Nature: 89 mm single / 183 mm double column, 5–7 pt text.
    /// - Science: 55 mm 1-col / 120 mm 2-col, 6–8 pt text.
    /// - Cell: 85 mm single / 174 mm full width, 6–8 pt text.
    /// - PNAS: 87 mm single / 178 mm double column, text of at least 6 pt (6–8 pt here).
    /// - PLOS: 190.5 mm (7.5 in) maximum width, 8–12 pt text.
    pub const ALL: &'static [JournalPreset] = &[
        JournalPreset {
            label: "Nature - Single column (89 mm)",
            page_width_mm: 89.0,
            page_height_mm: 75.0,
            plot_width_pt: 182.0,
            plot_height_pt: 134.0,
            tick_font_pt: 6.0,
            axis_title_pt: 7.0,
            graph_title_pt: 7.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "Nature - Double column (183 mm)",
            page_width_mm: 183.0,
            page_height_mm: 135.0,
            plot_width_pt: 405.0,
            plot_height_pt: 230.0,
            tick_font_pt: 6.5,
            axis_title_pt: 7.0,
            graph_title_pt: 7.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "Science - Single column (55 mm)",
            page_width_mm: 55.0,
            page_height_mm: 55.0,
            plot_width_pt: 112.0,
            plot_height_pt: 90.0,
            tick_font_pt: 6.0,
            axis_title_pt: 7.0,
            graph_title_pt: 8.0,
            axis_width_pt: 0.6,
        },
        JournalPreset {
            label: "Science - 2-column (120 mm)",
            page_width_mm: 120.0,
            page_height_mm: 95.0,
            plot_width_pt: 264.0,
            plot_height_pt: 178.0,
            tick_font_pt: 6.5,
            axis_title_pt: 7.5,
            graph_title_pt: 8.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "Cell - Single column (85 mm)",
            page_width_mm: 85.0,
            page_height_mm: 72.0,
            plot_width_pt: 174.0,
            plot_height_pt: 128.0,
            tick_font_pt: 6.0,
            axis_title_pt: 7.0,
            graph_title_pt: 8.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "Cell - Full width (174 mm)",
            page_width_mm: 174.0,
            page_height_mm: 130.0,
            plot_width_pt: 388.0,
            plot_height_pt: 224.0,
            tick_font_pt: 6.5,
            axis_title_pt: 7.5,
            graph_title_pt: 8.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "PNAS - Single column (87 mm)",
            page_width_mm: 87.0,
            page_height_mm: 74.0,
            plot_width_pt: 178.0,
            plot_height_pt: 132.0,
            tick_font_pt: 6.0,
            axis_title_pt: 7.0,
            graph_title_pt: 8.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "PNAS - Double column (178 mm)",
            page_width_mm: 178.0,
            page_height_mm: 135.0,
            plot_width_pt: 398.0,
            plot_height_pt: 228.0,
            tick_font_pt: 6.5,
            axis_title_pt: 7.5,
            graph_title_pt: 8.0,
            axis_width_pt: 0.75,
        },
        JournalPreset {
            label: "PLOS - Full width (190.5 mm)",
            page_width_mm: 190.5,
            page_height_mm: 140.0,
            plot_width_pt: 428.0,
            plot_height_pt: 242.0,
            tick_font_pt: 8.0,
            axis_title_pt: 9.0,
            graph_title_pt: 10.0,
            axis_width_pt: 0.75,
        },
    ];

    /// Layout [`PageSize`] corresponding to this preset.
    #[must_use]
    pub fn page_size(self) -> PageSize {
        PageSize::from_mm(self.page_width_mm, self.page_height_mm)
    }

    /// Applies plot dimensions, typography, and axis thickness to `spec`.
    pub fn apply_to_graph(self, spec: &mut crate::graph::GraphSpec) {
        spec.width = self.plot_width_pt;
        spec.height = self.plot_height_pt;
        spec.font_family = "Arial".into();
        spec.axis_width = self.axis_width_pt;
        spec.title_size = self.graph_title_pt;
        spec.legend.font_size = self.tick_font_pt;
        for axis in [&mut spec.x_axis, &mut spec.y_axis, &mut spec.y2_axis] {
            axis.font_size = self.tick_font_pt;
            axis.title_size = self.axis_title_pt;
        }
    }
}

/// A graph (or empty placeholder) placed on a layout page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutItem {
    /// Linked graph sheet (ignored when [`LayoutItem::placeholder`] is `true`).
    pub graph: SheetId,
    /// Left (points).
    pub x: f32,
    /// Top (points).
    pub y: f32,
    /// Width (points).
    pub w: f32,
    /// Height (points).
    pub h: f32,
    /// Draw a border.
    pub border: bool,
    /// Rotation in degrees, counter-clockwise (any angle; quarter turns use the exact path).
    pub rotation: f32,
    /// Empty layout placeholder awaiting a graph assignment.
    #[serde(default)]
    pub placeholder: bool,
    /// Explicit display scale percentage (`None` = automatically fit the frame).
    #[serde(default)]
    pub scale_pct: Option<f32>,
    /// Fractional crop margins `[left, top, right, bottom]` in `0.0..=0.45`.
    #[serde(default)]
    pub crop: [f32; 4],
    /// Frozen PNG snapshot when detached from live updates (`None` = linked to `graph`).
    #[serde(default)]
    pub snapshot: Option<Vec<u8>>,
}

impl LayoutItem {
    /// Creates a live linked layout item with default scale, no crop, and zero rotation.
    #[must_use]
    pub fn linked(graph: SheetId, x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            graph,
            x,
            y,
            w,
            h,
            border: false,
            rotation: 0.0,
            placeholder: false,
            scale_pct: None,
            crop: [0.0; 4],
            snapshot: None,
        }
    }

    /// Creates an empty placeholder frame at `(x, y, w, h)`.
    #[must_use]
    pub fn empty_placeholder(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            graph: SheetId(0),
            x,
            y,
            w,
            h,
            border: false,
            rotation: 0.0,
            placeholder: true,
            scale_pct: None,
            crop: [0.0; 4],
            snapshot: None,
        }
    }

    /// Whether this item tracks live updates of its [`LayoutItem::graph`] sheet.
    #[must_use]
    pub fn is_linked(&self) -> bool {
        !self.placeholder && self.snapshot.is_none()
    }

    /// Whether [`LayoutItem::rotation`] is an exact multiple of 90 degrees.
    #[must_use]
    pub fn is_quarter_turn(&self) -> bool {
        let r = self.rotation.rem_euclid(90.0);
        r.min(90.0 - r) < 0.01
    }

    /// Rotation in quarter turns counter-clockwise (0 to 3).
    pub fn quarter_turns(&self) -> u8 {
        ((self.rotation / 90.0).round() as i32).rem_euclid(4) as u8
    }
}

/// A layout sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutSpec {
    /// Paper.
    pub page: PageSize,
    /// Landscape orientation.
    pub landscape: bool,
    /// Title printed at the top.
    pub title: String,
    /// Graphs.
    pub items: Vec<LayoutItem>,
    /// Text and drawings.
    pub annotations: Vec<Annotation>,
    /// Background.
    pub background: Color,
}

impl Default for LayoutSpec {
    fn default() -> Self {
        Self {
            page: PageSize::A4,
            landscape: false,
            title: String::new(),
            items: Vec::new(),
            annotations: Vec::new(),
            background: Color::WHITE,
        }
    }
}

impl LayoutSpec {
    /// Page width and height accounting for orientation.
    pub fn dimensions(&self) -> (f32, f32) {
        if self.landscape {
            (self.page.height, self.page.width)
        } else {
            (self.page.width, self.page.height)
        }
    }

    /// Arranges `graphs` in a grid of `rows` × `cols` cells with a margin.
    pub fn arrange_grid(&mut self, graphs: &[SheetId], rows: usize, cols: usize) {
        self.arrange_grid_with_placeholders(graphs, rows, cols, false);
    }

    /// Arranges `graphs` in a grid of `rows` × `cols` cells; when `fill_placeholders` is
    /// `true`, any leftover cells are populated with empty placeholders.
    pub fn arrange_grid_with_placeholders(
        &mut self,
        graphs: &[SheetId],
        rows: usize,
        cols: usize,
        fill_placeholders: bool,
    ) {
        let (w, h) = self.dimensions();
        let margin = 36.0;
        let top = if self.title.is_empty() { margin } else { margin + 24.0 };
        // Every graph is placed: more rows when the grid is too small for them.
        let cols = cols.max(1);
        let rows = rows.max(1).max(graphs.len().div_ceil(cols));
        let cw = (w - 2.0 * margin) / cols as f32;
        let ch = (h - top - margin) / rows as f32;
        let total = if fill_placeholders { rows * cols } else { graphs.len() };
        self.items = (0..total)
            .map(|i| {
                let (r, c) = (i / cols, i % cols);
                let (x, y, iw, ih) =
                    (margin + c as f32 * cw + 6.0, top + r as f32 * ch + 6.0, cw - 12.0, ch - 12.0);
                if let Some(&g) = graphs.get(i) {
                    LayoutItem::linked(g, x, y, iw, ih)
                } else {
                    LayoutItem::empty_placeholder(x, y, iw, ih)
                }
            })
            .collect();
    }

    /// Gives every item the size of the first one.
    pub fn equalize_sizes(&mut self) {
        if let Some(first) = self.items.first().cloned() {
            for it in &mut self.items {
                it.w = first.w;
                it.h = first.h;
            }
        }
    }
}
