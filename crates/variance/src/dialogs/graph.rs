//! Graph-level configuration dialogs: Match Graphs to an Example, Significance Brackets
//! (Pairwise), Graph Size, Plotted Data Sets, Color Schemes, and Sheet/Plot Area Color.

use super::{buttons, window};
use crate::app::App;
use crate::i18n::tr;
use crate::paint::{c32, from_c32};
use eframe::egui;
use variance_engine::core::graph::{PairwiseLabel, PairwiseSpec};
use variance_engine::core::prefs::Units;
use variance_engine::core::style::{Color, ColorScheme};
use variance_engine::core::{SheetId, SheetKind};

/// "Match graphs to an example" dialog state.
pub struct MatchGraphsState {
    /// Reference graph sheet whose styling is copied to selected targets.
    example: SheetId,
    /// Candidate target graphs as `(sheet_id, name, checked)`.
    targets: Vec<(SheetId, String, bool)>,
    /// Target graph currently shown in the live Before / After preview.
    preview: Option<SheetId>,
    /// Copy axis ranges, ticks, and frame properties.
    axes: bool,
    /// Copy plot area width and height.
    sizes: bool,
    /// Copy title, axis, and legend fonts.
    fonts: bool,
    /// Copy color scheme and data set appearance.
    datasets: bool,
}

impl MatchGraphsState {
    /// Dialog using the active graph as example.
    pub fn new(app: &App) -> Self {
        let example = app.session.current.unwrap_or(SheetId(0));
        let targets: Vec<(SheetId, String, bool)> = app
            .session
            .sheets(SheetKind::Graph)
            .into_iter()
            .filter(|g| *g != example)
            .map(|g| {
                (g, app.session.project.sheet(g).map_or_else(String::new, |s| s.name.clone()), true)
            })
            .collect();
        let preview = targets.first().map(|t| t.0);
        Self { example, targets, preview, axes: true, sizes: true, fonts: true, datasets: true }
    }

    /// Selected format parts to transfer from the example graph.
    fn parts(&self) -> variance_engine::core::graph::FormatParts {
        variance_engine::core::graph::FormatParts {
            axes: self.axes,
            sizes: self.sizes,
            fonts: self.fonts,
            datasets: self.datasets,
        }
    }
}

/// Shows the Match Graphs to an Example dialog with live Before / After preview; returns `false`
/// once closed.
pub(super) fn match_graphs(ctx: &egui::Context, app: &mut App, st: &mut MatchGraphsState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Match Graphs to an Example").default_width(680.0).open(&mut open).show(ctx, |ui| {
        let ex = app.session.project.sheet(st.example).map_or_else(String::new, |s| s.name.clone());
        ui.label(crate::i18n::tr_args("Example graph: {}", &[&ex]));
        ui.add_space(4.0);
        ui.horizontal_top(|ui| {
            match_graphs_controls(ui, st);
            ui.separator();
            match_graphs_preview(ui, app, st);
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "Apply").clicked() {
                    let targets: Vec<SheetId> =
                        st.targets.iter().filter(|t| t.2).map(|t| t.0).collect();
                    match app.session.match_graphs(st.example, &targets, st.parts()) {
                        Ok(()) => {
                            app.status(crate::i18n::tr_args(
                                "{} graph(s) updated",
                                &[&targets.len()],
                            ));
                            close = true;
                        }
                        Err(e) => app.status(e.to_string()),
                    }
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Target graph selector and property checkboxes on the left side of Match Graphs.
fn match_graphs_controls(ui: &mut egui::Ui, st: &mut MatchGraphsState) {
    ui.vertical(|ui| {
        ui.set_min_width(250.0);
        ui.strong(tr("Apply to:"));
        egui::ScrollArea::vertical().max_height(190.0).show(ui, |ui| {
            for (id, name, on) in &mut st.targets {
                ui.horizontal(|ui| {
                    ui.checkbox(on, "");
                    if ui
                        .selectable_label(st.preview == Some(*id), name.as_str())
                        .on_hover_text(tr("Preview this graph"))
                        .clicked()
                    {
                        st.preview = Some(*id);
                    }
                });
            }
        });
        ui.add_space(6.0);
        ui.strong(tr("Properties:"));
        ui.checkbox(&mut st.axes, tr("Axes (range, ticks, scale, frame)"));
        ui.checkbox(&mut st.sizes, tr("Size of the plot area"));
        ui.checkbox(&mut st.fonts, tr("Fonts"));
        ui.checkbox(&mut st.datasets, tr("Symbols, bars, colors and error bars"));
    });
}

/// Live Before / After preview of the selected target graph on the right side of Match Graphs.
fn match_graphs_preview(ui: &mut egui::Ui, app: &App, st: &MatchGraphsState) {
    let preview_id = st
        .preview
        .or_else(|| st.targets.iter().find(|t| t.2).map(|t| t.0))
        .or_else(|| st.targets.first().map(|t| t.0));
    ui.vertical(|ui| {
        ui.set_min_width(370.0);
        let Some(target_id) = preview_id else {
            ui.label(egui::RichText::new(tr("No other graphs in this project to preview.")).weak());
            return;
        };
        let Some(ex) = app.session.project.sheet(st.example).and_then(|s| s.as_graph()) else {
            return;
        };
        let Some(before) = app.session.project.sheet(target_id).and_then(|s| s.as_graph()) else {
            return;
        };
        let name =
            app.session.project.sheet(target_id).map_or_else(String::new, |s| s.name.clone());
        ui.strong(crate::i18n::tr_args("Live preview - {}", &[&name]));
        let mut after = before.clone();
        after.apply_format_of(ex, st.parts());
        ui.horizontal(|ui| {
            paint_graph_thumbnail(ui, app, before, "Before");
            paint_graph_thumbnail(ui, app, &after, "After");
        });
    });
}

/// Renders one framed graph miniature with a caption underneath.
fn paint_graph_thumbnail(
    ui: &mut egui::Ui,
    app: &App,
    spec: &variance_engine::core::GraphSpec,
    caption: &str,
) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(tr(caption)).small().weak());
        let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 145.0), egui::Sense::hover());
        let p = crate::theme::ui_palette(ui);
        let dl = variance_engine::render::graph::render_spec(
            &app.session.project,
            spec,
            variance_engine::render::RenderOptions::default(),
        );
        let bg = dl.background.map_or(egui::Color32::WHITE, c32);
        ui.painter().rect_filled(rect, 4.0, bg);
        ui.painter().rect_stroke(
            rect,
            4.0,
            egui::Stroke::new(1.0, p.border_strong),
            egui::StrokeKind::Inside,
        );
        crate::thumbs::paint_fitted(ui.painter(), &dl, rect.shrink(8.0));
    });
}

/// Significance Brackets dialog: which analysis, which comparisons, how they look.
pub struct PairwiseState {
    /// Graph.
    pub graph: SheetId,
    /// Comparisons drawn on it.
    pub spec: PairwiseSpec,
}

/// Shows the Significance Brackets dialog; returns `false` once closed.
pub(super) fn pairwise(ctx: &egui::Context, app: &mut App, st: &mut PairwiseState) -> bool {
    let mut open = true;
    let mut close = false;
    let source = app.session.project.sheet(st.graph).and_then(|s| s.as_graph()).map(|g| g.source);
    window("Significance Brackets").default_width(460.0).open(&mut open).show(ctx, |ui| {
        pairwise_source_and_list(ui, app, st, source);
        pairwise_style_grid(ui, &mut st.spec);
        ui.separator();
        ui.horizontal(|ui| {
            let present = app
                .session
                .project
                .sheet(st.graph)
                .and_then(|s| s.as_graph())
                .is_some_and(|g| g.pairwise.is_some());
            if present && ui.button(tr("Remove the comparisons")).clicked() {
                let r =
                    app.session.edit_graph(st.graph, "Remove comparisons", |g| g.pairwise = None);
                if let Err(e) = r {
                    app.status(e.to_string());
                }
                close = true;
            }
            if !st.spec.offsets.is_empty() && ui.button(tr("Reset positions")).clicked() {
                st.spec.offsets.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "OK").clicked() {
                    let spec = st.spec.clone();
                    let r = app.session.edit_graph(st.graph, "Pairwise comparisons", |g| {
                        g.pairwise = Some(spec);
                    });
                    if let Err(e) = r {
                        app.status(e.to_string());
                    }
                    close = true;
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Analysis selector and individual pairwise comparison checkboxes.
fn pairwise_source_and_list(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut PairwiseState,
    source: Option<SheetId>,
) {
    // Analyses of the data of the graph that compare data sets.
    let analyses: Vec<(SheetId, String)> = app
        .session
        .sheets(SheetKind::Results)
        .into_iter()
        .filter_map(|r| {
            let s = app.session.project.sheet(r)?;
            let rs = s.as_results()?;
            (Some(rs.input) == source
                && rs.book.as_ref().is_some_and(|b| !b.comparisons.is_empty()))
            .then(|| (r, s.name.clone()))
        })
        .collect();
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Comparisons from:")).strong());
        let current = analyses
            .iter()
            .find(|a| a.0 == st.spec.results)
            .map_or_else(|| tr("(none)").into_owned(), |a| a.1.clone());
        crate::theme::combo_box("pw_analysis").selected_text(current).width(260.0).show_ui(
            ui,
            |ui| {
                for (id, name) in &analyses {
                    if ui.selectable_label(st.spec.results == *id, name).clicked() {
                        st.spec.results = *id;
                        st.spec.hidden.clear();
                    }
                }
            },
        );
    });
    // The comparisons, each with its P value.
    let table = app.session.project.table(source.unwrap_or(st.graph), None);
    let name = |d: usize| {
        table
            .and_then(|t| t.datasets.get(d))
            .map_or_else(|| variance_engine::core::table::letter(d), |x| x.title.clone())
    };
    let book = app
        .session
        .project
        .sheet(st.spec.results)
        .and_then(|s| s.as_results())
        .and_then(|r| r.book.clone());
    ui.label(egui::RichText::new(tr("Comparisons to plot:")).strong());
    egui::Frame::group(ui.style()).show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
            if let Some(b) = &book {
                for c in b.comparisons.iter().filter(|c| c.row.is_none()) {
                    let mut shown = !st.spec.hidden.contains(&(c.a, c.b));
                    let label = format!(
                        "{} vs. {}   ({})",
                        name(c.a),
                        name(c.b),
                        variance_engine::core::format::format_p_after("P = ", c.p, b.p_style)
                    );
                    if ui.checkbox(&mut shown, label).changed() {
                        if shown {
                            st.spec.hidden.retain(|x| *x != (c.a, c.b));
                        } else {
                            st.spec.hidden.push((c.a, c.b));
                        }
                    }
                }
            }
        });
    });
}

/// Styling options (label mode, P prefix, threshold, font size, line width, color) for brackets.
fn pairwise_style_grid(ui: &mut egui::Ui, spec: &mut PairwiseSpec) {
    egui::Grid::new("pw_format").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Show:"));
        ui.horizontal(|ui| {
            ui.radio_value(&mut spec.label, PairwiseLabel::Asterisks, tr("Asterisks"));
            ui.radio_value(&mut spec.label, PairwiseLabel::PValues, tr("P values"));
        });
        ui.end_row();
        ui.label(tr("Prefix of P values:"));
        ui.add_enabled(
            spec.label == PairwiseLabel::PValues,
            egui::TextEdit::singleline(&mut spec.prefix).desired_width(80.0),
        );
        ui.end_row();
        ui.label(tr("Comparisons shown:"));
        ui.horizontal(|ui| {
            let mut only = spec.threshold.is_some();
            if ui.checkbox(&mut only, tr("Only when P ≤")).changed() {
                spec.threshold = only.then_some(0.05);
            }
            if let Some(t) = spec.threshold.as_mut() {
                ui.add(egui::DragValue::new(t).range(0.0..=1.0).speed(0.001));
            }
        });
        ui.end_row();
        ui.label(tr("Font size:"));
        ui.add(egui::DragValue::new(&mut spec.font_size).range(4.0..=36.0).suffix(" pt"));
        ui.end_row();
        ui.label(tr("Brackets:"));
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut spec.line_width)
                    .range(0.25..=4.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            let mut auto = spec.color.is_none();
            if ui.checkbox(&mut auto, tr("Color of the axes")).changed() {
                spec.color = (!auto).then_some(Color::BLACK);
            }
            if let Some(c) = spec.color.as_mut() {
                let mut col = c32(*c);
                if ui.color_edit_button_srgba(&mut col).changed() {
                    *c = from_c32(col);
                }
            }
        });
        ui.end_row();
    });
}

/// Shows the Graph Size dialog; returns `false` once closed.
pub(super) fn resize(ctx: &egui::Context, app: &mut App, v: &mut [f32; 2]) -> bool {
    let mut open = true;
    let mut close = false;
    let (factor, unit) = match app.session.prefs.units {
        Units::Inches => (72.0, "in"),
        Units::Centimeters => (72.0 / 2.54, "cm"),
    };
    window("Graph Size").open(&mut open).show(ctx, |ui| {
        ui.label(tr("Size of the plot area:"));
        egui::Grid::new("rs").num_columns(2).show(ui, |ui| {
            let mut w = v[0] / factor;
            let mut h = v[1] / factor;
            ui.label(crate::i18n::tr_args("Width ({})", &[&unit]));
            ui.add(egui::DragValue::new(&mut w).speed(0.05).range(0.5..=60.0));
            ui.end_row();
            ui.label(crate::i18n::tr_args("Height ({})", &[&unit]));
            ui.add(egui::DragValue::new(&mut h).speed(0.05).range(0.5..=60.0));
            ui.end_row();
            v[0] = w * factor;
            v[1] = h * factor;
        });
        let (ok, cancel) = buttons(ui);
        if ok {
            if let Some((g, SheetKind::Graph)) = app.current() {
                let (w, h) = (v[0], v[1]);
                if let Err(e) = app.session.edit_graph(g, "Resize graph", |s| {
                    s.width = w.clamp(40.0, 2000.0);
                    s.height = h.clamp(40.0, 2000.0);
                }) {
                    app.status(e.to_string());
                }
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// One entry in [`DataSetsState`].
#[derive(Clone)]
struct DataSetRow {
    /// Optional foreign source sheet (`None` = primary graph table).
    source: Option<SheetId>,
    /// Optional output table index when `source` is a results sheet.
    source_output: Option<usize>,
    /// Dataset column index inside its source table.
    dataset: usize,
    /// Display title.
    title: String,
    /// Whether this series is visible on the graph.
    visible: bool,
    /// Per-series placement override on grouped graphs.
    placement: variance_engine::core::graph::SeriesPlacement,
}

/// Data sets on a graph: which are plotted, from which table, and in which order.
pub struct DataSetsState {
    /// Target graph sheet whose plotted data sets are edited.
    graph: SheetId,
    /// Ordered rows shown in the dialog.
    rows: Vec<DataSetRow>,
}

impl DataSetsState {
    /// Dialog for a graph.
    pub fn new(app: &App, graph: SheetId) -> Option<Self> {
        let g = app.session.project.sheet(graph)?.as_graph()?;
        let t = app.session.project.table(g.source, g.source_output)?;
        let mut rows: Vec<DataSetRow> = g
            .datasets
            .iter()
            .filter_map(|d| {
                let tbl = d
                    .source
                    .and_then(|id| app.session.project.table(id, d.source_output))
                    .unwrap_or(t);
                let ds = tbl.datasets.get(d.dataset)?;
                let title = if let Some(src) = d.source.filter(|&s| s != g.source) {
                    let sname = app.session.project.sheet(src).map_or("", |s| s.name.as_str());
                    format!("{sname} · {}", ds.title)
                } else {
                    ds.title.clone()
                };
                Some(DataSetRow {
                    source: d.source,
                    source_output: d.source_output,
                    dataset: d.dataset,
                    title,
                    visible: d.visible,
                    placement: d.placement,
                })
            })
            .collect();
        for (i, d) in t.datasets.iter().enumerate() {
            if !rows.iter().any(|r| r.source.is_none() && r.dataset == i) {
                rows.push(DataSetRow {
                    source: None,
                    source_output: None,
                    dataset: i,
                    title: d.title.clone(),
                    visible: false,
                    placement: variance_engine::core::graph::SeriesPlacement::Auto,
                });
            }
        }
        Some(Self { graph, rows })
    }
}

/// Shows the Plotted Data Sets dialog; returns `false` once closed.
pub(super) fn datasets(ctx: &egui::Context, app: &mut App, st: &mut DataSetsState) -> bool {
    let mut open = true;
    let mut close = false;
    let supports_placement = app
        .session
        .project
        .sheet(st.graph)
        .and_then(|s| s.as_graph())
        .is_some_and(|g| g.uses(variance_engine::core::graph::Setting::Placement));
    window("Plotted Data Sets").default_width(500.0).open(&mut open).show(ctx, |ui| {
        ui.label(tr("Check the data sets to plot; the order sets the drawing and legend order."));
        datasets_rows_list(ui, &mut st.rows, supports_placement);
        datasets_toolbar(ui, app, st);
        let (ok, cancel) = buttons(ui);
        if ok {
            apply_datasets_edit(app, st);
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Renders the scrollable list of plotted data sets with reorder and placement controls.
fn datasets_rows_list(ui: &mut egui::Ui, rows: &mut Vec<DataSetRow>, supports_placement: bool) {
    use variance_engine::core::graph::SeriesPlacement;
    let mut swap: Option<(usize, usize)> = None;
    let mut remove: Option<usize> = None;
    let n = rows.len();
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        for (i, row) in rows.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                if ui.add_enabled(i > 0, egui::Button::new("⏶").small()).clicked() {
                    swap = Some((i, i - 1));
                }
                if ui.add_enabled(i + 1 < n, egui::Button::new("⏷").small()).clicked() {
                    swap = Some((i, i + 1));
                }
                ui.checkbox(
                    &mut row.visible,
                    format!(
                        "{} - {}",
                        variance_engine::core::table::letter(row.dataset),
                        row.title
                    ),
                );
                if supports_placement {
                    crate::theme::combo_box(format!("ds_place_{i}"))
                        .width(120.0)
                        .selected_text(tr(row.placement.label()))
                        .show_ui(ui, |ui| {
                            for p in SeriesPlacement::ALL {
                                ui.selectable_value(&mut row.placement, p, tr(p.label()));
                            }
                        });
                }
                if row.source.is_some()
                    && ui.small_button("×").on_hover_text(tr("Remove foreign series")).clicked()
                {
                    remove = Some(i);
                }
            });
        }
    });
    if let Some((a, b)) = swap {
        rows.swap(a, b);
    }
    if let Some(i) = remove {
        rows.remove(i);
    }
}

/// Renders bulk order/visibility buttons and the menu to add series from other tables.
fn datasets_toolbar(ui: &mut egui::Ui, app: &App, st: &mut DataSetsState) {
    let primary = app
        .session
        .project
        .sheet(st.graph)
        .and_then(|s| s.as_graph())
        .map(|g| (g.source, g.source_output));
    ui.horizontal(|ui| {
        if ui.button(tr("Reverse order")).clicked() {
            st.rows.reverse();
        }
        if ui.button(tr("Check all")).clicked() {
            st.rows.iter_mut().for_each(|r| r.visible = true);
        }
        ui.menu_button(tr("Add from table…"), |ui| {
            add_foreign_dataset_menu(ui, app, primary, &mut st.rows);
        });
    });
}

/// Submenus listing datasets from other Data and Results output tables not yet in `rows`.
fn add_foreign_dataset_menu(
    ui: &mut egui::Ui,
    app: &App,
    primary: Option<(SheetId, Option<usize>)>,
    rows: &mut Vec<DataSetRow>,
) {
    let mut sources: Vec<(SheetId, Option<usize>, String)> = Vec::new();
    for id in app.session.sheets(SheetKind::Data) {
        if primary == Some((id, None)) {
            continue;
        }
        if let Some(s) = app.session.project.sheet(id) {
            sources.push((id, None, s.name.clone()));
        }
    }
    for id in app.session.sheets(SheetKind::Results) {
        let Some(s) = app.session.project.sheet(id) else { continue };
        let Some(book) = s.as_results().and_then(|r| r.book.as_ref()) else { continue };
        for (k, o) in book.outputs.iter().enumerate() {
            if primary == Some((id, Some(k))) {
                continue;
            }
            sources.push((id, Some(k), format!("{} ({})", s.name, o.name)));
        }
    }
    for (id, output, name) in sources {
        let Some(tbl) = app.session.project.table(id, output) else { continue };
        if tbl.datasets.is_empty() {
            continue;
        }
        ui.menu_button(&name, |ui| {
            for (d, ds) in tbl.datasets.iter().enumerate() {
                let exists = rows
                    .iter()
                    .any(|r| r.source == Some(id) && r.source_output == output && r.dataset == d);
                if exists {
                    continue;
                }
                let label = if ds.title.is_empty() {
                    variance_engine::core::table::letter(d)
                } else {
                    ds.title.clone()
                };
                if ui.button(&label).clicked() {
                    rows.push(DataSetRow {
                        source: Some(id),
                        source_output: output,
                        dataset: d,
                        title: format!("{name} · {label}"),
                        visible: true,
                        placement: variance_engine::core::graph::SeriesPlacement::Auto,
                    });
                    ui.close();
                }
            }
        });
    }
}

/// Applies the edited plotted data sets list back to the graph sheet.
fn apply_datasets_edit(app: &mut App, st: &DataSetsState) {
    let rows = st.rows.clone();
    let r = app.session.edit_graph(st.graph, "Plotted data sets", |g| {
        let old = g.datasets.clone();
        let mut new = Vec::new();
        for (k, row) in rows.iter().enumerate() {
            let existing = old
                .iter()
                .find(|p| {
                    p.source == row.source
                        && p.source_output == row.source_output
                        && p.dataset == row.dataset
                })
                .cloned();
            let had = existing.is_some();
            let mut pd = existing.unwrap_or_else(|| {
                let mut p = g.plotted(row.dataset, k);
                p.source = row.source;
                p.source_output = row.source_output;
                p
            });
            pd.visible = row.visible;
            pd.placement = row.placement;
            if row.visible || had {
                new.push(pd);
            }
        }
        g.datasets = new;
    });
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Definition of a color scheme.
pub struct ColorSchemeState {
    /// Working copy of the color scheme being created or edited.
    scheme: ColorScheme,
}

impl ColorSchemeState {
    /// Dialog starting from the scheme of the current graph.
    pub fn new(app: &App) -> Self {
        let name = app
            .current()
            .and_then(|(id, _)| app.session.project.sheet(id))
            .and_then(|s| s.as_graph())
            .map_or_else(|| app.session.prefs.color_scheme.clone(), |g| g.color_scheme.clone());
        let mut scheme = app
            .session
            .project
            .color_schemes
            .iter()
            .find(|s| s.name == name)
            .cloned()
            .unwrap_or_else(|| variance_engine::core::style::scheme_by_name(&name));
        scheme.colors.resize(10, Color::BLACK);
        if !app.session.project.color_schemes.iter().any(|s| s.name == scheme.name) {
            scheme.name = crate::i18n::tr_args("{} (custom)", &[&scheme.name]);
        }
        Self { scheme }
    }
}

/// Shows the Edit Palettes dialog; returns `false` once closed.
pub(super) fn color_scheme(ctx: &egui::Context, app: &mut App, st: &mut ColorSchemeState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Edit palettes").default_width(420.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Name"));
            ui.text_edit_singleline(&mut st.scheme.name);
        });
        ui.label(tr("Colors of data sets 1 to 10:"));
        ui.horizontal_wrapped(|ui| {
            for (i, c) in st.scheme.colors.iter_mut().enumerate() {
                ui.vertical(|ui| {
                    ui.label(format!("{}", i + 1));
                    let mut c32v = c32(*c);
                    if ui.color_edit_button_srgba(&mut c32v).changed() {
                        *c = from_c32(c32v);
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            let mut bg = c32(st.scheme.background);
            ui.label(tr("Background"));
            if ui.color_edit_button_srgba(&mut bg).changed() {
                st.scheme.background = from_c32(bg);
            }
            let mut fg = c32(st.scheme.foreground);
            ui.label(tr("Axes and text"));
            if ui.color_edit_button_srgba(&mut fg).changed() {
                st.scheme.foreground = from_c32(fg);
            }
        });
        // Preview.
        let (rect, painter) = ui.allocate_painter(egui::vec2(380.0, 40.0), egui::Sense::hover());
        painter.rect_filled(rect.rect, 2.0, c32(st.scheme.background));
        for (i, c) in st.scheme.colors.iter().enumerate() {
            let x = rect.rect.left() + 10.0 + i as f32 * 36.0;
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(x, rect.rect.top() + 8.0),
                    egui::vec2(28.0, 24.0),
                ),
                2.0,
                c32(*c),
            );
        }
        ui.separator();
        ui.horizontal(|ui| {
            let save = |app: &mut App, scheme: &ColorScheme| {
                let s = scheme.clone();
                let r = app.session.modify("Edit palettes", &[], |p| {
                    p.color_schemes.retain(|x| x.name != s.name);
                    p.color_schemes.push(s);
                    Ok(())
                });
                if let Err(e) = r {
                    app.status(e.to_string());
                }
            };
            if ui.button(tr("Apply to the current graph")).clicked() {
                save(app, &st.scheme);
                app.cmd(crate::commands::Cmd::ColorScheme(st.scheme.name.clone()));
                close = true;
            }
            if ui.button(tr("Save in the project")).clicked() {
                save(app, &st.scheme);
                close = true;
            }
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
    });
    open && !close
}

/// Background color of a graph or layout, or plotting-area color of a graph.
pub struct SheetColor {
    /// Target graph or layout sheet.
    sheet: SheetId,
    /// When `true`, edits the graph's plot-area fill instead of the page background.
    plot_area: bool,
    /// Selected fill color.
    color: Color,
    /// When `true`, clears the fill to transparent / none.
    none: bool,
}

impl SheetColor {
    /// Dialog for a sheet.
    pub fn new(app: &App, sheet: SheetId, plot_area: bool) -> Self {
        let (color, none) = match app.session.project.sheet(sheet).map(|s| &s.content) {
            Some(variance_engine::core::SheetContent::Graph(g)) if plot_area => {
                (g.plot_background.unwrap_or(Color::WHITE), g.plot_background.is_none())
            }
            Some(variance_engine::core::SheetContent::Graph(g)) => (g.background, false),
            Some(variance_engine::core::SheetContent::Layout(l)) => (l.background, false),
            _ => (Color::WHITE, false),
        };
        Self { sheet, plot_area, color, none }
    }
}

/// Shows the Background Color or Plot Area Color dialog; returns `false` once closed.
pub(super) fn sheet_color(ctx: &egui::Context, app: &mut App, st: &mut SheetColor) -> bool {
    let mut open = true;
    let mut close = false;
    window(if st.plot_area { "Plot Area Color" } else { "Background Color" }).open(&mut open).show(
        ctx,
        |ui| {
            let mut c = c32(st.color);
            ui.horizontal(|ui| {
                ui.label(tr("Color"));
                if ui.color_edit_button_srgba(&mut c).changed() {
                    st.color = from_c32(c);
                    st.none = false;
                }
            });
            if st.plot_area {
                ui.checkbox(&mut st.none, tr("Transparent (no fill)"));
            }
            let (ok, cancel) = buttons(ui);
            if ok {
                let (color, none, plot) = (st.color, st.none, st.plot_area);
                let r = match app
                    .session
                    .project
                    .sheet(st.sheet)
                    .map(variance_engine::core::Sheet::kind)
                {
                    Some(SheetKind::Graph) => app.session.edit_graph_live(st.sheet, "Color", |g| {
                        if plot {
                            g.plot_background = (!none).then_some(color);
                        } else {
                            g.background = color;
                        }
                    }),
                    Some(SheetKind::Layout) => {
                        app.session.edit_layout_live(st.sheet, "Color", |l| l.background = color)
                    }
                    _ => Ok(()),
                };
                if let Err(e) = r {
                    app.status(e.to_string());
                }
                close = true;
            }
            close |= cancel;
        },
    );
    open && !close
}
