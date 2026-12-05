//! Data table dialogs: Fill with a Series, Paste Special, Insert/Delete rows or data sets,
//! Decimal Places, Column Width, Column Titles, and Point Style.

use super::{buttons, window};
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::style::{Color, SymbolShape};
use variance_engine::core::table::GridCol;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::io::import::{FirstColumn, Header, ImportOptions};

/// Create series dialog state.
pub struct SeriesState {
    /// Starting numeric value of the generated series.
    start: f64,
    /// Increment, multiplier, or power step applied between consecutive values.
    step: f64,
    /// Number of values to generate.
    count: usize,
    /// How each value comes from the one above it.
    rule: SeriesRule,
}

/// How each value of a series comes from the value above it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SeriesRule {
    /// Plus the step.
    Add,
    /// Times the step (concentrations).
    Multiply,
    /// Divided by the step (dilutions).
    Divide,
}

impl Default for SeriesState {
    fn default() -> Self {
        Self { start: 1.0, step: 1.0, count: 10, rule: SeriesRule::Add }
    }
}

/// Shows the Fill with a Series dialog; returns `false` once closed.
pub(super) fn series(ctx: &egui::Context, app: &mut App, st: &mut SeriesState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Fill with a Series").open(&mut open).show(ctx, |ui| {
        ui.label(tr("Fills the column of the cursor, starting at the cursor row."));
        ui.horizontal(|ui| {
            ui.label(tr("First value"));
            ui.add(egui::DragValue::new(&mut st.start).speed(0.1));
            ui.label(tr("Count"));
            ui.add(egui::DragValue::new(&mut st.count).range(1..=100_000));
        });
        ui.horizontal(|ui| {
            ui.label(tr("Each value is the one above it"));
            crate::theme::combo_box("series_rule")
                .selected_text(tr(match st.rule {
                    SeriesRule::Add => "plus",
                    SeriesRule::Multiply => "times",
                    SeriesRule::Divide => "divided by",
                }))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut st.rule, SeriesRule::Add, tr("plus"));
                    ui.selectable_value(&mut st.rule, SeriesRule::Multiply, tr("times"));
                    ui.selectable_value(
                        &mut st.rule,
                        SeriesRule::Divide,
                        tr("divided by (dilution)"),
                    );
                });
            ui.add(egui::DragValue::new(&mut st.step).speed(0.1));
        });
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                if let Some(id) = app.session.current {
                    let (row, col) = app
                        .session
                        .project
                        .sheet(id)
                        .and_then(|s| s.as_table())
                        .map_or(app.ui.table.cursor, |t| crate::views::table::grid_cursor(app, t));
                    let (a, s, n, rule) = (st.start, st.step, st.count, st.rule);
                    if rule != SeriesRule::Add && s == 0.0 {
                        app.status("A factor of 0 makes no series");
                        return;
                    }
                    let _ = app.session.edit_table(id, "Create series", |t| {
                        let c = t.grid_columns().get(col).copied().unwrap_or(GridCol::X);
                        let mut v = a;
                        for k in 0..n {
                            t.set_number(c, row + k, v);
                            v = match rule {
                                SeriesRule::Add => a + s * (k + 1) as f64,
                                SeriesRule::Multiply => v * s,
                                SeriesRule::Divide => v / s,
                            };
                        }
                    });
                }
                close = true;
            }
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
    });
    open && !close
}

/// State of the Format Points dialog.
#[derive(Debug, Clone)]
pub struct FormatPoints {
    /// Target data or results sheet containing the formatted points.
    sheet: SheetId,
    /// Output table index when `sheet` is a results sheet.
    output: Option<usize>,
    /// Data sets (1-based, inclusive).
    datasets: (usize, usize),
    /// Rows (1-based, inclusive).
    rows: (usize, usize),
    /// Total number of data sets in the target table.
    n_datasets: usize,
    /// Total number of rows in the target table.
    n_rows: usize,
    /// Optional fill/stroke color override applied to selected points.
    color: Option<Color>,
    /// Optional marker shape override applied to selected points.
    symbol: Option<SymbolShape>,
    /// Optional symbol diameter override in points.
    size: Option<f32>,
    /// When `true`, clears all per-point overrides on the selected range.
    revert: bool,
}

impl FormatPoints {
    /// Dialog for the selection of the current data table, or for the output table shown
    /// in the current results.
    pub fn new(app: &App) -> Option<Self> {
        let (sheet, kind) = app.current()?;
        let (output, table, rows, datasets) = match kind {
            SheetKind::Data => {
                let t = app.session.project.table(sheet, None)?;
                let st = &app.ui.table;
                let rows = (st.cursor.0.min(st.anchor.0) + 1, st.cursor.0.max(st.anchor.0) + 1);
                let (c0, c1) = (st.cursor.1.min(st.anchor.1), st.cursor.1.max(st.anchor.1));
                let ds: Vec<usize> = (c0..=c1)
                    .filter_map(|c| match crate::views::table::column_at(app, t, c) {
                        Some(GridCol::Y(d, _)) => Some(d),
                        _ => None,
                    })
                    .collect();
                let datasets = match (ds.iter().min(), ds.iter().max()) {
                    (Some(a), Some(b)) => (a + 1, b + 1),
                    _ => (1, 1),
                };
                (None, t, rows, datasets)
            }
            SheetKind::Results => {
                // The output table shown (not a page of results), at the selected value.
                let r = app.session.project.sheet(sheet)?.as_results()?;
                let book = r.book.as_ref()?;
                let output = app.ui.results_tab.checked_sub(book.tabs.len())?;
                let t = &book.outputs.get(output)?.table;
                let (row, col) = app.ui.results_cursor;
                let row = row.min(t.n_rows.saturating_sub(1)) + 1;
                let set = match t.grid_columns().get(col) {
                    Some(GridCol::Y(d, _)) => d + 1,
                    _ => 1,
                };
                (Some(output), t, (row, row), (set, set))
            }
            _ => return None,
        };
        Some(Self {
            sheet,
            output,
            n_datasets: table.datasets.len().max(1),
            n_rows: table.n_rows.max(1),
            datasets,
            rows,
            color: Some(Color::rgb(220, 30, 30)),
            symbol: None,
            size: None,
            revert: false,
        })
    }

    /// Expands the 1-based dataset/row ranges into 0-based `(dataset, row)` pairs.
    fn cells(&self) -> Vec<(usize, usize)> {
        let (d0, d1) = (
            self.datasets.0.min(self.datasets.1).max(1) - 1,
            self.datasets.0.max(self.datasets.1).max(1) - 1,
        );
        let (r0, r1) =
            (self.rows.0.min(self.rows.1).max(1) - 1, self.rows.0.max(self.rows.1).max(1) - 1);
        (d0..=d1).flat_map(|d| (r0..=r1).map(move |r| (d, r))).collect()
    }
}

/// Shows the Point Style dialog for overriding individual plotted points; returns `false` once closed.
pub(super) fn format_points(ctx: &egui::Context, app: &mut App, st: &mut FormatPoints) -> bool {
    let mut open = true;
    let mut close = false;
    window("Point Style").default_width(380.0).open(&mut open).show(ctx, |ui| {
        ui.label(tr("Points (or bars) given their own format in every graph of these values:"));
        egui::Grid::new("fp_cells").num_columns(4).show(ui, |ui| {
            ui.label(tr("Data sets from"));
            ui.add(egui::DragValue::new(&mut st.datasets.0).range(1..=st.n_datasets));
            ui.label(tr("to"));
            ui.add(egui::DragValue::new(&mut st.datasets.1).range(1..=st.n_datasets));
            ui.end_row();
            ui.label(tr("Rows from"));
            ui.add(egui::DragValue::new(&mut st.rows.0).range(1..=st.n_rows));
            ui.label(tr("to"));
            ui.add(egui::DragValue::new(&mut st.rows.1).range(1..=st.n_rows));
            ui.end_row();
        });
        ui.separator();
        ui.radio_value(&mut st.revert, false, tr("Give these points this format:"));
        ui.add_enabled_ui(!st.revert, |ui| {
            ui.horizontal(|ui| {
                let mut on = st.color.is_some();
                if ui.checkbox(&mut on, tr("Color")).changed() {
                    st.color = on.then_some(Color::rgb(220, 30, 30));
                }
                if let Some(c) = st.color.as_mut() {
                    let mut rgb = [c.r, c.g, c.b];
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        *c = Color::rgb(rgb[0], rgb[1], rgb[2]);
                    }
                }
            });
            ui.horizontal(|ui| {
                let mut on = st.symbol.is_some();
                if ui.checkbox(&mut on, tr("Symbol")).changed() {
                    st.symbol = on.then_some(SymbolShape::Diamond);
                }
                if let Some(s) = st.symbol.as_mut() {
                    crate::theme::combo_box("fp_symbol").selected_text(tr(s.label())).show_ui(
                        ui,
                        |ui| {
                            // Every visible shape (a "None" symbol would hide the points).
                            for x in
                                SymbolShape::ALL.into_iter().filter(|x| *x != SymbolShape::None)
                            {
                                ui.selectable_value(s, x, tr(x.label()));
                            }
                        },
                    );
                }
            });
            ui.horizontal(|ui| {
                let mut on = st.size.is_some();
                if ui.checkbox(&mut on, tr("Size")).changed() {
                    st.size = on.then_some(9.0);
                }
                if let Some(z) = st.size.as_mut() {
                    ui.add(egui::DragValue::new(z).range(1.0..=40.0).speed(0.2).suffix(" pt"));
                }
            });
        });
        ui.radio_value(&mut st.revert, true, tr("Restore the data set format for these points"));
        let (ok, cancel) = buttons(ui);
        if ok {
            let look = if st.revert {
                variance_engine::core::table::PointFormat::default()
            } else {
                variance_engine::core::table::PointFormat {
                    color: st.color,
                    symbol: st.symbol,
                    size: st.size,
                    ..Default::default()
                }
            };
            let cells = st.cells();
            let n = cells.len();
            let r = app.session.format_points(st.sheet, st.output, &cells, &look);
            match r {
                Ok(()) => app.status(crate::i18n::tr_args("{} point(s) formatted", &[&n])),
                Err(e) => app.status(e.to_string()),
            }
            close = true;
        }
        if cancel {
            close = true;
        }
    });
    open && !close
}

/// Paste Special: clipboard text pasted with import options.
pub struct PasteSpecial {
    /// Target data table receiving the pasted values.
    table: SheetId,
    /// Top-left `(row, column)` grid position where pasting begins.
    at: (usize, usize),
    /// Raw clipboard text to parse.
    text: String,
    /// Selected delimiter index (`0` Auto, `1` Tab, `2` Comma, `3` Semicolon, `4` Spaces).
    delimiter: usize,
    /// Whether the first line contains column titles.
    header: Header,
    /// Swap rows and columns before pasting.
    transpose: bool,
    /// Treat values followed by `*` as excluded cells.
    asterisk: bool,
    /// Number of leading rows to skip before importing.
    skip: usize,
    /// Keep every `every`-th row (`1` keeps all rows).
    every: usize,
    /// Comma-separated tokens treated as missing values.
    missing: String,
}

impl PasteSpecial {
    /// Dialog for the clipboard text, pasted at the cursor of `table`.
    pub fn new(table: SheetId, at: (usize, usize), text: String) -> Self {
        Self {
            table,
            at,
            text,
            delimiter: 0,
            header: Header::No,
            transpose: false,
            asterisk: true,
            skip: 0,
            every: 1,
            missing: "NA, N/A, ., NaN".into(),
        }
    }

    /// Builds [`ImportOptions`] from the current dialog selections.
    fn options(&self) -> ImportOptions {
        ImportOptions {
            delimiter: [None, Some('\t'), Some(','), Some(';'), Some(' ')][self.delimiter.min(4)],
            header: self.header,
            first_column: FirstColumn::Data,
            skip_rows: self.skip,
            every_nth: self.every.max(1),
            missing: self
                .missing
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            asterisk_excluded: self.asterisk,
            transpose: self.transpose,
            ..Default::default()
        }
    }
}

/// Shows the Paste Special dialog; returns `false` once closed.
pub(super) fn paste_special(ctx: &egui::Context, app: &mut App, st: &mut PasteSpecial) -> bool {
    // Index order matches `delimiter` (0 = detect automatically).
    const SEPARATORS: [&str; 5] = ["Detect", "Tab", "Comma", "Semicolon", "Space"];
    let mut open = true;
    let mut close = false;
    window("Paste Special").default_width(560.0).open(&mut open).show(ctx, |ui| {
        ui.label(tr("Text from the clipboard (you can edit it):"));
        ui.add(
            egui::TextEdit::multiline(&mut st.text)
                .desired_rows(6)
                .desired_width(f32::INFINITY)
                .code_editor(),
        );
        egui::Grid::new("ps").num_columns(2).show(ui, |ui| {
            ui.label(tr("Separator"));
            crate::theme::combo_box("ps_sep")
                .selected_text(tr(SEPARATORS[st.delimiter.min(SEPARATORS.len() - 1)]))
                .show_ui(ui, |ui| {
                    for (i, n) in SEPARATORS.into_iter().enumerate() {
                        ui.selectable_value(&mut st.delimiter, i, tr(n));
                    }
                });
            ui.end_row();
            ui.label(tr("First row"));
            let header = match st.header {
                Header::No => "Data",
                Header::Yes => "Column titles",
                Header::Auto => "Detect",
            };
            crate::theme::combo_box("ps_head").selected_text(tr(header)).show_ui(ui, |ui| {
                ui.selectable_value(&mut st.header, Header::No, tr("Data"));
                ui.selectable_value(&mut st.header, Header::Yes, tr("Column titles"));
                ui.selectable_value(&mut st.header, Header::Auto, tr("Detect"));
            });
            ui.end_row();
            ui.label(tr("Skip first rows"));
            ui.add(egui::DragValue::new(&mut st.skip).range(0..=10_000));
            ui.end_row();
            ui.label(tr("Keep one row out of"));
            ui.add(egui::DragValue::new(&mut st.every).range(1..=1000));
            ui.end_row();
            ui.label(tr("Missing values"));
            ui.text_edit_singleline(&mut st.missing);
            ui.end_row();
        });
        ui.checkbox(&mut st.transpose, tr("Transpose (rows become columns)"));
        ui.checkbox(&mut st.asterisk, tr("Values followed by * are pasted as excluded"));
        let opts = st.options();
        let preview = variance_engine::io::import::parse_text(&st.text, &opts)
            .map(|g| variance_engine::io::import::filter_grid(g, &opts).0)
            .unwrap_or_default();
        let cols = preview.iter().map(Vec::len).max().unwrap_or(0);
        ui.label(crate::i18n::tr_args(
            "{} row(s) × {} column(s) will be pasted at row {}, column {}.",
            &[&preview.len(), &cols, &(st.at.0 + 1), &st.at.1],
        ));
        let (ok, cancel) = buttons(ui);
        if ok {
            let (row, col) = st.at;
            let r = app.session.edit_table(st.table, "Paste special", |t| {
                variance_engine::io::import::insert_into(t, &preview, row, col);
            });
            if let Err(e) = r {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Insert… / Delete… dialog on a data table.
pub struct Cells {
    /// Target data table sheet.
    table: SheetId,
    /// `true` to insert cells; `false` to delete them.
    insert: bool,
    /// `true` to operate on rows; `false` to operate on data sets.
    rows: bool,
    /// Active cursor row index (0-based).
    row: usize,
    /// Active cursor data set index (0-based).
    dataset: usize,
    /// Number of rows or data sets to insert or delete.
    count: usize,
}

impl Cells {
    /// Dialog at the cursor of a table (row and data set of the cursor).
    pub fn new(table: SheetId, insert: bool, row: usize, dataset: usize) -> Self {
        Self { table, insert, rows: true, row, dataset, count: 1 }
    }
}

/// Shows the Insert or Delete rows/columns dialog; returns `false` once closed.
pub(super) fn cells(ctx: &egui::Context, app: &mut App, st: &mut Cells) -> bool {
    let mut open = true;
    let mut close = false;
    let title = if st.insert { "Insert" } else { "Delete" };
    window(title).open(&mut open).show(ctx, |ui| {
        ui.radio_value(
            &mut st.rows,
            true,
            tr(if st.insert { "Insert rows" } else { "Delete rows" }),
        );
        ui.radio_value(
            &mut st.rows,
            false,
            tr(if st.insert { "Insert data sets (columns)" } else { "Delete data sets (columns)" }),
        );
        egui::Grid::new("cells").num_columns(2).show(ui, |ui| {
            ui.label(tr(if st.rows { "First row (1 = top)" } else { "First data set (1 = A)" }));
            let slot = if st.rows { &mut st.row } else { &mut st.dataset };
            let mut first = *slot + 1;
            ui.add(egui::DragValue::new(&mut first).range(1..=1_000_000));
            *slot = first - 1;
            ui.end_row();
            ui.label(tr("How many"));
            ui.add(egui::DragValue::new(&mut st.count).range(1..=100_000));
            ui.end_row();
        });
        let (ok, cancel) = buttons(ui);
        if ok {
            let (insert, rows, count) = (st.insert, st.rows, st.count);
            let at = if rows { st.row } else { st.dataset };
            let label = if insert { "Insert" } else { "Delete" };
            let r = match (insert, rows) {
                (true, true) => {
                    app.session.edit_table(st.table, label, |t| t.insert_rows(at, count))
                }
                (false, true) => {
                    app.session.edit_table(st.table, label, |t| t.delete_rows(at, count))
                }
                // Graphs and analyses follow the data sets they use.
                (true, false) => app.session.insert_datasets(st.table, at, count),
                (false, false) => app.session.delete_datasets(st.table, at, count),
            };
            if let Err(e) = r {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Shows the Decimal Places dialog for a data table; returns `false` once closed.
pub(super) fn number_format(
    ctx: &egui::Context,
    app: &mut App,
    id: SheetId,
    d: &mut Option<u8>,
) -> bool {
    let mut open = true;
    let mut close = false;
    window("Decimal Places").open(&mut open).show(ctx, |ui| {
        let mut auto = d.is_none();
        ui.checkbox(&mut auto, tr("Automatic (as entered)"));
        if auto {
            *d = None;
        } else {
            let mut v = d.unwrap_or(2);
            ui.horizontal(|ui| {
                ui.label(tr("Decimal places"));
                ui.add(egui::DragValue::new(&mut v).range(0..=12));
            });
            *d = Some(v);
        }
        let (ok, cancel) = buttons(ui);
        if ok {
            let v = *d;
            let r = match app.session.project.sheet(id).map(variance_engine::core::Sheet::kind) {
                Some(SheetKind::Data) => {
                    app.session.edit_table(id, "Decimal format", |t| t.decimals = v)
                }
                _ => Ok(()),
            };
            if let Err(e) = r {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Shows the Column Width dialog for data tables; returns `false` once closed.
pub(super) fn column_width(ctx: &egui::Context, app: &mut App, w: &mut f32) -> bool {
    let mut open = true;
    let mut close = false;
    window("Column Width").open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Width of data columns (pixels)"));
            ui.add(egui::DragValue::new(w).range(30.0..=400.0));
        });
        let (ok, cancel) = buttons(ui);
        if ok {
            app.ui.table.col_width = *w;
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Column and subcolumn titles of a data table.
pub struct ColumnTitles {
    /// Target data table sheet.
    table: SheetId,
    /// Editable X-column title when the table kind has an X column.
    x_title: Option<String>,
    /// Pairs of `(dataset_title, subcolumn_titles)` for each data set.
    titles: Vec<(String, Vec<String>)>,
}

impl ColumnTitles {
    /// Dialog for a table.
    pub fn new(app: &App, table: SheetId) -> Option<Self> {
        let t = app.session.project.table(table, None)?;
        Some(Self {
            table,
            x_title: t.kind.has_x().then(|| t.x_title.clone()),
            titles: t
                .datasets
                .iter()
                .map(|d| {
                    let mut subs = d.subcolumn_titles.clone();
                    subs.resize(d.subcolumns.len(), String::new());
                    (d.title.clone(), subs)
                })
                .collect(),
        })
    }
}

/// Shows the Column Titles dialog; returns `false` once closed.
pub(super) fn column_titles(ctx: &egui::Context, app: &mut App, st: &mut ColumnTitles) -> bool {
    let mut open = true;
    let mut close = false;
    window("Column Titles").default_width(520.0).open(&mut open).show(ctx, |ui| {
        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
            egui::Grid::new("titles").num_columns(2).striped(true).show(ui, |ui| {
                if let Some(x) = st.x_title.as_mut() {
                    ui.label("X");
                    ui.text_edit_singleline(x);
                    ui.end_row();
                }
                for (d, (title, subs)) in st.titles.iter_mut().enumerate() {
                    ui.strong(variance_engine::core::table::letter(d));
                    ui.vertical(|ui| {
                        ui.text_edit_singleline(title);
                        if subs.len() > 1 {
                            ui.horizontal_wrapped(|ui| {
                                for (s, sub) in subs.iter_mut().enumerate() {
                                    ui.add(
                                        egui::TextEdit::singleline(sub)
                                            .desired_width(70.0)
                                            .hint_text(format!("Y{}", s + 1)),
                                    );
                                }
                            });
                        }
                    });
                    ui.end_row();
                }
            });
        });
        let (ok, cancel) = buttons(ui);
        if ok {
            let (x, titles) = (st.x_title.clone(), st.titles.clone());
            let r = app.session.edit_table(st.table, "Column titles", |t| {
                if let Some(x) = x {
                    t.x_title = x;
                }
                for (d, (title, subs)) in titles.into_iter().enumerate() {
                    if let Some(ds) = t.datasets.get_mut(d) {
                        ds.title = title;
                        ds.subcolumn_titles = subs;
                    }
                }
            });
            if let Err(e) = r {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}
