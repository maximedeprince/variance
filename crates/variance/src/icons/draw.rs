//! Vector drawing routines for every [`Icon`] variant, grouped by UI domain.

use super::{Canvas, Icon, arc_points, lerp};
use eframe::egui::{Color32, Rect, Shape};

/// Dispatches an [`Icon`] to the drawing helper for its category.
pub(super) fn draw(icon: Icon, c: &Canvas<'_>) {
    match icon {
        Icon::NewFile | Icon::Open | Icon::Recent | Icon::File | Icon::Save | Icon::SaveAs => {
            draw_file(icon, c);
        }
        Icon::NewSheet
        | Icon::Duplicate
        | Icon::Delete
        | Icon::Highlight
        | Icon::Freeze
        | Icon::Undo
        | Icon::Redo
        | Icon::Cut
        | Icon::Copy
        | Icon::Paste
        | Icon::PasteSpecial => draw_sheet_and_edit(icon, c),
        Icon::Analyze
        | Icon::WhichTest
        | Icon::FitCurve
        | Icon::LinearFit
        | Icon::TTest
        | Icon::Anova
        | Icon::Survival
        | Icon::BoxPlot => draw_analysis(icon, c),
        Icon::Params | Icon::Recalc | Icon::RepeatOnTable | Icon::Dice => {
            draw_analysis_tools(icon, c);
        }
        Icon::GraphType
        | Icon::FormatGraph
        | Icon::Sort
        | Icon::Exclude
        | Icon::NumberFormat
        | Icon::Palette
        | Icon::MatchGraphs
        | Icon::Points
        | Icon::Import
        | Icon::Export => draw_change_and_io(icon, c),
        Icon::Text
        | Icon::TextBox
        | Icon::Line
        | Icon::Arrow
        | Icon::LineText
        | Icon::Rect
        | Icon::Ellipse
        | Icon::Arc
        | Icon::Align
        | Icon::Picture
        | Icon::Equation
        | Icon::Info
        | Icon::Table
        | Icon::Greek
        | Icon::Pairwise => draw_annotate(icon, c),
        Icon::Bold
        | Icon::Italic
        | Icon::Underline
        | Icon::Superscript
        | Icon::Subscript
        | Icon::FontLarger
        | Icon::FontSmaller
        | Icon::TextColor
        | Icon::AlignLeft
        | Icon::Print
        | Icon::PageSetup
        | Icon::Mail
        | Icon::Word
        | Icon::PowerPoint => draw_text_and_output(icon, c),
        Icon::Help
        | Icon::Sun
        | Icon::Moon
        | Icon::Gallery
        | Icon::ChevronLeft
        | Icon::ChevronRight
        | Icon::ZoomIn
        | Icon::ZoomOut
        | Icon::Note
        | Icon::Attach
        | Icon::OpenLink
        | Icon::LinkedSheets => draw_views(icon, c),
        Icon::Find
        | Icon::Preferences
        | Icon::Calculator
        | Icon::Script
        | Icon::Keyboard
        | Icon::Check
        | Icon::Demo
        | Icon::Close
        | Icon::Quit => draw_tools_and_ui(icon, c),
        Icon::SplitView
        | Icon::ZoomFit
        | Icon::Rulers
        | Icon::Grid
        | Icon::BringFront
        | Icon::SendBack
        | Icon::Group => draw_layout_and_arrange(icon, c),
        Icon::DataSheet
        | Icon::InfoSheet
        | Icon::ResultsSheet
        | Icon::GraphSheet
        | Icon::LayoutSheet => draw_sheet_kinds(icon, c),
    }
}

/// File operation icons (`NewFile`, `Open`, `Recent`, `File`, `Save`, `SaveAs`).
fn draw_file(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    let white = Color32::WHITE;
    match icon {
        Icon::NewFile => {
            c.page(3.0, 1.5, 13.0, 14.5, 3.4, ink);
            c.circle(11.8, 11.8, 3.2, p.accent, 0.9, c.bg);
            c.line(&[(11.8, 10.1), (11.8, 13.5)], 1.25, white);
            c.line(&[(10.1, 11.8), (13.5, 11.8)], 1.25, white);
        }
        Icon::Open => {
            c.poly(
                &[(1.6, 3.2), (6.4, 3.2), (7.8, 5.0), (14.4, 5.0), (14.4, 13.4), (1.6, 13.4)],
                c.tint(p.accent, 0.14),
                1.1,
                ink,
            );
            c.poly(&[(1.6, 13.4), (3.4, 7.6), (14.8, 7.6), (13.0, 13.4)], p.paper, 1.1, ink);
        }
        Icon::Recent => {
            c.circle(8.0, 8.0, 6.0, p.paper, 1.15, ink);
            c.line(&[(8.0, 4.4), (8.0, 8.2), (10.7, 9.7)], 1.25, p.accent);
        }
        Icon::File => {
            c.page(3.0, 1.6, 13.0, 14.4, 3.0, ink);
            c.line(&[(5.2, 6.8), (10.8, 6.8)], 0.95, p.accent);
            c.line(&[(5.2, 9.4), (10.8, 9.4)], 0.95, ink);
            c.line(&[(5.2, 12.0), (9.0, 12.0)], 0.95, ink);
        }
        Icon::Save => c.floppy(2.0, 2.0, 1.0),
        Icon::SaveAs => {
            c.floppy(1.0, 1.0, 0.86);
            c.poly(
                &[(9.4, 15.0), (9.8, 12.8), (13.8, 8.8), (15.6, 10.6), (11.6, 14.6)],
                p.accent,
                0.7,
                c.bg,
            );
            c.poly(&[(9.4, 15.0), (9.8, 12.8), (11.6, 14.6)], ink, 0.0, ink);
        }
        _ => {}
    }
}

/// Sheet management and clipboard/undo icons.
fn draw_sheet_and_edit(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::NewSheet => {
            c.line(&[(8.0, 2.5), (8.0, 13.5)], 1.8, p.accent);
            c.line(&[(2.5, 8.0), (13.5, 8.0)], 1.8, p.accent);
        }
        Icon::Duplicate => {
            c.rect((5.2, 1.8, 13.8, 10.8), 1.0, c.tint(p.accent, 0.16), 1.05, p.accent);
            c.rect((2.2, 5.2, 10.8, 14.2), 1.0, p.paper, 1.1, ink);
            c.line(&[(6.5, 7.9), (6.5, 11.5)], 1.3, p.accent);
            c.line(&[(4.7, 9.7), (8.3, 9.7)], 1.3, p.accent);
        }
        Icon::Delete => {
            c.line(&[(2.8, 4.2), (13.2, 4.2)], 1.25, p.red);
            c.line(&[(6.0, 4.2), (6.5, 2.2), (9.5, 2.2), (10.0, 4.2)], 1.05, p.red);
            c.poly(
                &[(4.0, 5.4), (12.0, 5.4), (11.3, 14.2), (4.7, 14.2)],
                c.tint(p.red, 0.10),
                1.15,
                p.red,
            );
            c.line(&[(6.6, 7.6), (6.8, 12.2)], 0.95, p.red);
            c.line(&[(9.4, 7.6), (9.2, 12.2)], 0.95, p.red);
        }
        Icon::Highlight => {
            c.rect((2.0, 13.4, 14.0, 15.0), 0.5, p.accent, 0.0, p.accent);
            c.poly(
                &[(5.6, 9.6), (11.2, 2.4), (13.6, 4.3), (8.0, 11.5)],
                c.tint(p.accent, 0.22),
                1.05,
                ink,
            );
            c.poly(&[(5.6, 9.6), (8.0, 11.5), (6.0, 12.6), (4.6, 11.1)], ink, 0.0, ink);
        }
        Icon::Freeze => {
            c.rect((3.2, 7.2, 12.8, 14.2), 1.2, c.tint(p.accent, 0.14), 1.15, ink);
            c.arc((8.0, 7.2), (2.9, 3.6), (0.0, 180.0), 1.25, ink);
            c.circle(8.0, 10.6, 1.1, p.accent, 0.0, p.accent);
        }
        Icon::Undo | Icon::Redo => {
            let m = |x: f32| if icon == Icon::Undo { x } else { 16.0 - x };
            let mut pts = vec![(m(4.2), 5.5), (m(9.5), 5.5)];
            pts.extend(
                arc_points(9.5, 9.25, 3.75, 3.75, 90.0, -90.0).into_iter().map(|(x, y)| (m(x), y)),
            );
            pts.push((m(5.5), 13.0));
            c.line(&pts, 1.4, ink);
            c.head((m(1.8), 5.5), (m(4.6), 5.5), 3.1, ink);
        }
        Icon::Cut => {
            c.line(&[(6.3, 10.0), (11.6, 2.0)], 1.25, ink);
            c.line(&[(9.7, 10.0), (4.4, 2.0)], 1.25, ink);
            c.circle(8.0, 7.3, 0.7, ink, 0.0, ink);
            c.circle(4.8, 12.0, 2.2, Color32::TRANSPARENT, 1.25, ink);
            c.circle(11.2, 12.0, 2.2, Color32::TRANSPARENT, 1.25, ink);
        }
        Icon::Copy => {
            c.rect((5.5, 1.8, 13.5, 10.5), 1.1, p.paper, 1.1, ink);
            c.rect((2.5, 5.5, 10.5, 14.2), 1.1, p.paper, 1.1, ink);
            for (y, x1) in [(8.5, 8.5), (10.5, 8.5), (12.5, 7.0)] {
                c.line(&[(4.5, y), (x1, y)], 0.95, p.accent);
            }
        }
        Icon::Paste => {
            c.clipboard();
            c.rect((6.8, 6.4, 14.0, 14.8), 0.8, p.paper, 1.05, ink);
            for (y, x1) in [(9.0, 12.4), (11.0, 12.4), (13.0, 10.8)] {
                c.line(&[(8.4, y), (x1, y)], 0.9, p.accent);
            }
        }
        Icon::PasteSpecial => {
            c.clipboard();
            c.rect((6.8, 7.0, 14.4, 14.4), 0.6, p.paper, 1.05, ink);
            c.rect((6.8, 7.0, 14.4, 9.4), 0.6, c.tint(p.accent, 0.28), 0.0, ink);
            c.line(&[(10.6, 7.0), (10.6, 14.4)], 0.8, ink);
            c.line(&[(6.8, 11.8), (14.4, 11.8)], 0.8, ink);
        }
        _ => {}
    }
}

/// Statistical analysis icons.
fn draw_analysis(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Analyze => {
            c.axes();
            c.rect((4.0, 9.0, 6.0, 13.3), 0.4, c.tint(ink, 0.35), 0.0, ink);
            c.rect((7.0, 6.5, 9.0, 13.3), 0.4, c.tint(p.accent, 0.55), 0.0, ink);
            c.magnifier(10.8, 6.2, 3.2, p.accent);
        }
        // A question that branches to one of two answers.
        Icon::WhichTest => {
            c.line(&[(8.0, 5.0), (8.0, 7.8)], 1.1, ink);
            c.line(&[(4.0, 10.4), (4.0, 7.8), (12.0, 7.8), (12.0, 10.4)], 1.1, ink);
            c.circle(8.0, 3.4, 1.8, c.tint(ink, 0.12), 1.1, ink);
            c.rect((1.9, 10.4, 6.1, 14.2), 0.6, c.tint(ink, 0.12), 1.1, ink);
            c.rect((9.9, 10.4, 14.1, 14.2), 0.6, c.tint(p.accent, 0.55), 1.1, p.accent);
        }
        Icon::FitCurve => {
            c.axes();
            let curve: Vec<(f32, f32)> = (0..=24)
                .map(|i| {
                    let x = 2.6 + 11.8 * i as f32 / 24.0;
                    (x, 13.0 - 10.0 / (1.0 + (-(x - 8.2) * 0.95).exp()))
                })
                .collect();
            c.line(&curve, 1.35, p.accent);
            for (x, y) in
                [(3.6, 12.4), (5.6, 11.6), (7.5, 9.2), (9.2, 6.2), (11.2, 4.3), (13.3, 3.4)]
            {
                c.circle(x, y, 0.9, ink, 0.0, ink);
            }
        }
        Icon::LinearFit => {
            c.axes();
            c.line(&[(3.0, 12.6), (14.0, 3.4)], 1.35, p.accent);
            for (x, y) in [(4.2, 10.6), (6.2, 11.0), (8.0, 8.0), (10.2, 7.6), (12.3, 4.6)] {
                c.circle(x, y, 0.9, ink, 0.0, ink);
            }
        }
        Icon::TTest => {
            c.rect((2.6, 7.2, 6.8, 13.8), 0.5, c.tint(ink, 0.16), 1.0, ink);
            c.rect((9.2, 4.6, 13.4, 13.8), 0.5, c.tint(p.accent, 0.35), 1.0, p.accent);
            c.line(&[(4.7, 5.2), (4.7, 2.2), (11.3, 2.2), (11.3, 3.3)], 1.05, ink);
        }
        Icon::Anova => {
            c.rect((1.8, 8.2, 5.0, 13.8), 0.5, c.tint(ink, 0.16), 1.0, ink);
            c.rect((6.4, 3.8, 9.6, 13.8), 0.5, c.tint(p.accent, 0.38), 1.0, p.accent);
            c.rect((11.0, 6.2, 14.2, 13.8), 0.5, c.tint(ink, 0.28), 1.0, ink);
        }
        Icon::Survival => {
            c.axes();
            c.line(
                &[
                    (2.6, 3.2),
                    (5.0, 3.2),
                    (5.0, 5.8),
                    (8.0, 5.8),
                    (8.0, 8.8),
                    (10.6, 8.8),
                    (10.6, 10.8),
                    (14.0, 10.8),
                ],
                1.35,
                p.accent,
            );
            c.line(&[(6.5, 4.9), (6.5, 6.7)], 1.0, ink);
            c.line(&[(12.3, 9.9), (12.3, 11.7)], 1.0, ink);
        }
        Icon::BoxPlot => {
            c.line(&[(8.0, 1.8), (8.0, 4.6)], 1.1, ink);
            c.line(&[(8.0, 11.0), (8.0, 14.2)], 1.1, ink);
            c.line(&[(6.2, 1.8), (9.8, 1.8)], 1.1, ink);
            c.line(&[(6.2, 14.2), (9.8, 14.2)], 1.1, ink);
            c.rect((4.2, 4.6, 11.8, 11.0), 0.6, c.tint(p.accent, 0.24), 1.15, p.accent);
            c.line(&[(4.2, 7.6), (11.8, 7.6)], 1.4, p.accent);
        }
        _ => {}
    }
}

/// Analysis control icons (`Params`, `Recalc`, `RepeatOnTable`, `Dice`).
fn draw_analysis_tools(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Params => {
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                let pt = |r: f32, da: f32| (8.0 + r * (a + da).cos(), 8.0 - r * (a + da).sin());
                c.poly(
                    &[pt(4.6, -0.34), pt(6.8, -0.18), pt(6.8, 0.18), pt(4.6, 0.34)],
                    ink,
                    0.0,
                    ink,
                );
            }
            c.circle(8.0, 8.0, 4.9, ink, 0.0, ink);
            c.circle(8.0, 8.0, 2.0, c.bg, 0.0, ink);
        }
        Icon::Recalc => {
            c.arc((8.0, 8.0), (5.0, 5.0), (35.0, 165.0), 1.35, p.accent);
            c.arc((8.0, 8.0), (5.0, 5.0), (215.0, 345.0), 1.35, p.accent);
            let at = |deg: f32| {
                let a = deg.to_radians();
                (8.0 + 5.0 * a.cos(), 8.0 - 5.0 * a.sin())
            };
            c.head(at(178.0), at(160.0), 2.9, p.accent);
            c.head(at(358.0), at(340.0), 2.9, p.accent);
        }
        Icon::RepeatOnTable => {
            // Workflow transfer: miniature table feeding a linked pipeline arrow.
            c.rect((1.8, 2.6, 8.4, 9.6), 0.8, p.paper, 1.05, ink);
            c.rect((1.8, 2.6, 8.4, 4.8), 0.6, c.tint(ink, 0.18), 0.0, ink);
            c.line(&[(5.1, 4.8), (5.1, 9.6)], 0.8, ink);
            c.line(&[(1.8, 7.2), (8.4, 7.2)], 0.8, ink);
            c.rect((7.8, 7.4, 14.2, 13.8), 0.8, c.tint(p.accent, 0.16), 1.05, p.accent);
            c.line(&[(9.2, 12.0), (11.0, 9.8), (12.8, 10.6)], 1.15, p.accent);
            c.line(&[(10.2, 3.8), (13.0, 3.8), (13.0, 5.8)], 1.15, p.accent);
            c.head((13.0, 6.8), (13.0, 4.6), 2.6, p.accent);
        }
        Icon::Dice => {
            c.rect((2.5, 2.5, 13.5, 13.5), 2.2, p.paper, 1.15, ink);
            for (x, y) in [(5.4, 5.4), (10.6, 5.4), (8.0, 8.0), (5.4, 10.6), (10.6, 10.6)] {
                c.circle(x, y, 1.0, ink, 0.0, ink);
            }
        }
        _ => {}
    }
}

/// Formatting, table-change, import, and export icons.
fn draw_change_and_io(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::GraphType => {
            c.rect((1.8, 9.0, 4.4, 14.0), 0.4, c.tint(ink, 0.25), 1.0, ink);
            c.rect((5.4, 5.6, 8.0, 14.0), 0.4, c.tint(ink, 0.25), 1.0, ink);
            c.line(&[(8.8, 11.6), (11.0, 6.0), (14.2, 8.6)], 1.35, p.accent);
            for (x, y) in [(8.8, 11.6), (11.0, 6.0), (14.2, 8.6)] {
                c.circle(x, y, 1.0, p.accent, 0.0, p.accent);
            }
        }
        Icon::FormatGraph => {
            c.axes();
            c.line(&[(3.6, 11.2), (6.4, 8.0), (8.8, 9.6)], 1.25, ink);
            c.line(&[(14.4, 1.8), (11.4, 4.8)], 1.6, ink);
            c.poly(
                &[(12.5, 5.4), (11.8, 4.2), (10.0, 6.0), (8.8, 8.6), (11.2, 7.3)],
                p.accent,
                0.0,
                p.accent,
            );
        }
        Icon::Sort => {
            let f = c.graph_font(true);
            c.text(5.0, 4.4, "A", 6.4, ink, f.clone());
            c.text(5.0, 11.6, "Z", 6.4, ink, f);
            c.line(&[(12.0, 2.2), (12.0, 11.8)], 1.25, p.accent);
            c.head((12.0, 14.4), (12.0, 11.0), 3.1, p.accent);
        }
        Icon::Exclude => {
            c.text(8.0, 8.0, "123", 7.4, ink, c.graph_font(true));
            c.line(&[(1.8, 11.0), (14.2, 5.0)], 1.35, p.red);
        }
        Icon::NumberFormat => {
            c.text(8.0, 7.6, "#.#", 8.0, ink, c.graph_font(true));
            c.line(&[(3.0, 13.0), (13.0, 13.0)], 1.15, p.accent);
        }
        Icon::Palette => {
            c.ellipse((8.0, 8.4), (6.4, 5.8), p.paper, 1.1, ink);
            c.circle(10.6, 11.2, 1.5, c.bg, 1.0, ink);
            c.circle(5.0, 6.6, 1.25, p.red, 0.0, p.red);
            c.circle(8.2, 4.6, 1.25, p.orange, 0.0, p.orange);
            c.circle(11.4, 6.3, 1.25, p.green, 0.0, p.green);
            c.circle(5.0, 10.1, 1.25, p.accent, 0.0, p.accent);
        }
        Icon::MatchGraphs => {
            // Two aligned graph frames with a subtle transfer arrow between them.
            c.rect((1.6, 1.8, 9.2, 8.8), 0.9, p.paper, 1.05, ink);
            c.line(&[(3.2, 7.0), (5.4, 4.4), (7.6, 5.8)], 1.1, ink);
            c.rect((6.8, 7.2, 14.4, 14.2), 0.9, c.tint(p.accent, 0.16), 1.1, p.accent);
            c.line(&[(8.4, 12.4), (10.6, 9.8), (12.8, 11.2)], 1.1, p.accent);
        }
        Icon::Points => {
            for (x, y) in [(3.2, 11.8), (5.8, 7.8), (12.4, 3.6), (13.4, 9.4)] {
                c.circle(x, y, 1.2, ink, 0.0, ink);
            }
            c.circle(8.8, 11.4, 3.0, Color32::TRANSPARENT, 1.1, p.accent);
            c.circle(8.8, 11.4, 1.5, p.accent, 0.0, p.accent);
        }
        Icon::Import => {
            c.page(1.2, 1.2, 9.4, 10.8, 2.4, ink);
            let ruled = lerp(p.paper, ink, 0.42);
            for (y, x1) in [(4.6, 7.5), (6.4, 7.5), (8.2, 6.0)] {
                c.line(&[(2.7, y), (x1, y)], 0.7, ruled);
            }
            c.rect((8.3, 7.4, 14.8, 14.8), 0.6, p.paper, 0.95, p.accent);
            c.rect((8.3, 7.4, 14.8, 9.6), 0.6, c.tint(p.accent, 0.30), 0.0, p.accent);
            c.line(&[(10.5, 7.4), (10.5, 14.8)], 0.65, p.accent);
            c.line(&[(12.65, 7.4), (12.65, 14.8)], 0.65, p.accent);
            c.line(&[(8.3, 11.4), (14.8, 11.4)], 0.65, p.accent);
            c.line(&[(8.3, 13.1), (14.8, 13.1)], 0.65, p.accent);
            c.line(&[(3.2, 13.2), (6.6, 13.2)], 1.25, p.accent);
            c.head((8.8, 13.2), (6.0, 13.2), 2.5, p.accent);
        }
        Icon::Export => {
            c.rect((1.6, 4.0, 11.0, 14.4), 0.8, p.paper, 1.0, ink);
            c.rect((3.1, 10.0, 4.8, 13.1), 0.3, c.tint(ink, 0.32), 0.0, ink);
            c.rect((5.7, 7.8, 7.4, 13.1), 0.3, c.tint(p.accent, 0.60), 0.0, ink);
            c.rect((8.3, 9.0, 10.0, 13.1), 0.3, c.tint(ink, 0.48), 0.0, ink);
            c.line(&[(9.0, 7.0), (12.9, 3.1)], 1.3, p.accent);
            c.head((14.8, 1.2), (12.3, 3.7), 2.9, p.accent);
        }
        _ => {}
    }
}

/// Drawing, shape, and write-group annotation icons.
fn draw_annotate(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Text => {
            c.rect((3.2, 2.6, 12.8, 4.2), 0.3, ink, 0.0, ink);
            c.rect((7.2, 2.6, 8.8, 13.2), 0.3, ink, 0.0, ink);
            c.rect((5.8, 12.2, 10.2, 13.4), 0.3, ink, 0.0, ink);
        }
        Icon::TextBox => {
            let rect = Rect::from_min_max(c.pos(1.6, 2.6), c.pos(14.4, 13.4));
            let corners = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
                rect.left_top(),
            ];
            c.painter.extend(Shape::dashed_line(
                &corners,
                c.stroke(1.0, p.accent),
                2.0 * c.k,
                1.4 * c.k,
            ));
            c.rect((5.2, 5.2, 10.8, 6.4), 0.3, ink, 0.0, ink);
            c.rect((7.4, 5.2, 8.6, 11.0), 0.3, ink, 0.0, ink);
        }
        Icon::Line => {
            c.line(&[(3.0, 13.0), (13.0, 3.0)], 1.35, ink);
            c.circle(3.0, 13.0, 1.25, p.accent, 0.0, p.accent);
            c.circle(13.0, 3.0, 1.25, p.accent, 0.0, p.accent);
        }
        Icon::Arrow => {
            c.line(&[(2.6, 13.4), (11.0, 5.0)], 1.35, ink);
            c.head((14.0, 2.0), (11.0, 5.0), 3.7, p.accent);
        }
        Icon::LineText => {
            c.line(&[(1.6, 12.4), (14.4, 12.4)], 1.3, ink);
            c.text(8.0, 6.8, "abc", 7.0, p.accent, c.graph_font(false));
        }
        Icon::Rect => c.rect((2.2, 3.6, 13.8, 12.4), 1.2, c.tint(p.accent, 0.16), 1.2, ink),
        Icon::Ellipse => c.ellipse((8.0, 8.0), (6.0, 4.4), c.tint(p.accent, 0.16), 1.2, ink),
        Icon::Arc => {
            c.arc((8.0, 11.4), (5.8, 6.8), (0.0, 180.0), 1.4, ink);
            c.circle(2.2, 11.4, 1.15, p.accent, 0.0, p.accent);
            c.circle(13.8, 11.4, 1.15, p.accent, 0.0, p.accent);
        }
        Icon::Align => {
            c.line(&[(2.6, 1.8), (2.6, 14.2)], 1.25, ink);
            c.rect((4.2, 3.6, 13.4, 6.8), 0.7, c.tint(p.accent, 0.30), 1.0, p.accent);
            c.rect((4.2, 9.2, 10.0, 12.4), 0.7, c.tint(ink, 0.16), 1.0, ink);
        }
        Icon::Picture => {
            c.rect((1.6, 2.6, 14.4, 13.4), 1.0, p.paper, 1.1, ink);
            c.circle(5.3, 6.0, 1.35, p.accent, 0.0, p.accent);
            c.poly(&[(2.6, 12.6), (6.5, 7.6), (10.0, 12.6)], c.tint(ink, 0.25), 0.0, ink);
            c.poly(
                &[(6.5, 12.6), (10.3, 6.6), (13.5, 12.6)],
                c.tint(p.accent, 0.45),
                0.0,
                p.accent,
            );
        }
        Icon::Equation => {
            c.line(&[(1.6, 9.2), (3.4, 8.2), (6.0, 13.8), (9.2, 2.6), (14.6, 2.6)], 1.25, ink);
            c.text(11.8, 8.8, "x", 8.0, p.accent, c.graph_font(false));
        }
        Icon::Info => {
            c.circle(8.0, 8.0, 6.2, c.tint(p.accent, 0.12), 1.2, p.accent);
            c.circle(8.0, 4.9, 1.0, p.accent, 0.0, p.accent);
            c.rect((7.25, 7.0, 8.75, 11.8), 0.3, p.accent, 0.0, p.accent);
        }
        Icon::Table => {
            c.rect((1.6, 2.6, 14.4, 13.4), 0.9, p.paper, 0.0, ink);
            c.rect((1.6, 2.6, 14.4, 5.5), 0.9, c.tint(p.accent, 0.24), 0.0, ink);
            let grid = lerp(p.paper, ink, 0.45);
            c.line(&[(5.8, 2.6), (5.8, 13.4)], 0.8, grid);
            c.line(&[(10.2, 2.6), (10.2, 13.4)], 0.8, grid);
            c.line(&[(1.6, 8.2), (14.4, 8.2)], 0.8, grid);
            c.line(&[(1.6, 10.8), (14.4, 10.8)], 0.8, grid);
            c.rect((1.6, 2.6, 14.4, 13.4), 0.9, Color32::TRANSPARENT, 1.1, ink);
        }
        Icon::Greek => c.text(8.0, 7.6, "α", 12.8, p.accent, c.graph_font(false)),
        Icon::Pairwise => {
            c.line(&[(3.0, 13.8), (3.0, 8.0), (13.0, 8.0), (13.0, 13.8)], 1.2, ink);
            c.text(8.0, 4.6, "**", 8.8, p.accent, c.graph_font(true));
        }
        _ => {}
    }
}

/// Text-formatting, print, and Office/e-mail export icons.
fn draw_text_and_output(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Bold => c.text(8.0, 8.0, "B", 11.2, ink, c.graph_font(true)),
        Icon::Italic => {
            c.line(&[(9.5, 2.8), (6.5, 13.2)], 1.5, ink);
            c.line(&[(7.4, 2.8), (12.2, 2.8)], 1.2, ink);
            c.line(&[(3.8, 13.2), (8.6, 13.2)], 1.2, ink);
        }
        Icon::Underline => {
            c.text(8.0, 6.9, "U", 10.4, ink, c.graph_font(false));
            c.line(&[(3.6, 13.8), (12.4, 13.8)], 1.25, ink);
        }
        Icon::Superscript => {
            c.text(6.0, 9.6, "x", 10.0, ink, c.graph_font(false));
            c.text(12.6, 4.4, "2", 6.5, p.accent, c.graph_font(true));
        }
        Icon::Subscript => {
            c.text(6.0, 7.2, "x", 10.0, ink, c.graph_font(false));
            c.text(12.6, 12.6, "2", 6.5, p.accent, c.graph_font(true));
        }
        Icon::FontLarger => {
            c.text(6.6, 8.8, "A", 11.2, ink, c.graph_font(false));
            c.poly(&[(13.5, 2.8), (11.6, 5.6), (15.4, 5.6)], p.accent, 0.0, p.accent);
        }
        Icon::FontSmaller => {
            c.text(6.4, 9.8, "A", 8.5, ink, c.graph_font(false));
            c.poly(&[(13.5, 13.2), (11.6, 10.4), (15.4, 10.4)], p.accent, 0.0, p.accent);
        }
        Icon::TextColor => {
            c.text(8.0, 6.6, "A", 10.8, ink, c.graph_font(false));
            c.rect((2.6, 12.5, 13.4, 14.8), 0.4, p.accent, 0.0, p.accent);
        }
        Icon::AlignLeft => {
            for (y, x1) in [(3.6, 13.8), (6.5, 10.0), (9.5, 13.8), (12.4, 9.0)] {
                c.line(&[(2.2, y), (x1, y)], 1.25, ink);
            }
        }
        Icon::Print => {
            c.rect((4.2, 1.8, 11.8, 6.2), 0.4, p.paper, 1.0, ink);
            c.rect((1.8, 6.0, 14.2, 11.8), 1.2, lerp(p.paper, ink, 0.16), 1.1, ink);
            c.rect((4.2, 9.4, 11.8, 14.2), 0.4, p.paper, 1.0, ink);
            c.line(&[(5.6, 11.4), (10.4, 11.4)], 0.85, p.accent);
            c.line(&[(5.6, 12.9), (9.0, 12.9)], 0.85, ink);
        }
        Icon::PageSetup => {
            c.rect((3.0, 1.6, 13.0, 14.4), 0.8, p.paper, 1.1, ink);
            let r = Rect::from_min_max(c.pos(5.0, 3.6), c.pos(11.0, 12.4));
            let corners =
                [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            c.painter.extend(Shape::dashed_line(
                &corners,
                c.stroke(0.9, p.accent),
                1.4 * c.k,
                1.0 * c.k,
            ));
        }
        Icon::Mail => {
            c.rect((1.6, 3.6, 14.4, 12.4), 1.0, p.paper, 1.15, ink);
            c.line(&[(2.0, 4.1), (8.0, 8.9), (14.0, 4.1)], 1.15, p.accent);
        }
        Icon::Word | Icon::PowerPoint => {
            let (accent, letter) = if icon == Icon::Word { (p.blue, "W") } else { (p.orange, "P") };
            c.rect((1.8, 1.8, 14.2, 14.2), 2.0, c.tint(accent, 0.12), 1.1, accent);
            c.text(8.0, 8.1, letter, 9.0, accent, c.graph_font(true));
        }
        _ => {}
    }
}

/// View controls and navigation icons.
fn draw_views(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Help => {
            c.circle(8.0, 8.0, 6.2, Color32::TRANSPARENT, 1.2, ink);
            c.text(8.0, 8.1, "?", 9.0, ink, c.graph_font(true));
        }
        Icon::Sun => {
            c.circle(8.0, 8.0, 3.0, Color32::TRANSPARENT, 1.25, ink);
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                let (s, co) = a.sin_cos();
                c.line(
                    &[(8.0 + 4.8 * co, 8.0 - 4.8 * s), (8.0 + 6.5 * co, 8.0 - 6.5 * s)],
                    1.2,
                    ink,
                );
            }
        }
        Icon::Moon => {
            c.circle(8.0, 8.4, 5.4, ink, 0.0, ink);
            c.circle(10.8, 5.8, 4.5, c.bg, 0.0, ink);
        }
        Icon::Gallery => {
            for (x, y) in [(2.2, 2.2), (8.8, 2.2), (2.2, 8.8), (8.8, 8.8)] {
                c.rect((x, y, x + 5.0, y + 5.0), 0.9, c.tint(ink, 0.12), 1.05, ink);
            }
        }
        Icon::ChevronLeft => c.line(&[(10.0, 3.2), (5.2, 8.0), (10.0, 12.8)], 1.5, ink),
        Icon::ChevronRight => c.line(&[(6.0, 3.2), (10.8, 8.0), (6.0, 12.8)], 1.5, ink),
        Icon::ZoomIn | Icon::ZoomOut => {
            c.circle(6.8, 6.8, 4.5, Color32::TRANSPARENT, 1.3, ink);
            c.line(&[(10.1, 10.1), (14.0, 14.0)], 1.8, ink);
            c.line(&[(4.7, 6.8), (8.9, 6.8)], 1.2, p.accent);
            if icon == Icon::ZoomIn {
                c.line(&[(6.8, 4.7), (6.8, 8.9)], 1.2, p.accent);
            }
        }
        Icon::Note => {
            c.poly(
                &[(2.2, 2.2), (13.8, 2.2), (13.8, 10.0), (10.0, 13.8), (2.2, 13.8)],
                c.tint(p.yellow, 0.25),
                1.05,
                ink,
            );
            c.line(&[(13.8, 10.0), (10.0, 10.0), (10.0, 13.8)], 1.0, ink);
            c.line(&[(4.6, 5.6), (11.2, 5.6)], 0.9, ink);
            c.line(&[(4.6, 8.0), (9.2, 8.0)], 0.9, ink);
        }
        Icon::Attach => {
            let mut pts = vec![(10.8, 5.0), (10.8, 11.0)];
            pts.extend(arc_points(8.3, 11.0, 2.5, 2.5, 0.0, -180.0));
            pts.push((5.8, 4.2));
            pts.extend(arc_points(7.6, 4.2, 1.8, 1.8, 180.0, 0.0));
            pts.push((9.4, 10.6));
            c.line(&pts, 1.2, ink);
        }
        Icon::OpenLink => {
            c.line(&[(8.0, 3.0), (3.0, 3.0), (3.0, 13.0), (13.0, 13.0), (13.0, 8.0)], 1.25, ink);
            c.line(&[(7.6, 8.4), (12.6, 3.4)], 1.3, p.accent);
            c.head((14.4, 1.6), (12.0, 4.0), 3.3, p.accent);
        }
        Icon::LinkedSheets => {
            c.line(&[(4.0, 4.2), (12.0, 4.2)], 1.0, ink);
            c.line(&[(4.8, 5.8), (7.2, 11.0)], 1.0, ink);
            c.line(&[(11.2, 5.8), (8.8, 11.0)], 1.0, ink);
            for (x, y) in [(4.0, 4.2), (12.0, 4.2), (8.0, 12.2)] {
                c.circle(x, y, 2.0, c.tint(p.accent, 0.24), 1.05, p.accent);
            }
        }
        _ => {}
    }
}

/// Sheet-kind icons for the navigator and status bar: uniform ink silhouette with a restrained
/// inner cue per section so the tree scans immediately without visual noise.
fn draw_sheet_kinds(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::DataSheet => {
            c.rect((1.8, 2.6, 14.2, 13.4), 0.9, p.paper, 0.0, ink);
            c.rect((1.8, 2.6, 14.2, 5.4), 0.9, c.tint(p.accent, 0.30), 0.0, p.accent);
            c.rect((1.8, 5.4, 5.0, 13.4), 0.0, c.tint(p.accent, 0.12), 0.0, p.accent);
            let grid = lerp(p.paper, ink, 0.38);
            c.line(&[(5.0, 2.6), (5.0, 13.4)], 0.75, grid);
            c.line(&[(9.6, 2.6), (9.6, 13.4)], 0.75, grid);
            c.line(&[(1.8, 8.2), (14.2, 8.2)], 0.75, grid);
            c.line(&[(1.8, 10.8), (14.2, 10.8)], 0.75, grid);
            c.rect((1.8, 2.6, 14.2, 13.4), 0.9, Color32::TRANSPARENT, 1.05, ink);
        }
        Icon::InfoSheet => {
            c.page(3.0, 1.6, 13.0, 14.4, 3.0, ink);
            c.circle(8.0, 6.2, 0.95, p.green, 0.0, p.green);
            c.rect((7.3, 8.1, 8.7, 12.2), 0.3, p.green, 0.0, p.green);
        }
        Icon::ResultsSheet => {
            c.page(3.0, 1.6, 13.0, 14.4, 3.0, ink);
            c.text(8.0, 9.4, "Σ", 8.2, p.purple, c.graph_font(true));
        }
        Icon::GraphSheet => {
            c.rect((1.8, 1.8, 14.2, 14.2), 1.1, p.paper, 1.05, ink);
            c.line(&[(4.0, 3.8), (4.0, 12.0), (12.4, 12.0)], 0.9, lerp(p.paper, ink, 0.55));
            c.line(&[(5.0, 10.4), (7.4, 7.0), (9.4, 8.5), (11.8, 4.8)], 1.3, p.orange);
        }
        Icon::LayoutSheet => {
            c.rect((2.4, 1.6, 13.6, 14.4), 0.9, p.paper, 1.05, ink);
            c.rect((4.0, 3.4, 7.5, 7.2), 0.4, c.tint(p.accent, 0.35), 0.0, ink);
            c.rect((8.5, 3.4, 12.0, 7.2), 0.4, c.tint(ink, 0.22), 0.0, ink);
            c.rect((4.0, 8.6, 7.5, 12.5), 0.4, c.tint(ink, 0.22), 0.0, ink);
            c.rect((8.5, 8.6, 12.0, 12.5), 0.4, c.tint(p.accent, 0.25), 0.0, ink);
        }
        _ => {}
    }
}

/// Tool, menu, and application action icons (`Find`, `Preferences`, `Calculator`, `Script`,
/// `Keyboard`, `Check`, `Demo`, `Close`, `Quit`).
fn draw_tools_and_ui(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::Find => {
            c.magnifier(6.6, 6.6, 4.2, ink);
        }
        Icon::Preferences => {
            for (y, x) in [(3.6, 5.5), (8.0, 10.6), (12.4, 6.8)] {
                c.line(&[(2.2, y), (13.8, y)], 1.15, ink);
                c.circle(x, y, 1.8, p.paper, 1.2, p.accent);
            }
        }
        Icon::Calculator => {
            c.rect((2.5, 1.6, 13.5, 14.4), 1.3, p.paper, 1.1, ink);
            c.rect((4.0, 3.1, 12.0, 5.7), 0.5, c.tint(p.accent, 0.22), 0.9, p.accent);
            for y in [8.0, 10.3, 12.5] {
                for x in [5.0, 8.0, 11.0] {
                    let col = if x > 10.0 && y > 11.0 { p.accent } else { ink };
                    c.circle(x, y, 0.85, col, 0.0, col);
                }
            }
        }
        Icon::Script => {
            c.rect((1.6, 2.4, 14.4, 13.6), 1.3, p.paper, 1.1, ink);
            c.rect((1.6, 2.4, 14.4, 5.0), 1.0, c.tint(ink, 0.14), 0.0, ink);
            c.line(&[(1.6, 5.0), (14.4, 5.0)], 0.9, ink);
            c.line(&[(4.2, 7.2), (6.8, 9.4), (4.2, 11.6)], 1.3, p.accent);
            c.line(&[(8.0, 11.4), (11.8, 11.4)], 1.3, ink);
        }
        Icon::Keyboard => {
            c.rect((1.6, 3.6, 14.4, 12.4), 1.3, p.paper, 1.1, ink);
            for y in [5.5, 7.8] {
                for x in [3.4, 6.0, 8.6, 11.2] {
                    c.rect((x, y, x + 1.5, y + 1.2), 0.3, c.tint(ink, 0.50), 0.0, ink);
                }
            }
            c.rect((4.6, 10.2, 11.4, 11.2), 0.3, p.accent, 0.0, p.accent);
        }
        Icon::Check => {
            c.line(&[(2.8, 8.4), (6.4, 12.0), (13.2, 4.4)], 1.75, p.accent);
        }
        Icon::Demo => {
            // Scientific specimen project sheet with a fitted dose-response curve.
            c.page(2.4, 1.6, 13.6, 14.4, 3.0, ink);
            c.line(&[(4.4, 6.2), (4.4, 12.0), (11.6, 12.0)], 0.9, lerp(p.paper, ink, 0.6));
            c.line(
                &[(4.9, 11.4), (6.6, 11.0), (8.0, 8.8), (9.6, 7.2), (11.4, 6.9)],
                1.35,
                p.accent,
            );
        }
        Icon::Close => {
            c.line(&[(4.4, 4.4), (11.6, 11.6)], 1.4, ink);
            c.line(&[(11.6, 4.4), (4.4, 11.6)], 1.4, ink);
        }
        Icon::Quit => {
            c.line(&[(8.6, 2.6), (3.0, 2.6), (3.0, 13.4), (8.6, 13.4)], 1.25, ink);
            c.line(&[(6.5, 8.0), (13.0, 8.0)], 1.35, p.red);
            c.head((14.4, 8.0), (11.2, 8.0), 3.1, p.red);
        }
        _ => {}
    }
}

/// View layout and object arrangement icons (`SplitView`, `ZoomFit`, `Rulers`, `Grid`,
/// `BringFront`, `SendBack`, `Group`).
fn draw_layout_and_arrange(icon: Icon, c: &Canvas<'_>) {
    let p = c.p;
    let ink = p.ink;
    match icon {
        Icon::SplitView => {
            c.rect((1.8, 2.6, 14.2, 13.4), 1.1, p.paper, 0.0, ink);
            c.rect((1.8, 2.6, 8.0, 13.4), 1.0, c.tint(p.accent, 0.16), 0.0, p.accent);
            c.line(&[(8.0, 2.6), (8.0, 13.4)], 1.1, p.accent);
            c.rect((1.8, 2.6, 14.2, 13.4), 1.1, Color32::TRANSPARENT, 1.1, ink);
        }
        Icon::ZoomFit => {
            c.rect((5.5, 5.5, 10.5, 10.5), 0.7, c.tint(p.accent, 0.18), 0.9, p.accent);
            c.line(&[(2.4, 5.2), (2.4, 2.4), (5.2, 2.4)], 1.3, ink);
            c.line(&[(10.8, 2.4), (13.6, 2.4), (13.6, 5.2)], 1.3, ink);
            c.line(&[(2.4, 10.8), (2.4, 13.6), (5.2, 13.6)], 1.3, ink);
            c.line(&[(10.8, 13.6), (13.6, 13.6), (13.6, 10.8)], 1.3, ink);
        }
        Icon::Rulers => {
            let fill = c.tint(ink, 0.12);
            c.rect((2.0, 2.0, 14.0, 5.4), 0.4, fill, 0.0, ink);
            c.rect((2.0, 2.0, 5.4, 14.0), 0.4, fill, 0.0, ink);
            c.line(
                &[
                    (2.0, 14.0),
                    (2.0, 2.0),
                    (14.0, 2.0),
                    (14.0, 5.4),
                    (5.4, 5.4),
                    (5.4, 14.0),
                    (2.0, 14.0),
                ],
                1.0,
                ink,
            );
            for t in [7.2, 9.6, 12.0] {
                c.line(&[(t, 5.4), (t, 3.6)], 0.9, p.accent);
                c.line(&[(5.4, t), (3.6, t)], 0.9, p.accent);
            }
        }
        Icon::Grid => {
            c.rect((2.0, 2.0, 14.0, 14.0), 0.9, p.paper, 0.0, ink);
            let line = c.tint(p.accent, 0.55);
            for t in [6.0, 10.0] {
                c.line(&[(t, 2.2), (t, 13.8)], 0.9, line);
                c.line(&[(2.2, t), (13.8, t)], 0.9, line);
            }
            c.rect((2.0, 2.0, 14.0, 14.0), 0.9, Color32::TRANSPARENT, 1.1, ink);
        }
        Icon::BringFront => {
            c.rect((6.0, 6.0, 13.8, 13.8), 0.9, p.paper, 1.0, ink);
            c.rect((2.2, 2.2, 10.0, 10.0), 0.9, c.tint(p.accent, 0.28), 1.15, p.accent);
        }
        Icon::SendBack => {
            c.rect((2.2, 2.2, 10.0, 10.0), 0.9, c.tint(p.accent, 0.28), 1.15, p.accent);
            c.rect((6.0, 6.0, 13.8, 13.8), 0.9, p.paper, 1.1, ink);
        }
        Icon::Group => {
            c.rect((2.2, 2.2, 13.8, 13.8), 0.7, Color32::TRANSPARENT, 0.9, ink);
            for (x, y) in [(2.2, 2.2), (13.8, 2.2), (2.2, 13.8), (13.8, 13.8)] {
                c.rect((x - 1.0, y - 1.0, x + 1.0, y + 1.0), 0.2, p.accent, 0.0, p.accent);
            }
            c.rect((4.4, 4.4, 8.8, 8.8), 0.7, c.tint(ink, 0.18), 1.0, ink);
            c.circle(10.0, 10.0, 2.3, c.tint(p.accent, 0.30), 1.0, p.accent);
        }
        _ => {}
    }
}
