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

impl PageSize {
    /// A4 (595 × 842 pt).
    pub const A4: PageSize = PageSize { width: 595.0, height: 842.0, name: PaperName::A4 };
    /// Letter (612 × 792 pt).
    pub const LETTER: PageSize = PageSize { width: 612.0, height: 792.0, name: PaperName::Letter };
    /// Legal (612 × 1008 pt).
    pub const LEGAL: PageSize = PageSize { width: 612.0, height: 1008.0, name: PaperName::Legal };
    /// A3 (842 × 1191 pt).
    pub const A3: PageSize = PageSize { width: 842.0, height: 1191.0, name: PaperName::A3 };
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
