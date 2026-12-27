//! Drawings of the goals of "Which Test?", in the style of those of the Start window (which
//! some goals share).

use crate::dialogs::table_icons::{self, Grid};
use crate::theme::Palette;
use eframe::egui::{Painter, Rect};
use variance_engine::core::TableKind;

/// Drawing of a goal.
#[derive(Clone, Copy)]
pub(super) enum Picture {
    /// The one of a type of table.
    Table(TableKind),
    /// An effect whose interval lies between two margins.
    Equivalence,
    /// Points along a line.
    Relation,
    /// Differences that stay between two limits.
    Agreement,
    /// A ROC curve.
    Diagnosis,
    /// A histogram.
    Description,
    /// The number of subjects that reaches a given power.
    SampleSize,
}

impl Picture {
    /// Paints the drawing in `rect`.
    pub(super) fn paint(self, painter: &Painter, rect: Rect, p: &'static Palette, selected: bool) {
        if let Picture::Table(kind) = self {
            return table_icons::paint(painter, rect, kind, p, selected);
        }
        let g = Grid::framed(painter, rect, p, selected);
        match self {
            Picture::Table(_) => {}
            Picture::Equivalence => equivalence(&g),
            Picture::Relation => relation(&g),
            Picture::Agreement => agreement(&g),
            Picture::Diagnosis => diagnosis(&g),
            Picture::Description => description(&g),
            Picture::SampleSize => sample_size(&g),
        }
    }
}

/// Two margins, and three intervals: two inside, one that crosses.
fn equivalence(g: &Grid<'_>) {
    for x in [6.4, 17.6] {
        for y in [4.6, 8.4, 12.2, 16.0] {
            g.line(&[(x, y), (x, y + 2.4)], 1.05, g.muted());
        }
    }
    for (y, from, center, to, color) in [
        (7.4, 9.2, 12.4, 15.6, g.primary()),
        (12.0, 7.9, 10.6, 13.3, g.primary()),
        (16.6, 11.8, 15.7, 19.6, g.secondary()),
    ] {
        g.line(&[(from, y), (to, y)], 1.3, color);
        g.circle(center, y, 1.7, color, 0.0, color);
    }
}

/// Points along a rising line.
fn relation(g: &Grid<'_>) {
    g.axes();
    g.line(&[(5.8, 17.0), (19.2, 6.0)], 1.5, g.primary());
    for (x, y) in [(7.2, 14.4), (9.4, 15.6), (11.6, 10.6), (13.8, 12.2), (16.2, 7.0), (18.4, 8.4)] {
        g.circle(x, y, 1.15, g.secondary(), 0.0, g.secondary());
    }
}

/// Differences scattered between two limits, around their mean.
fn agreement(g: &Grid<'_>) {
    for y in [6.0, 18.0] {
        for x in [4.4, 8.4, 12.4, 16.4] {
            g.line(&[(x, y), (x + 2.6, y)], 1.05, g.muted());
        }
    }
    g.line(&[(4.4, 12.0), (19.6, 12.0)], 1.4, g.primary());
    for (x, y) in [(6.0, 10.0), (8.4, 14.4), (10.8, 8.4), (13.2, 13.6), (15.6, 10.2), (18.0, 15.2)]
    {
        g.circle(x, y, 1.15, g.secondary(), 0.0, g.secondary());
    }
}

/// A ROC curve above the diagonal.
fn diagnosis(g: &Grid<'_>) {
    g.axes();
    g.line(&[(4.8, 19.0), (19.4, 4.8)], 1.0, g.muted());
    let curve: Vec<(f32, f32)> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            (4.8 + 14.6 * t, 19.0 - 14.2 * t.powf(0.28))
        })
        .collect();
    g.line(&curve, 1.55, g.primary());
}

/// A histogram with its highest bar in the accent color.
fn description(g: &Grid<'_>) {
    g.axes();
    for (x, top, color) in [
        (5.6, 16.0, g.muted()),
        (8.4, 11.6, g.secondary()),
        (11.2, 6.2, g.primary()),
        (14.0, 9.8, g.secondary()),
        (16.8, 14.8, g.muted()),
    ] {
        g.rect(x, top, x + 2.3, 19.1, 0.4, color);
    }
}

/// The power as a function of the number of subjects, and the number that reaches the goal.
fn sample_size(g: &Grid<'_>) {
    g.axes();
    let power = |x: f32| 18.6 - 13.0 * (1.0 - (-(x - 4.8) / 4.4).exp());
    let curve: Vec<(f32, f32)> = (0..=16)
        .map(|i| {
            let x = 4.8 + 14.4 * i as f32 / 16.0;
            (x, power(x))
        })
        .collect();
    g.line(&curve, 1.55, g.primary());
    let (x, y) = (11.4, power(11.4));
    g.line(&[(4.8, y), (x, y), (x, 19.0)], 1.0, g.muted());
    g.circle(x, y, 1.6, g.p.text, 0.65, g.p.surface);
}
