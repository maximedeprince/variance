//! Analysis selection and results-sheet configuration dialogs: Choose an Analysis, Analyzed
//! Data, and Decimal Places of Results.

use super::{buttons, window};
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::analysis::{AnalysisDef, Family, registry};
use variance_engine::core::{ParamValue, SheetId, SheetKind, TableKind};

/// "Analyze data" dialog state.
pub struct AnalyzeState {
    /// Identifier of the currently selected analysis in the catalog.
    pub(crate) selected: Option<&'static str>,
    /// Case-insensitive search filter applied to analysis names and descriptions.
    filter: String,
    /// Target input sheet and optional output-table index being analyzed.
    pub(crate) input: Option<(SheetId, Option<usize>)>,
    /// Table kind of `input`, used to filter compatible analyses.
    kind: Option<TableKind>,
    /// Data sets analysed (one per data set of the table).
    pub(crate) datasets: Vec<bool>,
}

impl AnalyzeState {
    /// Dialog for the active sheet.
    pub fn new(app: &App) -> Self {
        let input = app.current().and_then(|(id, k)| match k {
            SheetKind::Data => Some((id, None)),
            SheetKind::Results => Some((id, Some(0))),
            SheetKind::Graph => app
                .session
                .project
                .sheet(id)
                .and_then(|s| s.as_graph())
                .map(|g| (g.source, g.source_output)),
            _ => None,
        });
        let mut st = Self {
            selected: None,
            filter: String::new(),
            input: None,
            kind: None,
            datasets: vec![],
        };
        st.set_input(app, input);
        // The analysis used last is chosen when it suits the data.
        st.selected = app
            .session
            .prefs
            .recent_analyses
            .iter()
            .filter_map(|id| variance_engine::analysis::find(id))
            .find(|d| st.kind.is_some_and(|k| d.accepts(k)))
            .map(|d| d.id);
        st
    }

    /// Data analysed: a table, or an output table of results; every data set is chosen.
    fn set_input(&mut self, app: &App, input: Option<(SheetId, Option<usize>)>) {
        let table = input.and_then(|(id, o)| app.session.project.table(id, o));
        self.input = input;
        self.kind = table.map(|t| t.kind);
        self.datasets = vec![true; table.map_or(0, |t| t.datasets.len())];
    }
}

/// Shows the Choose an Analysis dialog; returns `false` once closed.
pub(super) fn analyze(ctx: &egui::Context, app: &mut App, st: &mut AnalyzeState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut run: Option<&'static str> = None;
    window("Choose an Analysis").default_width(640.0).resizable(false).open(&mut open).show(
        ctx,
        |ui| {
            // Tables, and output tables of results, that can be analysed.
            let sources: Vec<(SheetId, Option<usize>, String)> = app
                .session
                .project
                .sheets
                .iter()
                .flat_map(|s| match &s.content {
                    variance_engine::core::SheetContent::Data(_) => {
                        vec![(s.id, None, s.name.clone())]
                    }
                    variance_engine::core::SheetContent::Results(r) => r
                        .book
                        .iter()
                        .flat_map(|b| b.outputs.iter().enumerate())
                        .map(|(i, o)| (s.id, Some(i), format!("{} › {}", s.name, o.name)))
                        .collect(),
                    _ => Vec::new(),
                })
                .collect();
            ui.horizontal_top(|ui| {
                if let Some(id) = analysis_list_column(ui, app, st) {
                    run = Some(id);
                }
                ui.add_space(8.0);
                analysis_datasets_column(ui, app, st, &sources);
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ready = st.selected.is_some()
                        && st.input.is_some()
                        && st.datasets.iter().any(|b| *b);
                    if crate::theme::primary_button_enabled(ui, ready, "OK").clicked() {
                        run = st.selected;
                    }
                    if crate::theme::secondary_button(ui, "Cancel").clicked() {
                        close = true;
                    }
                });
            });
        },
    );
    if let (Some(id), Some((sheet, out))) = (run, st.input) {
        app.cmd(Cmd::RunAnalysisOn(id, sheet, out, st.datasets.clone()));
        close = true;
    }
    open && !close
}

/// Left column of Choose an Analysis: search box and grouped list of analyses.
fn analysis_list_column(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut AnalyzeState,
) -> Option<&'static str> {
    let mut run = None;
    ui.vertical(|ui| {
        ui.set_width(330.0);
        ui.label(egui::RichText::new(tr("Analysis")).strong());
        ui.add(egui::TextEdit::singleline(&mut st.filter).hint_text(tr("Search…")));
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(310.0, 340.0));
            egui::ScrollArea::vertical().id_salt("analyses").max_height(340.0).show(ui, |ui| {
                crate::theme::clean_list_style(ui);
                ui.set_min_width(300.0);
                let f = st.filter.to_lowercase();
                // The search matches the English and the displayed names.
                let matches = |d: &AnalysisDef| {
                    f.is_empty()
                        || d.name.to_lowercase().contains(&f)
                        || tr(d.name).to_lowercase().contains(&f)
                };
                let recent: Vec<&AnalysisDef> = app
                    .session
                    .prefs
                    .recent_analyses
                    .iter()
                    .filter_map(|id| variance_engine::analysis::find(id))
                    .filter(|d| matches(d))
                    .collect();
                let mut groups: Vec<(&str, Vec<&AnalysisDef>)> = Vec::new();
                if !recent.is_empty() {
                    groups.push(("Recently used", recent));
                }
                for fam in Family::ALL {
                    let defs: Vec<_> =
                        registry().iter().filter(|d| d.family == fam && matches(d)).collect();
                    if !defs.is_empty() {
                        groups.push((fam.label(), defs));
                    }
                }
                for (title, defs) in groups {
                    egui::CollapsingHeader::new(egui::RichText::new(tr(title)).strong())
                        .id_salt(("analysis_group", title))
                        .default_open(true)
                        .show(ui, |ui| {
                            for d in defs {
                                let ok = st.kind.is_some_and(|k| d.accepts(k));
                                let r = ui
                                    .add_enabled(
                                        ok,
                                        egui::Button::selectable(
                                            st.selected == Some(d.id),
                                            tr(d.name),
                                        ),
                                    )
                                    .on_hover_text(tr(d.description))
                                    .on_disabled_hover_text(format!(
                                        "{} - {}",
                                        tr(d.description),
                                        tr("not for this kind of table")
                                    ));
                                if r.clicked() {
                                    st.selected = Some(d.id);
                                }
                                if crate::app::double_clicked(&r) {
                                    st.selected = Some(d.id);
                                    run = Some(d.id);
                                }
                            }
                        });
                }
            });
        });
    });
    run
}

/// Right column of Choose an Analysis: source table picker and dataset checkboxes.
fn analysis_datasets_column(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut AnalyzeState,
    sources: &[(SheetId, Option<usize>, String)],
) {
    ui.vertical(|ui| {
        ui.set_width(270.0);
        ui.label(egui::RichText::new(tr("Data sets to analyze")).strong());
        let current = st
            .input
            .and_then(|(id, o)| sources.iter().find(|s| s.0 == id && s.1 == o))
            .map_or_else(|| tr("Choose a table").into_owned(), |s| s.2.clone());
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(tr("Table:"));
            crate::theme::combo_box("analyze_table").selected_text(current).width(220.0).show_ui(
                ui,
                |ui| {
                    for (id, o, name) in sources {
                        let on = st.input == Some((*id, *o));
                        if ui.selectable_label(on, name).clicked() {
                            chosen = Some((*id, *o));
                        }
                    }
                },
            );
        });
        if let Some(c) = chosen {
            st.set_input(app, Some(c));
            if st
                .selected
                .and_then(variance_engine::analysis::find)
                .is_some_and(|d| !st.kind.is_some_and(|k| d.accepts(k)))
            {
                st.selected = None;
            }
        }
        let names: Vec<String> = st
            .input
            .and_then(|(id, o)| app.session.project.table(id, o))
            .map(|t| {
                t.datasets
                    .iter()
                    .enumerate()
                    .map(|(i, d)| {
                        let letter = variance_engine::core::table::letter(i);
                        if d.title.is_empty() { letter } else { format!("{letter}: {}", d.title) }
                    })
                    .collect()
            })
            .unwrap_or_default();
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_size(egui::vec2(250.0, 300.0));
            egui::ScrollArea::vertical().id_salt("analyze_sets").max_height(300.0).show(ui, |ui| {
                for (i, n) in names.iter().enumerate() {
                    if let Some(on) = st.datasets.get_mut(i) {
                        ui.checkbox(on, n);
                    }
                }
                if names.is_empty() {
                    ui.label(egui::RichText::new(tr("Choose the table to analyze.")).weak());
                }
            });
        });
        ui.horizontal(|ui| {
            let all = st.datasets.iter().all(|b| *b);
            let none = st.datasets.iter().all(|b| !*b);
            if ui.add_enabled(!all, egui::Button::new(tr("Select All"))).clicked() {
                st.datasets.iter_mut().for_each(|b| *b = true);
            }
            if ui.add_enabled(!none, egui::Button::new(tr("Deselect All"))).clicked() {
                st.datasets.iter_mut().for_each(|b| *b = false);
            }
        });
    });
}

/// Data analyzed by a results sheet.
pub struct DataAnalyzed {
    /// Results sheet whose input source and data set selection are edited.
    results: SheetId,
    /// Selected input table or upstream results sheet.
    input: SheetId,
    /// Output table index when `input` is a results sheet.
    output: Option<usize>,
    /// Per-dataset inclusion flags for the input table.
    datasets: Vec<bool>,
}

impl DataAnalyzed {
    /// Dialog for a results sheet.
    pub fn new(app: &App, results: SheetId) -> Option<Self> {
        let r = app.session.project.sheet(results)?.as_results()?;
        let n = app.session.project.table(r.input, r.input_output).map_or(0, |t| t.datasets.len());
        let datasets = (0..n).map(|d| r.datasets.is_empty() || r.datasets.contains(&d)).collect();
        Some(Self { results, input: r.input, output: r.input_output, datasets })
    }
}

/// Shows the Analyzed Data dialog for switching an analysis's input table or datasets.
pub(super) fn data_analyzed(ctx: &egui::Context, app: &mut App, st: &mut DataAnalyzed) -> bool {
    let mut open = true;
    let mut close = false;
    window("Analyzed Data").default_width(420.0).open(&mut open).show(ctx, |ui| {
        // The tables the analysis can use (not its own results, nor what derives from them).
        let def = app
            .session
            .project
            .sheet(st.results)
            .and_then(|s| s.as_results())
            .and_then(|r| variance_engine::analysis::find(&r.analysis));
        let accepts = |k| def.is_none_or(|d| d.accepts(k));
        let downstream = app.session.project.downstream(st.results);
        let sources: Vec<(SheetId, Option<usize>, String)> = app
            .session
            .project
            .sheets
            .iter()
            .filter(|s| s.id != st.results && !downstream.contains(&s.id))
            .flat_map(|s| match &s.content {
                variance_engine::core::SheetContent::Data(t) if accepts(t.kind) => {
                    vec![(s.id, None, s.name.clone())]
                }
                variance_engine::core::SheetContent::Results(r) => r
                    .book
                    .iter()
                    .flat_map(|b| b.outputs.iter().enumerate())
                    .filter(|(_, o)| accepts(o.table.kind))
                    .map(|(i, o)| (s.id, Some(i), format!("{} › {}", s.name, o.name)))
                    .collect(),
                _ => Vec::new(),
            })
            .collect();
        let current = sources
            .iter()
            .find(|(id, o, _)| *id == st.input && *o == st.output)
            .map_or_else(|| tr("(missing)").into_owned(), |s| s.2.clone());
        crate::theme::combo_box_label(tr("Analyze")).selected_text(current).width(300.0).show_ui(
            ui,
            |ui| {
                for (id, o, name) in &sources {
                    if ui.selectable_label(*id == st.input && *o == st.output, name).clicked() {
                        st.input = *id;
                        st.output = *o;
                        let n = app.session.project.table(*id, *o).map_or(0, |t| t.datasets.len());
                        st.datasets = vec![true; n];
                    }
                }
            },
        );
        if let Some(t) = app.session.project.table(st.input, st.output) {
            ui.label(tr("Analyzed data sets:"));
            for (d, on) in st.datasets.iter_mut().enumerate() {
                let title = t.datasets.get(d).map_or_else(String::new, |x| x.title.clone());
                ui.checkbox(on, format!("{} - {title}", variance_engine::core::table::letter(d)));
            }
        }
        let (ok, cancel) = buttons(ui);
        let chosen: Vec<usize> =
            st.datasets.iter().enumerate().filter(|(_, on)| **on).map(|(d, _)| d).collect();
        if ok && chosen.is_empty() {
            app.status("Select at least one data set");
        } else if ok {
            let datasets = if chosen.len() == st.datasets.len() { Vec::new() } else { chosen };
            if let Err(e) = app.session.set_input(st.results, st.input, st.output, datasets) {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Significant digits and P value style of a results sheet.
pub struct DecimalFormat {
    /// Target results sheet whose display formatting is edited.
    results: SheetId,
    /// Number of significant digits shown for numeric results.
    digits: f64,
    /// P-value formatting style name (`APA`, `NEJM`, `GP`, or `decimal`).
    style: String,
}

impl DecimalFormat {
    /// Dialog for a results sheet.
    pub fn new(app: &App, results: SheetId) -> Option<Self> {
        let r = app.session.project.sheet(results)?.as_results()?;
        Some(Self {
            results,
            digits: r.params.f64("digits", 4.0),
            style: r.params.str("p_style", "standard").to_string(),
        })
    }
}

/// Shows the Decimal Places of Results dialog; returns `false` once closed.
pub(super) fn decimal_format(ctx: &egui::Context, app: &mut App, st: &mut DecimalFormat) -> bool {
    let mut open = true;
    let mut close = false;
    window("Decimal Places of Results").open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Significant digits"));
            ui.add(egui::DragValue::new(&mut st.digits).range(1.0..=15.0));
        });
        let shown = match st.style.as_str() {
            "detailed" => "Detailed: 6 decimals, * to ****",
            "nejm" => "NEJM: 2 or 3 decimals, * to ***",
            "apa" => "APA: no leading zero, * to ***",
            _ => "Standard: 4 decimals, * to ****",
        };
        crate::theme::combo_box_label(tr("P value format")).selected_text(tr(shown)).show_ui(
            ui,
            |ui| {
                for (id, label) in [
                    ("standard", "Standard: 4 decimals, * to ****"),
                    ("detailed", "Detailed: 6 decimals, * to ****"),
                    ("nejm", "NEJM: 2 or 3 decimals, * to ***"),
                    ("apa", "APA: no leading zero, * to ***"),
                ] {
                    ui.selectable_value(&mut st.style, id.to_string(), tr(label));
                }
            },
        );
        let (ok, cancel) = buttons(ui);
        if ok {
            if let Some(r) = app.session.project.sheet(st.results).and_then(|s| s.as_results()) {
                let mut params = r.params.clone();
                params.set("digits", ParamValue::Number(st.digits.round()));
                params.set("p_style", ParamValue::Text(st.style.clone()));
                if let Err(e) = app.session.set_params(st.results, params, None) {
                    app.status(e.to_string());
                }
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}
