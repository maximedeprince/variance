//! Create New Graph and Change Graph Type dialog with family tabs, thumbnail tiles, and
//! live graph preview.

use super::section;
use crate::app::App;
use crate::i18n::tr;
use crate::thumbs;
use eframe::egui;
use variance_engine::core::graph::{Center, ErrorKind, GraphKind, LineFormat, PlottedCurve};
use variance_engine::core::{SheetId, SheetKind, TableKind};
use variance_engine::render::RenderOptions;

/// Family of a graph type: the tabs of the graph pickers.
pub fn family(kind: GraphKind) -> &'static str {
    match kind {
        GraphKind::XyPoints
        | GraphKind::XyPointsLines
        | GraphKind::XyLines
        | GraphKind::XySpikes
        | GraphKind::XyArea
        | GraphKind::XyBars
        | GraphKind::XyReplicates
        | GraphKind::XyReplicatesConnected
        | GraphKind::XyReplicatesMeans
        | GraphKind::XyStaircase => "XY",
        GraphKind::ColumnScatter
        | GraphKind::ColumnScatterBar
        | GraphKind::ColumnBeforeAfter
        | GraphKind::ColumnEstimation
        | GraphKind::NestedSuperPlot
        | GraphKind::GroupedScatter
        | GraphKind::GroupedScatterBars
        | GraphKind::GroupedSuperimposed
        | GraphKind::GroupedSeparatedScatter
        | GraphKind::GroupedReplicatesConnected => "Each value",
        GraphKind::ColumnBox
        | GraphKind::ColumnViolin
        | GraphKind::ColumnBoxViolin
        | GraphKind::ColumnRaincloud
        | GraphKind::ColumnFloatingBar
        | GraphKind::ColumnLowHigh
        | GraphKind::GroupedBox
        | GraphKind::GroupedViolin
        | GraphKind::GroupedLowHigh => "Distributions",
        GraphKind::ColumnBar | GraphKind::ColumnMeanError => "Center and spread",
        GraphKind::GroupedInterleaved
        | GraphKind::GroupedStacked
        | GraphKind::GroupedSeparated
        | GraphKind::GroupedPointsLines
        | GraphKind::GroupedArea => "Summaries",
        GraphKind::GroupedHeatmap | GraphKind::MvHeatmap => "Heat map",
        GraphKind::Forest => "Forest plot",
        GraphKind::Survival | GraphKind::SurvivalPoints | GraphKind::SurvivalErrors => "Survival",
        GraphKind::Pie | GraphKind::Donut | GraphKind::PartsStacked | GraphKind::DotMatrix => {
            "Proportions"
        }
        GraphKind::Bubble => "Bubble plot",
        GraphKind::Dendrogram => "Dendrogram",
    }
}

/// Tabs of the graph types of a table type, in order.
pub fn tabs(table: TableKind) -> Vec<(&'static str, Vec<GraphKind>)> {
    let mut out: Vec<(&'static str, Vec<GraphKind>)> = Vec::new();
    for &g in GraphKind::for_table(table) {
        let f = family(g);
        match out.iter_mut().find(|(name, _)| *name == f) {
            Some((_, v)) => v.push(g),
            None => out.push((f, vec![g])),
        }
    }
    out
}

/// Whether the graph type shows a center value with error bars.
pub fn has_plot_choice(kind: GraphKind) -> bool {
    matches!(
        kind,
        GraphKind::XyPoints
            | GraphKind::XyPointsLines
            | GraphKind::XyLines
            | GraphKind::XyBars
            | GraphKind::ColumnScatter
            | GraphKind::ColumnScatterBar
            | GraphKind::ColumnBar
            | GraphKind::ColumnMeanError
            | GraphKind::NestedSuperPlot
            | GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::GroupedScatter
            | GraphKind::GroupedPointsLines
            | GraphKind::XyReplicatesMeans
            | GraphKind::GroupedScatterBars
            | GraphKind::GroupedSuperimposed
            | GraphKind::GroupedSeparatedScatter
            | GraphKind::GroupedArea
            | GraphKind::ColumnLowHigh
            | GraphKind::GroupedLowHigh
    )
}

/// State of the Create New Graph dialog (also Change Graph Type).
pub struct NewGraphState {
    /// Source sheet and output table.
    source: Option<(SheetId, Option<usize>)>,
    /// Graph changed instead of a new one (Change Graph Type).
    change: Option<SheetId>,
    /// Family of graph types shown (the table type whose graphs they are).
    pub(crate) family: TableKind,
    /// Selected tab index inside `family`'s graph-type catalog.
    pub(crate) tab: usize,
    /// Currently selected graph kind.
    pub(crate) kind: GraphKind,
    /// Summary center metric (mean, median, geometric mean) for summary plots.
    center: Center,
    /// Error bar statistic (SD, SEM, 95% CI, range) for summary plots.
    error: ErrorKind,
    /// Replicates of a same X side by side (graphs of individual replicates).
    stagger: bool,
    /// Plot only the checked subset of data sets instead of every data set.
    selected_only: bool,
    /// Per-dataset inclusion flags when `selected_only` is enabled.
    datasets: Vec<bool>,
    /// Overlay fitted curves from analyses linked to the source table.
    curves: bool,
    /// Create one separate graph sheet per data set instead of one combined graph.
    one_per_dataset: bool,
    /// Optional Y-axis title applied to the created graph.
    y_title: String,
    /// Save this graph kind as the default for the source table kind.
    set_default: bool,
}

impl NewGraphState {
    /// Builds initial dialog state for a source table or results output table.
    fn with_source(app: &App, source: Option<(SheetId, Option<usize>)>) -> Self {
        let table = source.and_then(|(id, out)| app.session.project.table(id, out));
        let table_kind = table.map_or(TableKind::XY, |t| t.kind);
        let kind = app
            .session
            .prefs
            .default_graph(table_kind)
            .unwrap_or_else(|| GraphKind::for_table(table_kind)[0]);
        let tab = tabs(table_kind).iter().position(|(_, v)| v.contains(&kind)).unwrap_or(0);
        Self {
            source,
            change: None,
            family: table_kind,
            tab,
            kind,
            center: Center::Mean,
            error: app.session.prefs.error_kind,
            stagger: false,
            selected_only: false,
            datasets: vec![true; table.map_or(0, |t| t.datasets.len())],
            curves: true,
            one_per_dataset: false,
            y_title: String::new(),
            set_default: false,
        }
    }

    /// New graph of a table (or of an output table of results).
    pub fn new(app: &App, source: Option<(SheetId, Option<usize>)>) -> Self {
        Self::with_source(app, source)
    }

    /// Change of the type of an existing graph.
    pub fn change(app: &App, graph: SheetId) -> Self {
        let g = app.session.project.sheet(graph).and_then(|s| s.as_graph()).cloned();
        let mut st = Self::with_source(app, g.as_ref().map(|g| (g.source, g.source_output)));
        if let Some(g) = g {
            let table_kind = app
                .session
                .project
                .table(g.source, g.source_output)
                .map_or(TableKind::XY, |t| t.kind);
            st.kind = g.kind;
            // The family showing the current type of the graph.
            st.family = g.kind.family_of(table_kind);
            st.tab = tabs(st.family).iter().position(|(_, v)| v.contains(&g.kind)).unwrap_or(0);
            st.center = g.center;
            st.error = g.error_kind;
            st.stagger = g.stagger_replicates;
        }
        st.change = Some(graph);
        st
    }
}

/// The Create New Graph (or Change Graph Type) dialog; returns `false` once closed.
pub(super) fn new_graph_dialog(ctx: &egui::Context, app: &mut App, st: &mut NewGraphState) -> bool {
    let mut open = true;
    let mut close = false;
    let title = if st.change.is_some() { "Graph Type" } else { "New Graph" };
    crate::theme::dialog(title).resizable(true).default_width(692.0).open(&mut open).show(
        ctx,
        |ui| {
            if st.change.is_none() {
                source_section(ui, app, st);
            }
            let table_kind =
                st.source.and_then(|(id, out)| app.session.project.table(id, out)).map(|t| t.kind);
            let Some(table_kind) = table_kind else {
                ui.label(tr("Choose a data table to graph."));
                return;
            };
            let family_tabs = graph_type_picker(ui, app, st, table_kind, &mut close);
            ui.add_space(10.0);
            graph_options_and_preview(ui, app, st, table_kind, &family_tabs);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::primary_button(ui, "OK").clicked() {
                        close = apply(app, st);
                    }
                    if crate::theme::secondary_button(ui, "Cancel").clicked() {
                        close = true;
                    }
                });
            });
        },
    );
    open && !close
}

/// Source table selector, dataset checkboxes, curve inclusion, and Y-axis title.
fn source_section(ui: &mut egui::Ui, app: &App, st: &mut NewGraphState) {
    let tables: Vec<SheetId> = app.session.sheets(SheetKind::Data);
    section(ui, "Data sets shown");
    ui.horizontal(|ui| {
        ui.label(tr("Table:"));
        let name = |id: SheetId| {
            app.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone())
        };
        let current = st.source.map_or_else(
            || tr("Choose a table").into_owned(),
            |(id, out)| {
                let n = name(id);
                match out {
                    Some(o) => {
                        let out_name = app
                            .session
                            .project
                            .sheet(id)
                            .and_then(|s| s.as_results())
                            .and_then(|r| r.book.as_ref())
                            .and_then(|b| b.outputs.get(o))
                            .map_or_else(String::new, |x| x.name.clone());
                        format!("{n}: {out_name}")
                    }
                    None => n,
                }
            },
        );
        let mut chosen = None;
        crate::theme::combo_box("graph_table").selected_text(current).width(280.0).show_ui(
            ui,
            |ui| {
                for id in &tables {
                    if ui.selectable_label(st.source == Some((*id, None)), name(*id)).clicked() {
                        chosen = Some((*id, None));
                    }
                }
            },
        );
        if let Some(src) = chosen {
            *st = NewGraphState::new(app, Some(src));
        }
    });
    let set_names: Vec<String> = st
        .source
        .and_then(|(id, out)| app.session.project.table(id, out))
        .map(|t| t.datasets.iter().map(|d| d.title.clone()).collect())
        .unwrap_or_default();
    ui.indent("graph_sets", |ui| {
        ui.checkbox(&mut st.selected_only, tr("Only the selected data sets"));
        if st.selected_only {
            ui.horizontal_wrapped(|ui| {
                for (i, n) in set_names.iter().enumerate() {
                    if let Some(on) = st.datasets.get_mut(i) {
                        let label = if n.is_empty() {
                            variance_engine::core::table::letter(i)
                        } else {
                            n.clone()
                        };
                        ui.checkbox(on, label);
                    }
                }
            });
        }
        ui.checkbox(&mut st.curves, tr("Include the fitted curves"));
        ui.checkbox(&mut st.one_per_dataset, tr("One graph per data set"));
        ui.horizontal(|ui| {
            ui.label(tr("Y axis title:"));
            ui.add(
                egui::TextEdit::singleline(&mut st.y_title)
                    .hint_text(tr("automatic"))
                    .desired_width(260.0),
            );
        });
    });
}

/// Family dropdown, tab strip, and scrollable strip of graph-type thumbnails.
fn graph_type_picker(
    ui: &mut egui::Ui,
    app: &mut App,
    st: &mut NewGraphState,
    table_kind: TableKind,
    close: &mut bool,
) -> Vec<(&'static str, Vec<GraphKind>)> {
    if st.change.is_none() {
        section(ui, "Graph type");
    }
    // Every family of graphs: the table's own, or another one reading its data another
    // way (an XY table as columns, a column table as parts of a whole, rows as X…).
    let families = GraphKind::all_families();
    if !families.contains(&st.family) {
        st.family = table_kind;
    }
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Graphs for:")).strong());
        let before = st.family;
        crate::theme::combo_box("graph_family")
            .selected_text(tr(st.family.label()))
            .width(200.0)
            .show_ui(ui, |ui| {
                for &f in families {
                    ui.selectable_value(&mut st.family, f, tr(f.label()));
                }
            });
        if st.family != before {
            st.tab = 0;
            st.kind = GraphKind::for_table(st.family)[0];
        }
        if st.family != table_kind {
            ui.label(
                egui::RichText::new(crate::i18n::tr_args(
                    "(data of a {} table)",
                    &[&tr(table_kind.label())],
                ))
                .weak(),
            );
        }
    });
    let family_tabs = tabs(st.family);
    st.tab = st.tab.min(family_tabs.len().saturating_sub(1));
    let tab_labels: Vec<&str> = family_tabs.iter().map(|(name, _)| *name).collect();
    if crate::theme::tab_bar_indexed(ui, &mut st.tab, &tab_labels, record_graph_tab)
        && let Some((_, kinds)) = family_tabs.get(st.tab)
        && !kinds.contains(&st.kind)
    {
        st.kind = kinds[0];
    }
    ui.add_space(6.0);
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(if p.dark { p.panel } else { p.faint })
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(4)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width().max(0.0));
            egui::ScrollArea::horizontal().id_salt("graph_tiles").auto_shrink([false, true]).show(
                ui,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if let Some((_, kinds)) = family_tabs.get(st.tab) {
                            for &k in kinds {
                                let r = thumbs::graph_tile(
                                    ui,
                                    st.family,
                                    k,
                                    st.kind == k,
                                    egui::vec2(124.0, 94.0),
                                );
                                if r.clicked() {
                                    st.kind = k;
                                }
                                if crate::app::double_clicked(&r) {
                                    st.kind = k;
                                    *close = apply(app, st);
                                }
                            }
                        }
                    });
                },
            );
        });
    family_tabs
}

/// Center/error/replicate options alongside the live graph preview with prev/next stepping.
fn graph_options_and_preview(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut NewGraphState,
    table_kind: TableKind,
    family_tabs: &[(&'static str, Vec<GraphKind>)],
) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.vertical(|ui| {
            ui.set_min_width(264.0);
            ui.label(
                egui::RichText::new(tr(st.kind.label()).as_ref())
                    .font(crate::theme::semibold(14.0)),
            );
            ui.add_space(6.0);
            if has_plot_choice(st.kind) {
                crate::format::graph::plot_choice(ui, &mut st.center, &mut st.error);
            }
            // Only XY graphs place replicates side by side.
            if st.kind.shows_replicates()
                && matches!(
                    st.kind,
                    GraphKind::XyReplicates
                        | GraphKind::XyReplicatesConnected
                        | GraphKind::XyReplicatesMeans
                )
            {
                // Every replicate is plotted: aligned on its X, or side by side.
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(tr("Plot:")).strong());
                    ui.add_enabled(false, egui::Button::new(tr("Each replicate")));
                    crate::theme::combo_box("replicates_layout")
                        .selected_text(tr(if st.stagger { "Staggered" } else { "Aligned" }))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut st.stagger, false, tr("Aligned"));
                            ui.selectable_value(&mut st.stagger, true, tr("Staggered"));
                        });
                });
            }
            ui.add_space(6.0);
            ui.checkbox(
                &mut st.set_default,
                crate::i18n::tr_args("Set as default for {} tables", &[&tr(table_kind.label())]),
            );
        });
        graph_preview_column(ui, app, st, family_tabs);
    });
}

/// Live graph preview card flanked by vertically centered previous/next stepping buttons.
fn graph_preview_column(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut NewGraphState,
    family_tabs: &[(&'static str, Vec<GraphKind>)],
) {
    let card_size = egui::vec2(326.0, 218.0);
    let arrow_w = 28.0;
    let gap = 8.0;
    let row_w = arrow_w + gap + card_size.x + gap + arrow_w;
    ui.vertical(|ui| {
        ui.set_width(row_w);
        let all: Vec<GraphKind> = family_tabs.iter().flat_map(|(_, v)| v.iter().copied()).collect();
        let pos = all.iter().position(|k| *k == st.kind).unwrap_or(0);
        let kind_before = st.kind;
        // Align the header cleanly over the preview card (not over the left arrow).
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(arrow_w + gap);
            ui.allocate_ui_with_layout(
                egui::vec2(card_size.x, 16.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    crate::theme::section_label(ui, "Preview");
                    if !all.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{} / {}", pos + 1, all.len()))
                                    .small()
                                    .weak(),
                            );
                        });
                    }
                },
            );
        });
        ui.add_space(4.0);
        // Fixed-height centered row so both stepping arrows sit dead-center beside the card.
        ui.allocate_ui_with_layout(
            egui::vec2(row_w, card_size.y),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if preview_step_button(ui, crate::icons::Icon::ChevronLeft, arrow_w, pos > 0) {
                    st.kind = all[pos - 1];
                }
                let (rect, _) = ui.allocate_exact_size(card_size, egui::Sense::hover());
                let p = crate::theme::ui_palette(ui);
                let dl = preview_spec(app, st).map(|spec| {
                    variance_engine::render::graph::render_spec(
                        &app.session.project,
                        &spec,
                        RenderOptions::default(),
                    )
                });
                let bg = dl
                    .as_ref()
                    .and_then(|d| d.background)
                    .map_or(egui::Color32::WHITE, crate::paint::c32);
                ui.painter().rect_filled(rect, 4.0, bg);
                ui.painter().rect_stroke(
                    rect,
                    4.0,
                    egui::Stroke::new(1.0, p.border_strong),
                    egui::StrokeKind::Inside,
                );
                if let Some(dl) = dl {
                    thumbs::paint_fitted(ui.painter(), &dl, rect.shrink(12.0));
                }
                if preview_step_button(
                    ui,
                    crate::icons::Icon::ChevronRight,
                    arrow_w,
                    pos + 1 < all.len(),
                ) {
                    st.kind = all[pos + 1];
                }
            },
        );
        // The arrows go from tab to tab: the tab of the type follows.
        if st.kind != kind_before
            && let Some(t) = family_tabs.iter().position(|(_, v)| v.contains(&st.kind))
        {
            st.tab = t;
        }
    });
}

/// Square icon button stepping backward or forward through graph types in the preview row.
fn preview_step_button(
    ui: &mut egui::Ui,
    icon: crate::icons::Icon,
    side: f32,
    enabled: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(side, side),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() },
    );
    if ui.is_rect_visible(rect) {
        let v = if enabled {
            ui.style().interact(&resp)
        } else {
            &ui.style().visuals.widgets.noninteractive
        };
        ui.painter().rect(
            rect,
            v.corner_radius,
            v.weak_bg_fill,
            v.bg_stroke,
            egui::StrokeKind::Inside,
        );
        let p = crate::theme::ui_palette(ui);
        let ir = egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0));
        icon.paint(ui.painter(), ir, p, v.weak_bg_fill, enabled);
    }
    enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Graph shown in the preview: the graph changed, or a new graph of the chosen data, with
/// the chosen type.
fn preview_spec(app: &App, st: &NewGraphState) -> Option<variance_engine::core::GraphSpec> {
    let (source, output) = st.source?;
    let mut spec = if let Some(g) =
        st.change.and_then(|g| app.session.project.sheet(g)?.as_graph().cloned())
    {
        g
    } else {
        let t = app.session.project.table(source, output)?;
        let chosen: Vec<usize> = (0..t.datasets.len())
            .filter(|&i| !st.selected_only || st.datasets.get(i).copied().unwrap_or(false))
            .collect();
        let mut s = variance_engine::core::GraphSpec::new(source, t.kind, &chosen);
        s.source_output = output;
        s.width = app.session.prefs.graph_width;
        s.height = app.session.prefs.graph_height;
        s.x_axis.title = t.x_title.clone();
        s
    };
    spec.set_kind(st.kind);
    spec.stagger_replicates = st.stagger;
    if has_plot_choice(st.kind) {
        spec.center = st.center;
        spec.error_kind = st.error;
    }
    if !st.y_title.trim().is_empty() {
        spec.y_axis.title = st.y_title.clone();
    }
    Some(spec)
}

/// Creates the graph(s) or changes the graph. Returns whether the dialog can close.
fn apply(app: &mut App, st: &NewGraphState) -> bool {
    let Some((source, output)) = st.source else { return false };
    let Some(table_kind) = app.session.project.table(source, output).map(|t| t.kind) else {
        return false;
    };
    if st.set_default {
        app.session.prefs.set_default_graph(table_kind, st.kind);
        crate::prefs_store::save(&app.session.prefs);
    }
    let (kind, center, error, stagger) = (st.kind, st.center, st.error, st.stagger);
    if let Some(g) = st.change {
        let r = app.session.edit_graph(g, "Graph type", |spec| {
            spec.set_kind(kind);
            spec.stagger_replicates = stagger;
            if has_plot_choice(kind) {
                spec.center = center;
                spec.error_kind = error;
            }
        });
        if let Err(e) = r {
            app.status(e.to_string());
            return false;
        }
        return true;
    }
    let all: Vec<usize> = (0..st.datasets.len()).collect();
    let chosen: Vec<usize> = if st.selected_only {
        all.iter().copied().filter(|&i| st.datasets.get(i).copied().unwrap_or(false)).collect()
    } else {
        all
    };
    if chosen.is_empty() {
        app.status("Choose at least one data set to plot");
        return false;
    }
    let groups: Vec<Vec<usize>> =
        if st.one_per_dataset { chosen.iter().map(|&d| vec![d]).collect() } else { vec![chosen] };
    // Curves of the analyses of these data (fits, splines…), and the lines that go with an
    // output table of an analysis (bias and limits of agreement, diagonal of a ROC curve…).
    let curves: Vec<(SheetId, Vec<usize>)> = if st.curves {
        app.session
            .sheets(SheetKind::Results)
            .into_iter()
            .filter_map(|r| {
                let rs = app.session.project.sheet(r)?.as_results()?;
                let book = rs.book.as_ref()?;
                let wanted = |k: &usize| {
                    let c = &book.curves[*k];
                    if rs.input == source && rs.input_output == output {
                        c.on_output.is_none()
                    } else {
                        r == source && output.is_some() && c.on_output == output
                    }
                };
                let idx: Vec<usize> = (0..book.curves.len()).filter(wanted).collect();
                (!idx.is_empty()).then_some((r, idx))
            })
            .collect()
    } else {
        Vec::new()
    };
    let mark = app.session.undo_mark();
    for g in groups {
        let id = match app.session.new_graph(source, output, Some(kind)) {
            Ok(id) => id,
            Err(e) => {
                app.status(e.to_string());
                return false;
            }
        };
        let y_title = st.y_title.trim().to_string();
        let curves = curves.clone();
        let _ = app.session.edit_graph(id, "New graph", |spec| {
            if g.len() != spec.datasets.len() {
                spec.set_datasets(&g);
            }
            spec.stagger_replicates = stagger;
            if has_plot_choice(kind) {
                spec.center = center;
                spec.error_kind = error;
            }
            if !y_title.is_empty() {
                spec.y_axis.title = y_title;
            }
            for (results, idx) in curves {
                for curve in idx {
                    spec.curves.push(PlottedCurve {
                        results,
                        curve,
                        line: LineFormat { width: 1.5, ..Default::default() },
                        show_band: true,
                    });
                }
            }
        });
    }
    app.session.squash_undo(mark, "New graph");
    true
}

/// Records the tab rectangle during headless UI tests so tests can click family tabs.
#[cfg(not(test))]
fn record_graph_tab(_index: usize, _rect: egui::Rect) {}

/// Records the tab rectangle during headless UI tests so tests can click family tabs.
#[cfg(test)]
fn record_graph_tab(index: usize, rect: egui::Rect) {
    crate::ui_tests::GRAPH_TABS.with(|t| {
        let mut t = t.borrow_mut();
        t.truncate(index);
        t.push(rect);
    });
}
