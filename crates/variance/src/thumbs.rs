//! Pictures of the creation dialogs: previews of every graph type (drawn by the real
//! graph engine from sample data, without texts, so that they show exactly what will be
//! created) and small pictures of the format of each table type.

use eframe::egui::{self, Color32, Rect, Sense};
use std::collections::HashMap;
use variance_engine::core::graph::GraphKind;
use variance_engine::core::table::{DataTable, GridCol, XFormat, YFormat};
use variance_engine::core::{GraphSpec, Project, SheetContent, TableKind};
use variance_engine::render::{DisplayList, Prim, RenderOptions};

thread_local! {
    static PREVIEWS: std::cell::RefCell<HashMap<(TableKind, GraphKind), Option<DisplayList>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// Sample table shown in the previews of a table type.
fn sample_table(kind: TableKind) -> Option<DataTable> {
    variance_engine::samples::sample(kind, 0)
}

/// Preview of a graph type for a table type (computed once).
pub fn preview(table: TableKind, graph: GraphKind) -> Option<DisplayList> {
    PREVIEWS.with(|cache| {
        cache
            .borrow_mut()
            .entry((table, graph))
            .or_insert_with(|| {
                let t = sample_table(table)?;
                let n = t.datasets.len();
                let mut p = Project::new();
                let id = p.add_sheet("Sample", SheetContent::Data(t)).ok()?;
                let mut spec = GraphSpec::new(id, table, &(0..n).collect::<Vec<_>>());
                spec.set_kind(graph);
                spec.show_title = false;
                spec.legend.show = false;
                spec.width = 120.0;
                spec.height = 86.0;
                spec.x_axis.title.clear();
                spec.y_axis.title.clear();
                spec.risk_table = None;
                Some(variance_engine::render::graph::render_spec(
                    &p,
                    &spec,
                    RenderOptions::default(),
                ))
            })
            .clone()
    })
}

/// Paints a display list centered on its tight visual bounds inside `rect`.
fn paint_centered(painter: &egui::Painter, d: &DisplayList, rect: Rect, pad: f32) {
    let (bx0, by0, bx1, by1) =
        d.content_bounds().unwrap_or((0.0, 0.0, d.width.max(1.0), d.height.max(1.0)));
    let (bx0, by0, bx1, by1) = (bx0 - pad, by0 - pad, bx1 + pad, by1 + pad);
    let bw = (bx1 - bx0).max(1.0);
    let bh = (by1 - by0).max(1.0);
    let zoom = (rect.width() / bw).min(rect.height() / bh);
    let size = egui::vec2(bw * zoom, bh * zoom);
    let top_left = rect.center() - size / 2.0;
    let origin = top_left - egui::vec2(bx0 * zoom, by0 * zoom);
    crate::paint::paint(&painter.with_clip_rect(rect), d, origin, zoom, &[]);
}

/// Paints a display list scaled and centered into `rect`, without its texts: a pictogram.
pub fn paint_pictogram(painter: &egui::Painter, dl: &DisplayList, rect: Rect) {
    let mut d = dl.clone();
    d.items.retain(|it| !matches!(it.prim, Prim::Text { .. }));
    d.background = None;
    paint_centered(painter, &d, rect, 2.0);
}

/// Paints a full display list (including text) scaled and visually centered inside `rect`.
pub fn paint_fitted(painter: &egui::Painter, dl: &DisplayList, rect: Rect) {
    let mut d = dl.clone();
    d.background = None;
    paint_centered(painter, &d, rect, 2.0);
}

/// A selectable tile showing the preview of a graph type. Returns the response.
pub fn graph_tile(
    ui: &mut egui::Ui,
    table: TableKind,
    graph: GraphKind,
    selected: bool,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    paint_tile(ui, rect, table, graph, selected, resp.hovered());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(crate::i18n::tr(graph.label()).as_ref())
}

/// Picture of a graph type that is not a choice (the Start window shows the graph a new
/// table gets): no highlight under the pointer.
pub fn graph_picture(ui: &mut egui::Ui, table: TableKind, graph: GraphKind, size: egui::Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = crate::theme::ui_palette(ui);
    ui.painter().rect_filled(rect, 4.0, Color32::WHITE);
    ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    if let Some(dl) = preview(table, graph) {
        paint_pictogram(ui.painter(), &dl, rect.shrink(9.0));
    }
}

/// Paints a graph thumbnail card (uniform white paper card, centered pictogram, and outer
/// hover/selection ring so every tile aligns identically).
fn paint_tile(
    ui: &egui::Ui,
    rect: Rect,
    table: TableKind,
    graph: GraphKind,
    selected: bool,
    hovered: bool,
) {
    let p = crate::theme::ui_palette(ui);
    let card = rect.shrink(2.5);
    if selected {
        ui.painter().rect_filled(rect, 6.0, p.selection);
        ui.painter().rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.5, p.accent),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    ui.painter().rect_filled(card, 4.0, Color32::WHITE);
    let card_stroke = if selected {
        egui::Stroke::new(1.0, p.accent.gamma_multiply(0.45))
    } else if hovered {
        egui::Stroke::new(1.0, p.accent.gamma_multiply(0.65))
    } else {
        egui::Stroke::new(1.0, p.border)
    };
    ui.painter().rect_stroke(card, 4.0, card_stroke, egui::StrokeKind::Inside);
    if let Some(dl) = preview(table, graph) {
        paint_pictogram(ui.painter(), &dl, card.shrink(9.0));
    }
}

/// Example titles used by the picture of a table format.
fn example(kind: TableKind) -> (Vec<&'static str>, Vec<&'static str>, &'static str) {
    match kind {
        TableKind::XY => (vec!["Wild type", "Mutant"], vec![], "Time (h)"),
        TableKind::Column | TableKind::Nested => (vec!["Placebo", "Drug"], vec![], ""),
        TableKind::Grouped => (vec!["Placebo", "Drug"], vec!["Day 1", "Day 7"], ""),
        TableKind::Contingency => (vec!["Improved", "Unchanged"], vec!["Drug", "Placebo"], ""),
        TableKind::Survival => (vec!["Arm 1", "Arm 2"], vec![], "Months"),
        TableKind::PartsOfWhole => (vec!["Count"], vec!["Type 1", "Type 2"], ""),
        TableKind::MultipleVariables => (vec!["Age", "Weight", "Dose", "Response"], vec![], ""),
    }
}

/// Drawing parameters for the miniature table-format schematic.
struct TablePreview<'a> {
    /// Clipped painter covering the schematic rectangle.
    painter: egui::Painter,
    /// Bounding rectangle of the schematic.
    rect: Rect,
    /// Active UI palette.
    palette: &'static crate::theme::Palette,
    /// Width and height of one data column cell.
    cell: egui::Vec2,
    /// Width of the leading row-title column.
    title_w: f32,
    /// Grid-line stroke.
    grid: egui::Stroke,
    /// Regular label font.
    small: egui::FontId,
    /// Subcolumn and row-number font.
    tiny: egui::FontId,
    /// Sample data table supplying column and dataset titles.
    table: &'a DataTable,
    /// Table kind being illustrated.
    kind: TableKind,
    /// Selected X column format.
    x_format: XFormat,
    /// Example X title for numeric X columns.
    x_title: &'static str,
    /// Example row labels shown in rows 1 and 2.
    rows: &'a [&'static str],
}

impl TablePreview<'_> {
    /// Left X coordinate of grid column `i`.
    fn col_x(&self, i: usize) -> f32 {
        if i == 0 {
            self.rect.left()
        } else {
            self.rect.left() + self.title_w + self.cell.x * (i - 1) as f32
        }
    }

    /// Width of grid column `i`.
    fn col_w(&self, i: usize) -> f32 {
        if i == 0 { self.title_w } else { self.cell.x }
    }

    /// Top Y coordinate of schematic row `r`.
    fn row_y(&self, r: usize) -> f32 {
        self.rect.top() + self.cell.y * r as f32
    }

    /// Paints one column of the table schematic.
    fn paint_column(&self, i: usize, col: &GridCol) {
        let x = self.col_x(i);
        let w = self.col_w(i);
        let center = |row: usize| egui::pos2(x + w / 2.0, self.row_y(row) + self.cell.y / 2.0);
        match col {
            GridCol::RowTitle => self.paint_row_titles(x, w),
            GridCol::X => {
                self.painter.text(
                    center(0),
                    egui::Align2::CENTER_CENTER,
                    "X",
                    self.small.clone(),
                    self.palette.text,
                );
                let title = match self.x_format {
                    XFormat::Dates => "Date",
                    XFormat::ElapsedTime => "Time",
                    XFormat::StartEndDates => "Start",
                    _ => self.x_title,
                };
                self.painter.text(
                    center(1),
                    egui::Align2::CENTER_CENTER,
                    crate::i18n::tr(title),
                    self.small.clone(),
                    self.palette.text,
                );
                self.painter.text(
                    center(2),
                    egui::Align2::CENTER_CENTER,
                    "X",
                    self.tiny.clone(),
                    self.palette.text_weak,
                );
            }
            GridCol::XError => {
                self.painter.text(
                    center(2),
                    egui::Align2::CENTER_CENTER,
                    crate::i18n::tr("Err-X"),
                    self.tiny.clone(),
                    self.palette.text_weak,
                );
            }
            GridCol::Y(d, s) => self.paint_y_column(x, w, *d, *s),
        }
        if !matches!(col, GridCol::Y(..)) {
            self.painter.line_segment(
                [egui::pos2(x, self.rect.top()), egui::pos2(x, self.rect.bottom())],
                self.grid,
            );
        }
    }

    /// Paints the leading row-title header and sample row labels.
    fn paint_row_titles(&self, x: f32, w: f32) {
        self.painter.text(
            egui::pos2(x + w / 2.0, self.row_y(1)),
            egui::Align2::CENTER_CENTER,
            crate::i18n::tr(self.kind.label()),
            self.small.clone(),
            self.palette.accent,
        );
        for r in 0..2 {
            let label = self.rows.get(r).copied().unwrap_or_default();
            let y = self.row_y(3 + r) + self.cell.y / 2.0;
            self.painter.text(
                egui::pos2(x + 16.0, y),
                egui::Align2::LEFT_CENTER,
                crate::i18n::tr(label),
                self.small.clone(),
                self.palette.text,
            );
            self.painter.text(
                egui::pos2(x + 4.0, y),
                egui::Align2::LEFT_CENTER,
                format!("{}", r + 1),
                self.tiny.clone(),
                self.palette.text_weak,
            );
        }
    }

    /// Paints one Y data set subcolumn, plus the spanning group header on subcolumn 0.
    fn paint_y_column(&self, x: f32, w: f32, d: usize, s: usize) {
        let ds = &self.table.datasets[d];
        let n = ds.subcolumns.len();
        if s == 0 {
            let span = Rect::from_min_size(
                egui::pos2(x, self.row_y(0)),
                egui::vec2(w * n as f32, self.cell.y * 2.0),
            );
            let letter = variance_engine::core::table::letter(d);
            self.painter.text(
                egui::pos2(span.center().x, self.row_y(0) + self.cell.y / 2.0),
                egui::Align2::CENTER_CENTER,
                letter,
                self.small.clone(),
                self.palette.text_weak,
            );
            self.painter.text(
                egui::pos2(span.center().x, self.row_y(1) + self.cell.y / 2.0),
                egui::Align2::CENTER_CENTER,
                crate::i18n::tr(&ds.title),
                self.small.clone(),
                self.palette.text,
            );
            self.painter.line_segment([span.left_top(), span.left_bottom()], self.grid);
        }
        let sub = if n > 1 {
            ds.subcolumn_titles.get(s).cloned().unwrap_or_else(|| {
                if self.kind == TableKind::Nested {
                    format!("Rep {}", d * n + s + 1)
                } else {
                    format!("{}{}", variance_engine::core::table::letter(d), s + 1)
                }
            })
        } else if self.kind == TableKind::Survival {
            "Y".to_string()
        } else {
            String::new()
        };
        self.painter.text(
            egui::pos2(x + w / 2.0, self.row_y(2) + self.cell.y / 2.0),
            egui::Align2::CENTER_CENTER,
            sub,
            self.tiny.clone(),
            self.palette.text_weak,
        );
        self.painter.line_segment(
            [egui::pos2(x, self.row_y(2)), egui::pos2(x, self.rect.bottom())],
            self.grid,
        );
    }
}

/// Picture of the layout of a table with the chosen options: group headers, data set
/// titles, subcolumns and the first two rows.
pub fn table_format(
    ui: &mut egui::Ui,
    kind: TableKind,
    x_format: XFormat,
    y_format: YFormat,
    replicates: usize,
) {
    let (sets, rows, x_title) = example(kind);
    let mut table = DataTable::new(kind, y_format, replicates.clamp(1, 4), sets.len(), 2);
    table.set_x_format(x_format);
    for (d, name) in sets.iter().enumerate() {
        table.datasets[d].title = name.to_string();
    }
    for (r, name) in rows.iter().enumerate() {
        table.row_titles[r] = name.to_string();
    }
    let cols = table.grid_columns();
    let palette = crate::theme::ui_palette(ui);
    let cell = egui::vec2(46.0, 17.0);
    let title_w = 74.0;
    let width = title_w + cell.x * (cols.len() - 1) as f32;
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width + 2.0, cell.y * 5.0 + 2.0), Sense::hover());
    let draw = TablePreview {
        painter: ui.painter_at(rect.expand(1.0)),
        rect,
        palette,
        cell,
        title_w,
        grid: egui::Stroke::new(0.6, palette.border_strong),
        small: egui::FontId::proportional(9.5),
        tiny: egui::FontId::proportional(8.5),
        table: &table,
        kind,
        x_format,
        x_title,
        rows: &rows,
    };
    draw.painter.rect_filled(rect, 4.0, palette.surface);
    let header = Rect::from_min_max(rect.min, egui::pos2(rect.right(), draw.row_y(2)));
    draw.painter.rect_filled(header, 4.0, palette.faint);
    // Row 0: group letters; row 1: titles; row 2: subcolumns; rows 3-4: data rows.
    for (i, c) in cols.iter().enumerate() {
        draw.paint_column(i, c);
    }
    for r in [2usize, 3, 4] {
        draw.painter.line_segment(
            [egui::pos2(rect.left(), draw.row_y(r)), egui::pos2(rect.right(), draw.row_y(r))],
            draw.grid,
        );
    }
    draw.painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(0.8, palette.border_strong),
        egui::StrokeKind::Inside,
    );
}
