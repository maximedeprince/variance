//! Vector icons of the interface.
//!
//! Every icon is drawn on a 16 × 16 grid with the egui painter, so it stays sharp at any
//! size and screen density and follows the theme: neutral outlines ("ink"), "paper" fills
//! for pages and labels, and one or two accent colors that make it recognizable at a
//! glance (blue for files and data, green for creating, red for deleting, orange for
//! graphs…). Disabled icons are drawn faded.

mod draw;

use crate::theme::{self, Palette};
use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Shape, Stroke, StrokeKind,
};

/// Vector icons used across the ribbon, navigator, status bar, and dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    // Files
    /// New project or file.
    NewFile,
    /// Open an existing project.
    Open,
    /// Recently opened files and templates.
    Recent,
    /// Generic project or data file document.
    File,
    /// Save the active project.
    Save,
    /// Save the active project under a new name or format.
    SaveAs,
    // Sheets
    /// Create a new sheet.
    NewSheet,
    /// Duplicate a sheet or family.
    Duplicate,
    /// Delete a sheet or object.
    Delete,
    /// Apply a color tag to a sheet.
    Highlight,
    /// Lock or unlock a sheet against edits and recalculation.
    Freeze,
    // Edit
    /// Undo the last transaction.
    Undo,
    /// Redo an undone transaction.
    Redo,
    /// Cut the current selection.
    Cut,
    /// Copy the current selection.
    Copy,
    /// Paste from the clipboard.
    Paste,
    /// Paste transposed or with options.
    PasteSpecial,
    // Analysis
    /// Open the analysis chooser.
    Analyze,
    /// Open the questions that lead to the right analysis.
    WhichTest,
    /// Nonlinear curve fitting.
    FitCurve,
    /// Simple linear regression.
    LinearFit,
    /// Two-group t test.
    TTest,
    /// One-way ANOVA.
    Anova,
    /// Kaplan-Meier survival curve.
    Survival,
    /// Descriptive statistics / box plot.
    BoxPlot,
    /// Analysis settings or inspector toggle gear.
    Params,
    /// Recalculate all analyses.
    Recalc,
    /// Repeat analyses and graphs from another table.
    RepeatOnTable,
    /// Re-run a Monte Carlo simulation.
    Dice,
    // Change
    /// Change graph type.
    GraphType,
    /// Format graph appearance.
    FormatGraph,
    /// Sort rows.
    Sort,
    /// Exclude or include selected values.
    Exclude,
    /// Number format and decimal places.
    NumberFormat,
    /// Graph color palette.
    Palette,
    /// Match graphs to an example graph.
    MatchGraphs,
    /// Format individual data points.
    Points,
    // Import / export
    /// Import data from a file.
    Import,
    /// Export the active sheet.
    Export,
    // Draw
    /// Place a text annotation.
    Text,
    /// Place a bordered text box.
    TextBox,
    /// Draw a straight line.
    Line,
    /// Draw an arrow.
    Arrow,
    /// Draw a labeled line.
    LineText,
    /// Draw a rectangle.
    Rect,
    /// Draw an ellipse.
    Ellipse,
    /// Draw an elliptic arc.
    Arc,
    /// Align, distribute, group, and order objects.
    Align,
    /// Place a raster picture.
    Picture,
    // Write
    /// Place an equation annotation.
    Equation,
    /// Insert a hooked constant or result value.
    Info,
    /// Embed a live data or results table.
    Table,
    /// Insert a Greek letter or special symbol.
    Greek,
    /// Add pairwise significance brackets.
    Pairwise,
    // Text format
    /// Toggle bold text.
    Bold,
    /// Toggle italic text.
    Italic,
    /// Toggle underlined text.
    Underline,
    /// Format text as superscript.
    Superscript,
    /// Format text as subscript.
    Subscript,
    /// Increase font size.
    FontLarger,
    /// Decrease font size.
    FontSmaller,
    /// Change text color.
    TextColor,
    /// Change text horizontal alignment.
    AlignLeft,
    // Print, send
    /// Print the active sheet.
    Print,
    /// Configure printer and page setup.
    PageSetup,
    /// Send by e-mail.
    Mail,
    /// Export to Microsoft Word.
    Word,
    /// Export to Microsoft PowerPoint.
    PowerPoint,
    // Views and navigation
    /// Open the user guide and statistics tutorial.
    Help,
    /// Switch to the light theme.
    Sun,
    /// Switch to the dark theme.
    Moon,
    /// Toggle the section thumbnail gallery.
    Gallery,
    /// Navigate to the previous sheet.
    ChevronLeft,
    /// Navigate to the next sheet.
    ChevronRight,
    /// Zoom in on a graph or layout.
    ZoomIn,
    /// Zoom out on a graph or layout.
    ZoomOut,
    /// Floating sticky note.
    Note,
    /// Sheet attachments and voice memos.
    Attach,
    /// Linked sheet family.
    LinkedSheets,
    /// Open a linked sheet or URL.
    OpenLink,
    // Tools, menus, and layout actions
    /// Search across the project.
    Find,
    /// Application preferences and settings sliders.
    Preferences,
    /// Statistical calculators.
    Calculator,
    /// Script editor and automation console.
    Script,
    /// Keyboard shortcuts reference.
    Keyboard,
    /// Active checkmark indicator for menus.
    Check,
    /// Built-in demonstration project showcase.
    Demo,
    /// Close the current project or panel.
    Close,
    /// Exit the application.
    Quit,
    /// Split view into two panes.
    SplitView,
    /// Fit page or reset zoom to 100%.
    ZoomFit,
    /// Toggle canvas rulers.
    Rulers,
    /// Toggle alignment grid or layout grid.
    Grid,
    /// Bring selected object to front.
    BringFront,
    /// Send selected object to back.
    SendBack,
    /// Group or ungroup canvas objects.
    Group,
    // Sheet kinds
    /// Data table sheet icon.
    DataSheet,
    /// Info/notes sheet icon.
    InfoSheet,
    /// Results sheet icon.
    ResultsSheet,
    /// Graph sheet icon.
    GraphSheet,
    /// Page layout sheet icon.
    LayoutSheet,
}

/// Drawing surface of one icon: grid coordinates (0–16) mapped onto a rectangle.
#[derive(Clone, Copy)]
pub(super) struct Canvas<'a> {
    /// Target egui painter.
    pub painter: &'a egui::Painter,
    /// Top-left corner of the icon square in screen coordinates.
    pub origin: Pos2,
    /// Scale factor (`side / 16.0`) mapping grid units to screen points.
    pub k: f32,
    /// Active theme palette.
    pub p: &'static Palette,
    /// Color behind the icon (used to cut holes).
    pub bg: Color32,
    /// Opacity factor (disabled icons).
    pub alpha: f32,
}

impl Canvas<'_> {
    /// Maps a point `(x, y)` on the 16 × 16 grid to screen coordinates.
    pub(super) fn pos(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x * self.k, y * self.k)
    }

    /// Applies the canvas opacity factor to `c`.
    pub(super) fn col(&self, c: Color32) -> Color32 {
        if self.alpha < 1.0 { c.gamma_multiply(self.alpha) } else { c }
    }

    /// Builds a scaled egui stroke in grid width `w` and color `c`.
    pub(super) fn stroke(&self, w: f32, c: Color32) -> Stroke {
        if w > 0.0 { Stroke::new(w * self.k, self.col(c)) } else { Stroke::NONE }
    }

    /// Light version of a color, on the paper of the theme.
    pub(super) fn tint(&self, c: Color32, amount: f32) -> Color32 {
        lerp(self.p.paper, c, amount)
    }

    /// Draws an open polyline through grid coordinates `pts`.
    pub(super) fn line(&self, pts: &[(f32, f32)], w: f32, c: Color32) {
        let v = pts.iter().map(|&(x, y)| self.pos(x, y)).collect();
        self.painter.add(Shape::line(v, self.stroke(w, c)));
    }

    /// Filled convex polygon.
    pub(super) fn poly(&self, pts: &[(f32, f32)], fill: Color32, w: f32, c: Color32) {
        let v = pts.iter().map(|&(x, y)| self.pos(x, y)).collect();
        self.painter.add(Shape::convex_polygon(v, self.col(fill), self.stroke(w, c)));
    }

    /// Draws a rounded rectangle spanning `(x0, y0)` to `(x1, y1)` on the 16 × 16 grid.
    pub(super) fn rect(
        &self,
        bounds: (f32, f32, f32, f32),
        r: f32,
        fill: Color32,
        w: f32,
        c: Color32,
    ) {
        let (x0, y0, x1, y1) = bounds;
        let rect = Rect::from_min_max(self.pos(x0, y0), self.pos(x1, y1));
        self.painter.rect(rect, r * self.k, self.col(fill), self.stroke(w, c), StrokeKind::Middle);
    }

    /// Draws a circle centered at `(cx, cy)` with radius `r`.
    pub(super) fn circle(&self, cx: f32, cy: f32, r: f32, fill: Color32, w: f32, c: Color32) {
        self.painter.circle(self.pos(cx, cy), r * self.k, self.col(fill), self.stroke(w, c));
    }

    /// Elliptic arc centered at `center` with radii `radii` and angles `angles` (degrees CCW).
    pub(super) fn arc(
        &self,
        center: (f32, f32),
        radii: (f32, f32),
        angles: (f32, f32),
        w: f32,
        c: Color32,
    ) {
        self.line(&arc_points(center.0, center.1, radii.0, radii.1, angles.0, angles.1), w, c);
    }

    /// Filled ellipse centered at `center` with radii `radii`.
    pub(super) fn ellipse(
        &self,
        center: (f32, f32),
        radii: (f32, f32),
        fill: Color32,
        w: f32,
        c: Color32,
    ) {
        let mut pts = arc_points(center.0, center.1, radii.0, radii.1, 0.0, 360.0);
        pts.pop();
        self.poly(&pts, fill, w, c);
    }

    /// Arrowhead with its tip at `tip`, pointing away from `from`.
    pub(super) fn head(&self, tip: (f32, f32), from: (f32, f32), size: f32, c: Color32) {
        let (dx, dy) = (tip.0 - from.0, tip.1 - from.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let (ux, uy) = (dx / len, dy / len);
        let base = (tip.0 - ux * size, tip.1 - uy * size);
        let half = size * 0.62;
        self.poly(
            &[
                tip,
                (base.0 - uy * half, base.1 + ux * half),
                (base.0 + uy * half, base.1 - ux * half),
            ],
            c,
            0.0,
            c,
        );
    }

    /// Draws a centered glyph text at `(x, y)` in grid size `size`.
    pub(super) fn text(&self, x: f32, y: f32, s: &str, size: f32, c: Color32, family: FontFamily) {
        self.painter.text(
            self.pos(x, y),
            Align2::CENTER_CENTER,
            s,
            FontId::new(size * self.k, family),
            self.col(c),
        );
    }

    /// Resolves the regular or bold graph font family for icon glyphs.
    pub(super) fn graph_font(&self, bold: bool) -> FontFamily {
        let name = if bold { theme::GRAPH_BOLD } else { theme::GRAPH };
        theme::family(self.painter.ctx(), name, FontFamily::Proportional)
    }

    /// Page with a folded corner.
    pub(super) fn page(&self, x0: f32, y0: f32, x1: f32, y1: f32, fold: f32, edge: Color32) {
        self.poly(
            &[(x0, y0), (x1 - fold, y0), (x1, y0 + fold), (x1, y1), (x0, y1)],
            self.p.paper,
            1.1,
            edge,
        );
        self.line(&[(x1 - fold, y0), (x1 - fold, y0 + fold), (x1, y0 + fold)], 1.0, edge);
    }

    /// Axes of a small chart.
    pub(super) fn axes(&self) {
        self.line(&[(2.0, 1.5), (2.0, 14.0), (14.5, 14.0)], 1.1, self.p.ink);
    }

    /// Architectural floppy disk glyph anchored at `(x, y)` and scaled by `s`.
    pub(super) fn floppy(&self, x: f32, y: f32, s: f32) {
        let p = self.p;
        let m = |v: f32| v * s;
        self.poly(
            &[
                (x + m(0.5), y + m(0.5)),
                (x + m(9.6), y + m(0.5)),
                (x + m(11.5), y + m(2.4)),
                (x + m(11.5), y + m(11.5)),
                (x + m(0.5), y + m(11.5)),
            ],
            p.paper,
            1.1,
            p.ink,
        );
        self.rect(
            (x + m(2.8), y + m(0.5), x + m(8.6), y + m(4.2)),
            m(0.4),
            self.tint(p.accent, 0.22),
            0.9,
            p.ink,
        );
        self.rect((x + m(2.6), y + m(6.8), x + m(9.4), y + m(11.5)), m(0.4), p.paper, 0.9, p.ink);
        self.line(&[(x + m(4.0), y + m(9.0)), (x + m(8.0), y + m(9.0))], 0.9, p.accent);
    }

    /// Architectural clipboard frame with top clip.
    pub(super) fn clipboard(&self) {
        let p = self.p;
        self.rect((2.5, 3.0, 12.2, 14.2), 1.2, p.paper, 1.1, p.ink);
        self.rect((5.0, 1.6, 9.7, 4.1), 0.8, self.tint(p.ink, 0.16), 1.0, p.ink);
    }

    /// Magnifying glass centered at `(cx, cy)` with lens radius `r`.
    pub(super) fn magnifier(&self, cx: f32, cy: f32, r: f32, c: Color32) {
        self.circle(cx, cy, r, self.tint(c, 0.12), 1.4, c);
        let d = r * 0.72;
        self.line(&[(cx + d, cy + d), (cx + d + 3.2, cy + d + 3.2)], 2.0, c);
    }
}

/// Linearly interpolates between two sRGB colors by `t` clamped to `[0, 1]`.
pub(super) fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        m(a.r(), b.r()),
        m(a.g(), b.g()),
        m(a.b(), b.b()),
        m(a.a(), b.a()),
    )
}

/// Samples points along an elliptic arc from `a0` to `a1` degrees counter-clockwise.
pub(super) fn arc_points(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    let n = ((a1 - a0).abs() / 9.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let t = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
            (cx + rx * t.cos(), cy - ry * t.sin())
        })
        .collect()
}

impl Icon {
    /// Draws the icon in `rect` (a square). `bg` is the color behind it.
    pub fn paint(
        self,
        painter: &egui::Painter,
        rect: Rect,
        p: &'static Palette,
        bg: Color32,
        enabled: bool,
    ) {
        let side = rect.width().min(rect.height());
        let origin = rect.center() - egui::vec2(side / 2.0, side / 2.0);
        let c = Canvas {
            painter,
            origin,
            k: side / 16.0,
            p,
            bg,
            alpha: if enabled { 1.0 } else { 0.30 },
        };
        draw::draw(self, &c);
    }

    /// Every icon (tests).
    #[cfg(test)]
    pub const ALL: [Icon; 101] = [
        Icon::NewFile,
        Icon::Open,
        Icon::Recent,
        Icon::File,
        Icon::Save,
        Icon::SaveAs,
        Icon::NewSheet,
        Icon::Duplicate,
        Icon::Delete,
        Icon::Highlight,
        Icon::Freeze,
        Icon::Undo,
        Icon::Redo,
        Icon::Cut,
        Icon::Copy,
        Icon::Paste,
        Icon::PasteSpecial,
        Icon::Analyze,
        Icon::WhichTest,
        Icon::FitCurve,
        Icon::LinearFit,
        Icon::TTest,
        Icon::Anova,
        Icon::Survival,
        Icon::BoxPlot,
        Icon::Params,
        Icon::Recalc,
        Icon::RepeatOnTable,
        Icon::Dice,
        Icon::GraphType,
        Icon::FormatGraph,
        Icon::Sort,
        Icon::Exclude,
        Icon::NumberFormat,
        Icon::Palette,
        Icon::MatchGraphs,
        Icon::Points,
        Icon::Import,
        Icon::Export,
        Icon::Text,
        Icon::TextBox,
        Icon::Line,
        Icon::Arrow,
        Icon::LineText,
        Icon::Rect,
        Icon::Ellipse,
        Icon::Arc,
        Icon::Align,
        Icon::Picture,
        Icon::Equation,
        Icon::Info,
        Icon::Table,
        Icon::Greek,
        Icon::Pairwise,
        Icon::Bold,
        Icon::Italic,
        Icon::Underline,
        Icon::Superscript,
        Icon::Subscript,
        Icon::FontLarger,
        Icon::FontSmaller,
        Icon::TextColor,
        Icon::AlignLeft,
        Icon::Print,
        Icon::PageSetup,
        Icon::Mail,
        Icon::Word,
        Icon::PowerPoint,
        Icon::Help,
        Icon::Sun,
        Icon::Moon,
        Icon::Gallery,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ZoomIn,
        Icon::ZoomOut,
        Icon::Note,
        Icon::Attach,
        Icon::LinkedSheets,
        Icon::OpenLink,
        Icon::Find,
        Icon::Preferences,
        Icon::Calculator,
        Icon::Script,
        Icon::Keyboard,
        Icon::Check,
        Icon::Demo,
        Icon::Close,
        Icon::Quit,
        Icon::SplitView,
        Icon::ZoomFit,
        Icon::Rulers,
        Icon::Grid,
        Icon::BringFront,
        Icon::SendBack,
        Icon::Group,
        Icon::DataSheet,
        Icon::InfoSheet,
        Icon::ResultsSheet,
        Icon::GraphSheet,
        Icon::LayoutSheet,
    ];
}

/// Icon of a kind of sheet.
pub fn sheet_icon(kind: variance_engine::core::SheetKind) -> Icon {
    use variance_engine::core::SheetKind as K;
    match kind {
        K::Data => Icon::DataSheet,
        K::Info => Icon::InfoSheet,
        K::Results => Icon::ResultsSheet,
        K::Graph => Icon::GraphSheet,
        K::Layout => Icon::LayoutSheet,
    }
}

/// Button with an icon and a text, drawn with the button style of the theme.
pub fn button(ui: &mut egui::Ui, icon: Icon, text: &str) -> egui::Response {
    button_inner(ui, icon, text, false)
}

/// Button with an icon, text, and a trailing dropdown chevron for opening a popup menu.
pub fn menu_button(ui: &mut egui::Ui, icon: Icon, text: &str) -> egui::Response {
    button_inner(ui, icon, text, true)
}

/// Compact icon-only button that opens a popup menu, matching the height and frame of [`button`].
pub fn icon_menu_button(ui: &mut egui::Ui, icon: Icon) -> egui::Response {
    let pad = ui.spacing().button_padding;
    let text_h = ui.text_style_height(&egui::TextStyle::Button);
    let height = ui.spacing().interact_size.y.max(text_h + 2.0 * pad.y).max(16.0 + 2.0 * pad.y);
    let width = (16.0 + 2.0 * pad.x).max(height);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let popup_open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
        let v =
            if popup_open { &ui.style().visuals.widgets.open } else { ui.style().interact(&resp) };
        ui.painter().rect(rect, v.corner_radius, v.weak_bg_fill, v.bg_stroke, StrokeKind::Inside);
        let p = theme::ui_palette(ui);
        let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0));
        icon.paint(ui.painter(), icon_rect, p, v.weak_bg_fill, ui.is_enabled());
    }
    resp
}

/// Shared implementation of [`button`] and [`menu_button`].
fn button_inner(ui: &mut egui::Ui, icon: Icon, text: &str, menu: bool) -> egui::Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let shown = crate::i18n::tr(text);
    let galley = ui.painter().layout_no_wrap(shown.into_owned(), font, ui.visuals().text_color());
    let pad = ui.spacing().button_padding;
    let height = ui.spacing().interact_size.y.max(galley.size().y + 2.0 * pad.y);
    let chevron_w = if menu { 13.0 } else { 0.0 };
    let size = egui::vec2(pad.x + 16.0 + 6.0 + galley.size().x + chevron_w + pad.x + 2.0, height);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let popup_open =
            menu && egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
        let v =
            if popup_open { &ui.style().visuals.widgets.open } else { ui.style().interact(&resp) };
        ui.painter().rect(rect, v.corner_radius, v.weak_bg_fill, v.bg_stroke, StrokeKind::Inside);
        let p = theme::ui_palette(ui);
        let icon_rect = Rect::from_center_size(
            egui::pos2(rect.left() + pad.x + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        );
        icon.paint(ui.painter(), icon_rect, p, v.weak_bg_fill, ui.is_enabled());
        let text_pos = egui::pos2(icon_rect.right() + 6.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, v.text_color());
        if menu {
            let cx = rect.right() - pad.x - 4.0;
            let cy = rect.center().y;
            let col = if ui.is_enabled() { p.text_weak } else { p.text_weak.gamma_multiply(0.4) };
            let pts = vec![
                egui::pos2(cx - 2.6, cy - 1.1),
                egui::pos2(cx, cy + 1.5),
                egui::pos2(cx + 2.6, cy - 1.1),
            ];
            ui.painter().add(Shape::line(pts, Stroke::new(1.15, col)));
        }
    }
    resp
}

/// Allocates and draws an icon of `size` points, inline in a layout.
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = theme::ui_palette(ui);
    icon.paint(ui.painter(), rect, p, ui.visuals().panel_fill, ui.is_enabled());
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon draws something, in both themes, enabled and disabled.
    #[test]
    fn every_icon_paints() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                for p in [&theme::LIGHT, &theme::DARK] {
                    for (k, icon) in Icon::ALL.into_iter().enumerate() {
                        let painter = ui.painter().clone();
                        let at = egui::pos2(
                            10.0 + 20.0 * (k % 30) as f32,
                            10.0 + 20.0 * (k / 30) as f32,
                        );
                        let rect = Rect::from_min_size(at, egui::vec2(16.0, 16.0));
                        icon.paint(&painter, rect, p, p.chrome, k % 2 == 0);
                    }
                }
            });
        });
        assert_eq!(Icon::ALL.len(), 101);
        let mut names: Vec<String> = Icon::ALL.iter().map(|i| format!("{i:?}")).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), Icon::ALL.len(), "icons listed twice");
    }
}
