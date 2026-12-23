//! Format Graph dialog: appearance of each data set (or of all of them at once) and of the
//! curves fitted by analyses, data sets on the graph (add, remove, order, nudge) and graph
//! settings. Like Format Axes, it works on a copy of the graph applied by Apply or OK (one
//! undo step each); Cancel leaves the graph as it was.

mod appearance;
pub(crate) mod own;
mod tabs;

use super::record_cancel;
use crate::app::App;
use crate::i18n::tr;
use appearance::appearance;
use eframe::egui;
use tabs::{annotations_tab, datasets_tab, settings_tab};
use variance_engine::core::SheetId;
use variance_engine::core::graph::{
    Center, DataSetFormat, ErrorKind, GraphKind, GraphSpec, PlottedCurve, Setting,
};
use variance_engine::core::results::Curve;
use variance_engine::core::style::{ColorScheme, find_scheme};

/// Tabs of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphTab {
    /// Symbols, bars, error bars, lines of the data sets.
    Appearance,
    /// Which data sets, in which order.
    DataSets,
    /// Settings of the whole graph.
    Settings,
    /// Labels on bars, annotations from analyses.
    Annotations,
}

/// State of the dialog.
pub struct FormatGraphState {
    /// Target graph sheet being edited.
    graph: SheetId,
    /// Active tab of the Format Graph dialog.
    pub(crate) tab: GraphTab,
    /// Working copy of the graph specification applied on OK / Apply.
    pub(crate) spec: GraphSpec,
    /// Data set shown in the Appearance tab (index in the graph's list).
    pub(crate) current: usize,
    /// Fitted curve shown in the Appearance tab instead of a data set (index in the graph's
    /// list of curves).
    pub(crate) curve: Option<usize>,
    /// Changes apply to every data set.
    pub(crate) global: bool,
}

impl FormatGraphState {
    /// Dialog of a graph, on `tab`, showing data set `current` first.
    pub fn new(app: &App, graph: SheetId, tab: GraphTab, current: usize) -> Option<Self> {
        let spec = app.session.project.sheet(graph)?.as_graph()?.clone();
        let current = current.min(spec.datasets.len().saturating_sub(1));
        Some(Self { graph, tab, spec, current, curve: None, global: false })
    }

    /// The same dialog showing fitted curve `curve` first.
    pub fn with_curve(mut self, curve: usize) -> Self {
        if curve < self.spec.curves.len() {
            self.curve = Some(curve);
            self.tab = GraphTab::Appearance;
        }
        self
    }
}

/// Name of a plotted data set (prefixing its source sheet when drawn from another table).
pub(super) fn set_name(app: &App, spec: &GraphSpec, i: usize) -> String {
    let pd = spec.datasets.get(i);
    let d = pd.map_or(i, |p| p.dataset);
    let (src, out) = pd
        .and_then(|p| p.source.map(|s| (s, p.source_output)))
        .unwrap_or((spec.source, spec.source_output));
    let base = app.session.project.table(src, out).and_then(|t| t.datasets.get(d)).map_or_else(
        || crate::i18n::tr_args("Data set {}", &[&(d + 1)]),
        |ds| {
            let letter = variance_engine::core::table::letter(d);
            if ds.title.is_empty() {
                crate::i18n::tr_args("Data set-{}", &[&letter])
            } else {
                format!("{letter}: {}", ds.title)
            }
        },
    );
    if pd.and_then(|p| p.source).is_some_and(|s| s != spec.source)
        && let Some(sheet) = app.session.project.sheet(src)
    {
        format!("{} · {base}", sheet.name)
    } else {
        base
    }
}

/// The palette of the graph: one of the project, or a built-in one.
pub(crate) fn palette_of(app: &App, spec: &GraphSpec) -> ColorScheme {
    find_scheme(&app.session.project.color_schemes, &spec.color_scheme)
}

/// The curve of the results that a plotted curve shows.
pub(super) fn book_curve<'a>(app: &'a App, c: &PlottedCurve) -> Option<&'a Curve> {
    app.session
        .project
        .sheet(c.results)
        .and_then(|s| s.as_results())
        .and_then(|r| r.book.as_ref())
        .and_then(|b| b.curves.get(c.curve))
}

/// Name of a fitted curve: its own name and the analysis it comes from.
pub(super) fn curve_name(app: &App, spec: &GraphSpec, i: usize) -> String {
    let Some(c) = spec.curves.get(i) else {
        return crate::i18n::tr_args("Curve {}", &[&(i + 1)]);
    };
    let analysis =
        app.session.project.sheet(c.results).map_or_else(|| "?".to_string(), |s| s.name.clone());
    match book_curve(app, c).map(|cv| cv.name.clone()).filter(|n| !n.is_empty()) {
        Some(n) => crate::i18n::tr_args("Curve: {} ({})", &[&n, &analysis]),
        None => crate::i18n::tr_args("Curve {} ({})", &[&(c.curve + 1), &analysis]),
    }
}

/// Fitted curves of data set `i` of the graph.
pub(super) fn curves_of(app: &App, spec: &GraphSpec, i: usize) -> Vec<usize> {
    let Some(d) = spec.datasets.get(i).map(|d| d.dataset) else { return Vec::new() };
    (0..spec.curves.len())
        .filter(|&k| book_curve(app, &spec.curves[k]).is_some_and(|cv| cv.dataset == Some(d)))
        .collect()
}

/// The tabs that act on the graph: a pie has no plotted data sets to order, and only bars and
/// the graphs of analyses have annotations.
fn tabs_of(spec: &GraphSpec) -> Vec<(GraphTab, &'static str)> {
    let mut tabs = vec![(GraphTab::Appearance, "Appearance")];
    if spec.uses(Setting::DataSets) {
        tabs.push((GraphTab::DataSets, "Plotted Data Sets"));
    }
    if spec.uses(Setting::Legend) || !own::offers_palette(spec.kind) {
        tabs.push((GraphTab::Settings, "Graph Settings"));
    }
    if spec.uses(Setting::BarLabels) || annotated(spec) {
        tabs.push((GraphTab::Annotations, "Annotations"));
    }
    tabs
}

/// Whether the graph has annotations from analyses: brackets, letters or number at risk.
pub(super) fn annotated(spec: &GraphSpec) -> bool {
    spec.pairwise.is_some() || spec.letters.is_some() || spec.risk_table.is_some()
}

/// Copies to `targets` every setting that differs between `before` and `after` (Global).
pub(super) fn propagate(
    before: &DataSetFormat,
    after: &DataSetFormat,
    targets: &mut [&mut DataSetFormat],
) {
    macro_rules! field {
        ($($f:tt)+) => {
            if before.$($f)+ != after.$($f)+ {
                for t in targets.iter_mut() {
                    t.$($f)+ = after.$($f)+.clone();
                }
            }
        };
    }
    field!(color);
    field!(symbol);
    field!(symbol_size);
    field!(symbol_filled);
    field!(show_symbols);
    field!(symbol_border);
    field!(symbol_border_width);
    field!(line.show);
    field!(line.width);
    field!(line.dash);
    field!(line.color);
    field!(line.shape);
    field!(line.start_at_origin);
    field!(line.gap_at_symbols);
    field!(droplines);
    field!(area);
    field!(fill);
    field!(pattern);
    field!(border_width);
    field!(error_bars.show);
    field!(error_bars.style);
    field!(error_bars.direction);
    field!(error_bars.width);
    field!(error_bars.color);
    field!(axis);
    field!(label_points);
}

/// "Plot:" choice of the center and, on the graphs that have them, of the error bars.
pub fn plot_choice(ui: &mut egui::Ui, kind: GraphKind, center: &mut Center, error: &mut ErrorKind) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Plot:")).strong());
        crate::theme::combo_box("plot_center")
            .selected_text(tr(match center {
                Center::Mean => "Mean",
                Center::Median => "Median",
                Center::GeometricMean => "Geometric mean",
            }))
            .show_ui(ui, |ui| {
                ui.selectable_value(center, Center::Mean, tr("Mean"));
                ui.selectable_value(center, Center::Median, tr("Median"));
                ui.selectable_value(center, Center::GeometricMean, tr("Geometric mean"));
            });
        if !kind.draws(Setting::ErrorKind) {
            return;
        }
        ui.label(tr("with"));
        crate::theme::combo_box("plot_error").selected_text(tr(error_label(*error))).show_ui(
            ui,
            |ui| {
                for e in ErrorKind::ALL {
                    ui.selectable_value(error, e, tr(error_label(e)));
                }
            },
        );
    });
}

/// Human-readable label for an error bar summary statistic.
fn error_label(e: ErrorKind) -> &'static str {
    match e {
        ErrorKind::Sd => "SD",
        ErrorKind::Sem => "SEM",
        ErrorKind::Ci95 => "95% CI",
        ErrorKind::Range => "Range",
        ErrorKind::Iqr => "Interquartile range",
        ErrorKind::None => "No error bar",
    }
}

/// Writes the dialog's working copy back to the graph while keeping concurrent layout edits.
fn commit_spec(app: &mut App, st: &mut FormatGraphState) -> bool {
    let spec = st.spec.clone();
    match app.session.edit_graph(st.graph, "Format graph", |g| {
        // What the dialog edits; the objects and annotations of the graph stay as they are.
        let annotations = std::mem::take(&mut g.annotations);
        let (legend_offset, title_offset) = (g.legend.offset, g.title_offset);
        *g = spec;
        g.annotations = annotations;
        g.legend.offset = legend_offset;
        g.title_offset = title_offset;
    }) {
        Ok(()) => {
            if let Some(g) = app.session.project.sheet(st.graph).and_then(|s| s.as_graph()) {
                st.spec = g.clone();
            }
            true
        }
        Err(e) => {
            app.status(e.to_string());
            false
        }
    }
}

/// Shows the dialog; returns `false` once closed.
pub fn show(ctx: &egui::Context, app: &mut App, st: &mut FormatGraphState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut apply = false;
    let mut change_type = false;
    let Some(name) = app
        .session
        .project
        .sheet(st.graph)
        .filter(|s| s.as_graph().is_some())
        .map(|s| s.name.clone())
    else {
        return false;
    };
    crate::theme::dialog(format!("Format Graph - {name}"))
        .resizable(false)
        .default_width(600.0)
        .open(&mut open)
        .show(ctx, |ui| {
            let tabs = tabs_of(&st.spec);
            if tabs.iter().all(|(t, _)| *t != st.tab) {
                st.tab = GraphTab::Appearance;
            }
            crate::theme::tab_bar(ui, &mut st.tab, &tabs);
            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .max_height(500.0)
                .min_scrolled_height(500.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_min_width(570.0);
                    ui.set_min_height(500.0);
                    match st.tab {
                        GraphTab::Appearance => appearance(ui, app, st),
                        GraphTab::DataSets => datasets_tab(ui, app, st),
                        GraphTab::Settings => settings_tab(ui, app, st),
                        GraphTab::Annotations => annotations_tab(ui, app, st),
                    }
                });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if crate::theme::secondary_button(ui, "Graph Type…").clicked() {
                    change_type = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::primary_button(ui, "OK").clicked() {
                        apply = true;
                        close = true;
                    }
                    if crate::theme::secondary_button(ui, "Apply").clicked() {
                        apply = true;
                    }
                    let cancel = crate::theme::secondary_button(ui, "Cancel");
                    record_cancel(cancel.rect);
                    if cancel.clicked() {
                        close = true;
                    }
                });
            });
        });
    if (apply || change_type) && !commit_spec(app, st) {
        close = false;
    }
    if change_type {
        app.cmd(crate::commands::Cmd::ChangeGraphTypeDialog);
        return false;
    }
    open && !close
}
