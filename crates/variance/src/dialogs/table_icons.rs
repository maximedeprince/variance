//! Minimalist two-tone scientific schematics for the eight [`TableKind`] tiles in the Start
//! window.
//!
//! Each schematic renders on a normalized 24 × 24 technical grid using neutral ink and the
//! application accent so all eight layouts read as one cohesive instrument catalog. "Which
//! Test?" draws its goals on the same [`Grid`].

use crate::theme::Palette;
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};
use variance_engine::core::TableKind;

/// Paints the schematic diagram for `kind` inside `rect`.
pub(super) fn paint(
    painter: &Painter,
    rect: Rect,
    kind: TableKind,
    p: &'static Palette,
    selected: bool,
) {
    let g = Grid::framed(painter, rect, p, selected);
    match kind {
        TableKind::Column => draw_column(&g),
        TableKind::Grouped => draw_grouped(&g),
        TableKind::Nested => draw_nested(&g),
        TableKind::XY => draw_xy(&g),
        TableKind::Survival => draw_survival(&g),
        TableKind::Contingency => draw_contingency(&g),
        TableKind::PartsOfWhole => draw_proportions(&g),
        TableKind::MultipleVariables => draw_multivariable(&g),
    }
}

/// Normalized 24 × 24 coordinate helper for painting one schematic.
pub(super) struct Grid<'a> {
    /// Target egui painter.
    painter: &'a Painter,
    /// Top-left corner of the square in screen points.
    origin: Pos2,
    /// Scale factor (`side / 24.0`).
    k: f32,
    /// Active theme palette.
    pub p: &'static Palette,
    /// Whether the enclosing tile is currently selected.
    selected: bool,
}

impl<'a> Grid<'a> {
    /// Paints the frame of a schematic in `rect` and returns the grid that covers it.
    pub(super) fn framed(
        painter: &'a Painter,
        rect: Rect,
        p: &'static Palette,
        selected: bool,
    ) -> Self {
        let (fill, stroke) = if selected {
            (p.surface, Stroke::new(1.0, p.accent.gamma_multiply(0.55)))
        } else {
            (p.faint, Stroke::new(1.0, p.border))
        };
        painter.rect(rect, 3.0, fill, stroke, StrokeKind::Inside);
        let side = rect.width().min(rect.height());
        let origin = rect.center() - vec2(side / 2.0, side / 2.0);
        Self { painter, origin, k: side / 24.0, p, selected }
    }

    /// Maps `(x, y)` on the 24 × 24 grid to screen points.
    fn pos(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x * self.k, y * self.k)
    }

    /// Primary data series tone (accent when selected, refined petrol/ink mix otherwise).
    pub(super) fn primary(&self) -> Color32 {
        if self.selected { self.p.accent } else { self.p.accent.gamma_multiply(0.88) }
    }

    /// Secondary comparative series tone in quiet graphite ink.
    pub(super) fn secondary(&self) -> Color32 {
        self.p.ink.gamma_multiply(0.72)
    }

    /// Tertiary subtle tone for multi-series schematics.
    pub(super) fn muted(&self) -> Color32 {
        self.p.ink.gamma_multiply(0.38)
    }

    /// Draws an open polyline in grid coordinates.
    pub(super) fn line(&self, pts: &[(f32, f32)], w: f32, color: Color32) {
        let v = pts.iter().map(|&(x, y)| self.pos(x, y)).collect();
        self.painter.add(Shape::line(v, Stroke::new(w * self.k, color)));
    }

    /// Draws a crisp rectangle in grid coordinates.
    pub(super) fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, fill: Color32) {
        let rect = Rect::from_min_max(self.pos(x0, y0), self.pos(x1, y1));
        self.painter.rect_filled(rect, r * self.k, fill);
    }

    /// Draws a circle in grid coordinates with optional stroke.
    pub(super) fn circle(&self, cx: f32, cy: f32, r: f32, fill: Color32, w: f32, stroke: Color32) {
        let s = if w > 0.0 { Stroke::new(w * self.k, stroke) } else { Stroke::NONE };
        self.painter.circle(self.pos(cx, cy), r * self.k, fill, s);
    }

    /// Draws crisp L-shaped chart axes in muted ink.
    pub(super) fn axes(&self) {
        let axis = self.p.ink.gamma_multiply(0.5);
        self.line(&[(4.2, 4.4), (4.2, 19.6), (20.0, 19.6)], 1.05, axis);
    }
}

/// One factor (`Column`): three dot clusters with crisp horizontal mean bars.
fn draw_column(g: &Grid<'_>) {
    let axis = g.p.ink.gamma_multiply(0.45);
    g.line(&[(3.6, 19.6), (20.4, 19.6)], 1.0, axis);
    let groups = [
        (6.4, 14.6, g.secondary(), &[(5.4, 15.8), (6.5, 13.1), (7.5, 15.2), (6.3, 14.6)][..]),
        (12.0, 11.0, g.secondary(), &[(11.0, 12.2), (12.1, 9.4), (13.1, 11.5), (11.9, 10.8)][..]),
        (17.6, 7.2, g.primary(), &[(16.6, 8.6), (17.7, 5.8), (18.6, 7.9), (17.5, 7.0)][..]),
    ];
    for (cx, mean_y, color, pts) in groups {
        for &(x, y) in pts {
            g.circle(x, y, 1.1, color, 0.0, color);
        }
        g.line(&[(cx - 2.3, mean_y), (cx + 2.3, mean_y)], 1.4, g.p.text);
    }
}

/// Two factors (`Grouped`): paired bars with thin error caps.
fn draw_grouped(g: &Grid<'_>) {
    g.axes();
    let err = g.p.ink.gamma_multiply(0.75);
    let bars = [
        (5.8, 12.4, g.muted(), 10.6),
        (9.0, 9.0, g.primary(), 7.2),
        (13.6, 10.6, g.muted(), 8.8),
        (16.8, 6.2, g.primary(), 4.7),
    ];
    for (x, top, color, cap) in bars {
        g.rect(x, top, x + 2.6, 19.1, 0.5, color);
        let mid = x + 1.3;
        g.line(&[(mid, cap), (mid, top)], 0.95, err);
        g.line(&[(mid - 0.85, cap), (mid + 0.85, cap)], 0.95, err);
    }
}

/// Nested (`Nested`): two experimental groups each containing two subcolumn clusters.
fn draw_nested(g: &Grid<'_>) {
    let subcols = [
        (5.5, g.secondary(), &[15.0_f32, 12.6, 10.4][..]),
        (9.1, g.secondary(), &[13.6, 11.2, 8.8][..]),
        (14.9, g.primary(), &[11.8, 9.4, 7.0][..]),
        (18.5, g.primary(), &[10.4, 8.0, 5.8][..]),
    ];
    for (x, color, ys) in subcols {
        for &y in ys {
            g.circle(x, y, 1.1, color, 0.0, color);
        }
    }
    g.line(&[(4.7, 17.2), (4.7, 19.2), (9.9, 19.2), (9.9, 17.2)], 1.1, g.secondary());
    g.line(&[(14.1, 17.2), (14.1, 19.2), (19.3, 19.2), (19.3, 17.2)], 1.1, g.primary());
}

/// XY (`XY`): clean axes with a smooth sigmoid fit and circular observations.
fn draw_xy(g: &Grid<'_>) {
    g.axes();
    let curve: Vec<(f32, f32)> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            let x = 5.4 + t * 14.0;
            let s = 1.0 / (1.0 + (-(t - 0.5) * 9.0).exp());
            let y = 17.6 - s * 11.4;
            (x, y)
        })
        .collect();
    g.line(&curve, 1.55, g.primary());
    for (x, y) in [(6.8, 17.2), (10.5, 14.9), (14.0, 9.5), (17.8, 6.5)] {
        g.circle(x, y, 1.4, g.p.text, 0.65, g.p.surface);
    }
}

/// Survival (`Survival`): two descending Kaplan-Meier step curves with censoring ticks.
fn draw_survival(g: &Grid<'_>) {
    g.axes();
    let c1 = g.primary();
    let c2 = g.secondary();
    g.line(
        &[(4.6, 6.2), (9.6, 6.2), (9.6, 9.2), (15.0, 9.2), (15.0, 11.8), (19.6, 11.8)],
        1.45,
        c1,
    );
    g.line(&[(7.2, 5.2), (7.2, 7.2)], 1.0, c1);
    g.line(&[(12.5, 8.2), (12.5, 10.2)], 1.0, c1);
    g.line(
        &[
            (4.6, 6.2),
            (7.6, 6.2),
            (7.6, 11.4),
            (11.8, 11.4),
            (11.8, 15.2),
            (16.2, 15.2),
            (16.2, 17.6),
            (19.6, 17.6),
        ],
        1.35,
        c2,
    );
    g.line(&[(14.0, 14.2), (14.0, 16.2)], 1.0, c2);
}

/// Contingency (`Contingency`): 2 × 2 proportional mosaic grid.
fn draw_contingency(g: &Grid<'_>) {
    g.rect(4.4, 4.6, 13.0, 12.6, 0.8, g.primary());
    g.rect(14.2, 4.6, 19.6, 12.6, 0.8, g.muted());
    g.rect(4.4, 13.8, 10.4, 19.4, 0.8, g.muted());
    g.rect(11.6, 13.8, 19.6, 19.4, 0.8, g.secondary());
}

/// Proportions (`PartsOfWhole`): four-slice segmented ring.
fn draw_proportions(g: &Grid<'_>) {
    let slices = [
        (84.0_f32, -46.0_f32, g.primary()),
        (-60.0, -154.0, g.secondary()),
        (-168.0, -220.0, g.muted()),
        (-234.0, -262.0, g.primary().gamma_multiply(0.55)),
    ];
    for (a0, a1, color) in slices {
        let steps = ((a1 - a0).abs() / 7.0).ceil().max(4.0) as usize;
        let pts: Vec<(f32, f32)> = (0..=steps)
            .map(|i| {
                let rad = (a0 + (a1 - a0) * i as f32 / steps as f32).to_radians();
                (12.0 + 6.0 * rad.cos(), 12.0 - 6.0 * rad.sin())
            })
            .collect();
        g.line(&pts, 2.8, color);
    }
}

/// Multivariable (`MultipleVariables`): sized scatter bubbles.
fn draw_multivariable(g: &Grid<'_>) {
    g.axes();
    let bubbles = [
        (8.0, 15.2, 1.9, g.secondary()),
        (11.8, 11.4, 3.0, g.primary()),
        (16.6, 7.6, 2.4, g.primary()),
        (15.4, 14.6, 1.7, g.secondary()),
        (8.6, 8.2, 1.6, g.muted()),
    ];
    for (x, y, r, color) in bubbles {
        g.circle(x, y, r, color.gamma_multiply(0.32), 1.1, color);
    }
}
