//! Import dialog: the Source, View, Filter, Placement and Notes pages of the import
//! of a text file or a spreadsheet, with defaults remembered between sessions.

use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use std::path::PathBuf;
use variance_engine::core::table::TableKind;
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::io::import::{self, FirstColumn, Grid, Header, ImportOptions, SectionImport};

/// Pages of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    /// File source, target table, delimiter or worksheet.
    Source,
    /// Tabular preview of rows to be imported.
    View,
    /// Missing-value tokens, exclusions, row skipping/decimation, and unstacking.
    Filter,
    /// Table naming, insertion coordinates, header detection, and transposition.
    Placement,
    /// Constants and notes section import rules.
    InfoNotes,
}

impl Page {
    /// All pages in tab order.
    const ALL: [Page; 5] =
        [Page::Source, Page::View, Page::Filter, Page::Placement, Page::InfoNotes];

    /// Display label for the tab header.
    fn label(self) -> &'static str {
        match self {
            Page::Source => "Source",
            Page::View => "View",
            Page::Filter => "Filter",
            Page::Placement => "Placement",
            Page::InfoNotes => "Notes",
        }
    }
}

/// How a section of the file (constants or notes) is imported, as edited in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SectionChoice {
    /// Do not import the section.
    Skip,
    /// Import lines delimited by `<Tag>...</Tag>`.
    Tagged,
    /// Import an explicit 1-based line range.
    Rows,
}

/// Preview of the data as they will be imported.
struct Preview {
    /// Options it was computed with (JSON).
    key: String,
    /// Parsed column headers, if any.
    titles: Option<Vec<String>>,
    /// Sampled data rows shown in the preview table.
    rows: Grid,
    /// Number of rows in the file after filtering.
    total: usize,
    /// Error message when parsing failed.
    error: Option<String>,
}

/// State of the import dialog.
pub struct ImportState {
    /// Path to the delimited text or spreadsheet file being imported.
    path: PathBuf,
    /// Active data table available as an insertion target, if any.
    into: Option<SheetId>,
    /// Create a new data table instead of inserting into `into`.
    as_new: bool,
    /// Keep a live link to the external source file for automatic refreshes.
    link: bool,
    /// Table kind for a newly created table.
    kind: TableKind,
    /// Automatically create a linked graph when importing as a new table.
    with_graph: bool,
    /// Engine-level parsing, filtering, and placement options.
    opts: ImportOptions,
    /// Comma-separated strings treated as missing values during import.
    missing: String,
    /// Maximum rows to import (`0` means unlimited).
    max_rows: usize,
    /// Unstack long-format `(group, value)` columns into separate data sets.
    unstack: bool,
    /// Group and value columns of the unstacking (1-based).
    unstack_cols: (usize, usize),
    /// Insertion row and column in the current table (1-based).
    at: (usize, usize),
    /// Worksheet names discovered in a spreadsheet workbook.
    sheets: Vec<String>,
    /// Import multiple selected worksheets into separate tables (spreadsheets with >1 sheet).
    multi_sheet: bool,
    /// Selected worksheets when [`Self::multi_sheet`] is enabled.
    selected_sheets: Vec<String>,
    /// Active tab of the import dialog.
    page: Page,
    /// Import all rows instead of limiting to `max_rows`.
    all_rows: bool,
    /// How to handle `<Info>` metadata constants in text files.
    info: SectionChoice,
    /// Inclusive 1-based row range when `info` is [`SectionChoice::Lines`].
    info_rows: (usize, usize),
    /// How to handle `<Notes>` text in text files.
    notes: SectionChoice,
    /// Inclusive 1-based row range when `notes` is [`SectionChoice::Lines`].
    notes_rows: (usize, usize),
    /// Cached preview of the parsed file under the current options.
    preview: Option<Preview>,
}

/// Splits a persisted [`SectionImport`] into UI radio choice and 1-based row bounds.
fn choice(s: SectionImport) -> (SectionChoice, (usize, usize)) {
    match s {
        SectionImport::Skip => (SectionChoice::Skip, (1, 1)),
        SectionImport::Tagged => (SectionChoice::Tagged, (1, 1)),
        SectionImport::Rows(a, b) => (SectionChoice::Rows, (a, b)),
    }
}

/// Converts UI radio choice and row bounds back into a [`SectionImport`].
fn section(c: SectionChoice, rows: (usize, usize)) -> SectionImport {
    match c {
        SectionChoice::Skip => SectionImport::Skip,
        SectionChoice::Tagged => SectionImport::Tagged,
        SectionChoice::Rows => SectionImport::Rows(rows.0.max(1), rows.1.max(rows.0.max(1))),
    }
}

impl ImportState {
    /// Dialog for a chosen file; `into` is the current data table, if any.
    pub fn new(path: PathBuf, into: Option<SheetId>, cursor: (usize, usize)) -> Self {
        let mut opts = crate::prefs_store::load_import_defaults();
        opts.table_name = path.file_stem().map(|s| s.to_string_lossy().to_string());
        let sheets = import::sheet_names(&path).unwrap_or_default();
        if opts.sheet.as_ref().is_none_or(|s| !sheets.contains(s)) {
            opts.sheet = sheets.first().cloned();
        }
        let (info, info_rows) = choice(opts.info);
        let (notes, notes_rows) = choice(opts.notes);
        Self {
            into,
            as_new: into.is_none(),
            link: false,
            kind: TableKind::Column,
            with_graph: true,
            missing: opts.missing.join(", "),
            max_rows: opts.max_rows.unwrap_or(0),
            unstack: opts.unstack.is_some(),
            unstack_cols: opts.unstack.map_or((1, 2), |(g, v)| (g + 1, v + 1)),
            at: (cursor.0 + 1, cursor.1.max(1)),
            selected_sheets: sheets.first().cloned().into_iter().collect(),
            multi_sheet: false,
            sheets,
            page: Page::Source,
            all_rows: false,
            info,
            info_rows,
            notes,
            notes_rows,
            preview: None,
            opts,
            path,
        }
    }

    /// Options as chosen in the dialog.
    fn options(&self) -> ImportOptions {
        let mut o = self.opts.clone();
        o.missing = self
            .missing
            .split(',')
            .map(|m| m.trim().to_string())
            .filter(|m| !m.is_empty())
            .collect();
        o.max_rows = (self.max_rows > 0).then_some(self.max_rows);
        o.unstack =
            self.unstack.then(|| (self.unstack_cols.0.max(1) - 1, self.unstack_cols.1.max(1) - 1));
        o.info = section(self.info, self.info_rows);
        o.notes = section(self.notes, self.notes_rows);
        o.every_nth = o.every_nth.max(1);
        o.replicates = o.replicates.max(1);
        o
    }

    /// Recomputes the cached grid preview whenever options change.
    fn refresh_preview(&mut self) {
        let opts = self.options();
        let key = serde_json::to_string(&opts).unwrap_or_default();
        if self.preview.as_ref().is_some_and(|p| p.key == key) {
            return;
        }
        let limit = if self.all_rows { 10_000 } else { 500 };
        self.preview = Some(match import::read_grid(&self.path, &opts) {
            Ok(grid) => {
                let (rows, titles) = import::filter_grid(grid, &opts);
                let total = rows.len();
                Preview {
                    key,
                    titles,
                    rows: rows.into_iter().take(limit).collect(),
                    total,
                    error: None,
                }
            }
            Err(e) => Preview {
                key,
                titles: None,
                rows: Vec::new(),
                total: 0,
                error: Some(e.to_string()),
            },
        });
    }
}

/// Draws the dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut ImportState) -> bool {
    let mut open = true;
    let mut close = false;
    crate::theme::dialog("Import").resizable(true).default_width(680.0).open(&mut open).show(
        ctx,
        |ui| {
            ui.label(crate::i18n::tr_args("File: {}", &[&st.path.display()]));
            ui.horizontal(|ui| {
                for p in Page::ALL {
                    ui.selectable_value(&mut st.page, p, tr(p.label()));
                }
            });
            ui.separator();
            match st.page {
                Page::Source => source_page(ui, app, st),
                Page::View => view_page(ui, st),
                Page::Filter => filter_page(ui, st),
                Page::Placement => placement_page(ui, st),
                Page::InfoNotes => info_page(ui, app, st),
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(tr("Import")).clicked() && run(app, st) {
                    close = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    close = true;
                }
                ui.add_space(20.0);
                if ui.button(tr("Save these settings as the default")).clicked() {
                    crate::prefs_store::save_import_defaults(&st.options());
                    app.status("Import choices saved as the default");
                }
            });
        },
    );
    open && !close
}

/// Executes the import (linked or one-shot, into an existing or new table, or multiple worksheets).
fn run(app: &mut App, st: &ImportState) -> bool {
    let opts = st.options();
    if st.as_new && st.multi_sheet && st.sheets.len() > 1 {
        if st.selected_sheets.is_empty() {
            app.status("Select at least one worksheet");
            return false;
        }
        let default_stem = st.path.file_stem().map(|s| s.to_string_lossy().to_string());
        let custom_prefix = opts
            .table_name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty() && default_stem.as_deref() != Some(*n));
        let mut imported = 0usize;
        for sheet_name in &st.sheets {
            if !st.selected_sheets.contains(sheet_name) {
                continue;
            }
            let mut sheet_opts = opts.clone();
            sheet_opts.sheet = Some(sheet_name.clone());
            sheet_opts.table_name = Some(match custom_prefix {
                Some(prefix) => format!("{prefix} — {sheet_name}"),
                None => sheet_name.clone(),
            });
            let r = app.session.import_new(&st.path, st.kind, &sheet_opts, st.with_graph).and_then(
                |id| {
                    if st.link {
                        app.session.link_whole_table(id, &st.path, &sheet_opts)
                    } else {
                        Ok(())
                    }
                },
            );
            if let Err(e) = r {
                app.status(format!("{sheet_name}: {e}"));
                return false;
            }
            imported += 1;
        }
        // One template per number, so each language can agree its words with it.
        let template =
            if imported == 1 { "Imported {} worksheet" } else { "Imported {} worksheets" };
        app.status(crate::i18n::tr_args(template, &[&imported]));
        return true;
    }
    let r = match (st.as_new, st.into) {
        (false, Some(id)) => {
            let (row, col) = (st.at.0.max(1) - 1, st.at.1);
            if st.link {
                app.session.import_linked(id, &st.path, row, col, &opts)
            } else {
                app.session.import_into(id, &st.path, row, col, &opts)
            }
        }
        _ => app.session.import_new(&st.path, st.kind, &opts, st.with_graph).and_then(|id| {
            if st.link { app.session.link_whole_table(id, &st.path, &opts) } else { Ok(()) }
        }),
    };
    match r {
        Ok(()) => {
            app.status(if st.link {
                "Data imported and linked to the file"
            } else {
                "Data imported"
            });
            true
        }
        Err(e) => {
            app.status(e.to_string());
            false
        }
    }
}

/// Renders the Source tab (destination table, file link, separator/sheet, subcolumns).
fn source_page(ui: &mut egui::Ui, app: &App, st: &mut ImportState) {
    if let Some(id) = st.into {
        let name = app.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
        ui.radio_value(
            &mut st.as_new,
            false,
            crate::i18n::tr_args("Insert into the data table \"{}\"", &[&name]),
        );
    }
    ui.radio_value(&mut st.as_new, true, tr("Into a new table"));
    if st.as_new {
        ui.indent("new_table", |ui| {
            crate::theme::combo_box_label(tr("Table type"))
                .selected_text(tr(st.kind.label()))
                .show_ui(ui, |ui| {
                    for k in TableKind::ALL {
                        ui.selectable_value(&mut st.kind, k, tr(k.label()));
                    }
                });
            ui.checkbox(&mut st.with_graph, tr("Create a graph of the new table"));
        });
    }
    ui.checkbox(
        &mut st.link,
        tr("Link to the file: import it again automatically whenever it changes"),
    );
    ui.separator();
    if st.sheets.is_empty() {
        crate::theme::combo_box_label(tr("Separator of the values"))
            .selected_text(match st.opts.delimiter {
                None => tr("Detect automatically").into_owned(),
                Some('\t') => tr("Tab").into_owned(),
                Some(' ') => tr("Spaces").into_owned(),
                Some(c) => format!("'{c}'"),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.opts.delimiter, None, tr("Detect automatically"));
                ui.selectable_value(&mut st.opts.delimiter, Some('\t'), tr("Tab"));
                ui.selectable_value(&mut st.opts.delimiter, Some(','), tr("Comma"));
                ui.selectable_value(&mut st.opts.delimiter, Some(';'), tr("Semicolon"));
                ui.selectable_value(&mut st.opts.delimiter, Some(' '), tr("Spaces"));
            });
    } else {
        crate::theme::combo_box_label(tr("Worksheet"))
            .selected_text(st.opts.sheet.clone().unwrap_or_default())
            .show_ui(ui, |ui| {
                for s in &st.sheets {
                    ui.selectable_value(&mut st.opts.sheet, Some(s.clone()), s);
                }
            });
        if st.as_new && st.sheets.len() > 1 {
            ui.checkbox(
                &mut st.multi_sheet,
                tr("Import multiple worksheets (one table per worksheet)"),
            );
            if st.multi_sheet {
                ui.indent("multi_sheets", |ui| {
                    ui.horizontal(|ui| {
                        if ui.small_button(tr("All")).clicked() {
                            st.selected_sheets = st.sheets.clone();
                        }
                        if ui.small_button(tr("None")).clicked() {
                            st.selected_sheets.clear();
                        }
                        ui.label(
                            egui::RichText::new(crate::i18n::tr_args(
                                "{} of {} selected",
                                &[&st.selected_sheets.len(), &st.sheets.len()],
                            ))
                            .small()
                            .weak(),
                        );
                    });
                    egui::ScrollArea::vertical().max_height(110.0).show(ui, |ui| {
                        for sheet in &st.sheets {
                            let mut checked = st.selected_sheets.contains(sheet);
                            if ui.checkbox(&mut checked, sheet).changed() {
                                if checked {
                                    st.selected_sheets.push(sheet.clone());
                                    st.opts.sheet = Some(sheet.clone());
                                } else {
                                    st.selected_sheets.retain(|s| s != sheet);
                                }
                            }
                        }
                    });
                });
            }
        }
    }
    ui.horizontal(|ui| {
        ui.label(tr("Subcolumns (replicates) per data set:"));
        ui.add(egui::DragValue::new(&mut st.opts.replicates).range(1..=50));
    });
    ui.label(
        egui::RichText::new(tr(
            "Text files (.txt, .csv, .dat, .prn) and spreadsheets (.xlsx, .xls, .xlsb, .ods).",
        ))
        .small()
        .weak(),
    );
}

/// Renders the View tab showing a live preview of filtered rows.
fn view_page(ui: &mut egui::Ui, st: &mut ImportState) {
    ui.horizontal(|ui| {
        ui.radio_value(&mut st.all_rows, false, tr("Show the first 500 rows"));
        ui.radio_value(&mut st.all_rows, true, tr("Show all rows (up to 10,000)"));
    });
    if st
        .preview
        .as_ref()
        .is_some_and(|p| p.rows.len() < p.total.min(if st.all_rows { 10_000 } else { 500 }))
    {
        st.preview = None;
    }
    st.refresh_preview();
    let Some(p) = &st.preview else { return };
    if let Some(e) = &p.error {
        ui.colored_label(egui::Color32::RED, e);
        return;
    }
    ui.label(crate::i18n::tr_args(
        "{} row(s) will be imported, with the current Filter and Placement choices.",
        &[&p.total],
    ));
    egui::ScrollArea::both().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
        egui::Grid::new("import_preview").striped(true).show(ui, |ui| {
            if let Some(t) = &p.titles {
                ui.label("");
                for c in t.iter().take(40) {
                    ui.strong(c);
                }
                ui.end_row();
            }
            for (i, row) in p.rows.iter().enumerate() {
                ui.label(egui::RichText::new((i + 1).to_string()).weak());
                for c in row.iter().take(40) {
                    ui.label(c);
                }
                ui.end_row();
            }
        });
    });
}

/// Renders the Filter tab (missing tokens, excluded markers, row limits, unstacking).
fn filter_page(ui: &mut egui::Ui, st: &mut ImportState) {
    egui::Grid::new("import_filter").num_columns(2).show(ui, |ui| {
        ui.label(tr("Text meaning a missing value:"));
        ui.add(
            egui::TextEdit::singleline(&mut st.missing)
                .desired_width(220.0)
                .hint_text("NA, N/A, ., -"),
        );
        ui.end_row();
        ui.label("");
        ui.checkbox(
            &mut st.opts.asterisk_excluded,
            tr("Values followed by an asterisk (12*) are imported as excluded"),
        );
        ui.end_row();
        ui.label(tr("Skip rows at the top of the file:"));
        ui.add(egui::DragValue::new(&mut st.opts.skip_rows).range(0..=1_000_000));
        ui.end_row();
        ui.label(tr("Import at most (0 = all rows):"));
        ui.add(egui::DragValue::new(&mut st.max_rows).range(0..=10_000_000));
        ui.end_row();
        ui.label(tr("Keep one row out of (decimation):"));
        ui.add(egui::DragValue::new(&mut st.opts.every_nth).range(1..=100_000));
        ui.end_row();
    });
    ui.separator();
    ui.checkbox(&mut st.unstack, tr("Unstack: one data set per value of a group column"));
    ui.add_enabled_ui(st.unstack, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Group column:"));
            ui.add(egui::DragValue::new(&mut st.unstack_cols.0).range(1..=1000));
            ui.label(tr("Value column:"));
            ui.add(egui::DragValue::new(&mut st.unstack_cols.1).range(1..=1000));
        });
    });
}

/// Renders the Placement tab (table name or insertion coordinates, headers, transpose).
fn placement_page(ui: &mut egui::Ui, st: &mut ImportState) {
    egui::Grid::new("import_place").num_columns(2).show(ui, |ui| {
        if st.as_new {
            ui.label(tr("Name of the new table:"));
            let mut name = st.opts.table_name.clone().unwrap_or_default();
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(240.0)).changed() {
                st.opts.table_name = Some(name);
            }
            ui.end_row();
        } else {
            ui.label(tr("Insert at row:"));
            ui.add(egui::DragValue::new(&mut st.at.0).range(1..=1_000_000));
            ui.end_row();
            ui.label(tr("and column (0 = X or row labels):"));
            ui.add(egui::DragValue::new(&mut st.at.1).range(0..=10_000));
            ui.end_row();
        }
        ui.label(tr("Column titles:"));
        crate::theme::combo_box("import_header")
            .selected_text(tr(match st.opts.header {
                Header::Auto => "Detect automatically",
                Header::Yes => "First row of the file",
                Header::No => "None",
            }))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.opts.header, Header::Auto, tr("Detect automatically"));
                ui.selectable_value(&mut st.opts.header, Header::Yes, tr("First row of the file"));
                ui.selectable_value(&mut st.opts.header, Header::No, tr("None"));
            });
        ui.end_row();
        ui.label(tr("First column:"));
        crate::theme::combo_box("import_first")
            .selected_text(tr(match st.opts.first_column {
                FirstColumn::Auto => "Detect automatically",
                FirstColumn::X => "X values",
                FirstColumn::RowTitles => "Row labels",
                FirstColumn::Data => "Data",
            }))
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut st.opts.first_column,
                    FirstColumn::Auto,
                    tr("Detect automatically"),
                );
                ui.selectable_value(&mut st.opts.first_column, FirstColumn::X, tr("X values"));
                ui.selectable_value(
                    &mut st.opts.first_column,
                    FirstColumn::RowTitles,
                    tr("Row labels"),
                );
                ui.selectable_value(&mut st.opts.first_column, FirstColumn::Data, tr("Data"));
            });
        ui.end_row();
        ui.label("");
        ui.checkbox(&mut st.opts.transpose, tr("Transpose: rows of the file become columns"));
        ui.end_row();
    });
}

/// Radio controls selecting how a metadata section (constants or notes) is extracted.
fn section_ui(
    ui: &mut egui::Ui,
    what: &str,
    tag: &str,
    c: &mut SectionChoice,
    rows: &mut (usize, usize),
) {
    ui.radio_value(c, SectionChoice::Skip, crate::i18n::tr_args("Don't import {}", &[&tr(what)]));
    ui.radio_value(
        c,
        SectionChoice::Tagged,
        crate::i18n::tr_args("Import only what lies between <{}> and </{}>", &[&tag, &tag]),
    );
    ui.horizontal(|ui| {
        ui.radio_value(c, SectionChoice::Rows, tr("From row"));
        ui.add(egui::DragValue::new(&mut rows.0).range(1..=1_000_000));
        ui.label(tr("to row"));
        ui.add(egui::DragValue::new(&mut rows.1).range(1..=1_000_000));
    });
}

/// Renders the Notes tab (info constants, notes, target info sheet, and detected counts).
fn info_page(ui: &mut egui::Ui, app: &App, st: &mut ImportState) {
    ui.strong(tr("Constants"));
    section_ui(ui, "info constants", "Info", &mut st.info, &mut st.info_rows);
    ui.separator();
    ui.strong(tr("Notes"));
    section_ui(ui, "notes", "Notes", &mut st.notes, &mut st.notes_rows);
    ui.separator();
    ui.strong(tr("Notes sheet"));
    let infos = app.session.sheets(SheetKind::Info);
    let name = |x: Option<SheetId>| {
        x.and_then(|i| app.session.project.sheet(i)).map_or_else(
            || tr("The notes of the table (created if needed)").into_owned(),
            |s| s.name.clone(),
        )
    };
    crate::theme::combo_box_label(tr("Import into"))
        .selected_text(name(st.opts.info_sheet))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut st.opts.info_sheet, None, name(None));
            for i in infos {
                ui.selectable_value(&mut st.opts.info_sheet, Some(i), name(Some(i)));
            }
        });
    ui.label(
        egui::RichText::new(tr(
            "In the file, the <Info> and <Notes> sections must precede the data.",
        ))
        .small()
        .weak(),
    );
    if let Ok(s) = import::read_info_sections(&st.path, &st.options()) {
        let tpl = if s.notes.is_some() {
            "Found: {} constant(s) and notes"
        } else {
            "Found: {} constant(s)"
        };
        ui.label(crate::i18n::tr_args(tpl, &[&s.constants.len()]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_engine::core::prefs::Preferences;

    #[test]
    fn every_page_draws_and_the_options_follow_the_choices() {
        let dir = std::env::temp_dir().join(format!("var_import_dialog_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("assay.csv");
        std::fs::write(&path, "<Info>\nOperator\tAna\n</Info>\nDose,A,B\n1,2,3\n2,NA,5\n3,6*,7\n")
            .unwrap();
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, Preferences::default(), None);
        app.ui.dialog = crate::dialogs::Dialog::None;
        let mut st = ImportState::new(path.clone(), None, (0, 0));
        st.missing = "NA, -".into();
        st.max_rows = 2;
        st.info = SectionChoice::Rows;
        st.info_rows = (2, 2);
        let o = st.options();
        assert_eq!(o.max_rows, Some(2));
        assert_eq!(o.info, SectionImport::Rows(2, 2));
        assert_eq!(o.missing, vec!["NA".to_string(), "-".to_string()]);
        assert_eq!(o.table_name.as_deref(), Some("assay"));
        for page in Page::ALL {
            st.page = page;
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                assert!(show(ctx, &mut app, &mut st));
            });
        }
        assert_eq!(st.preview.as_ref().map(|p| p.total), Some(2));
        // Importing creates the table, its graph and the info sheet with the constant.
        st.info = SectionChoice::Tagged;
        st.max_rows = 0;
        st.kind = TableKind::XY;
        st.link = true;
        assert!(run(&mut app, &st));
        let table = app.session.sheets(SheetKind::Data)[0];
        let t = app.session.project.table(table, None).unwrap();
        assert_eq!(t.x_value(2), Some(3.0));
        assert!(t.link.as_ref().is_some_and(|l| l.whole_table));
        let info = app
            .session
            .sheets(SheetKind::Info)
            .into_iter()
            .find_map(|i| app.session.project.sheet(i)?.as_info().cloned())
            .unwrap();
        assert_eq!(info.constant("Operator"), Some("Ana"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
