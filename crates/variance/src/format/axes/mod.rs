//! Format Axes dialog: frame and size of the graph, each axis (range, scale, ticks,
//! numbering, additional ticks and grid lines), titles and fonts. The dialog works on a copy
//! of the graph: Apply or OK write it (one undo step), Cancel leaves the graph unchanged. A
//! preview shows the graph as it will be.

mod tabs;

use super::record_cancel;
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use tabs::{AxisInfo, axis_tab, frame_tab, titles_tab};
use variance_engine::core::SheetId;
use variance_engine::core::graph::{Axis, GraphSpec, Setting, TextFont, YAxisSide};
use variance_engine::core::style::Color;

/// Tabs of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxesTab {
    /// Size, axes, colors, frame and grids.
    Frame,
    /// X axis.
    X,
    /// Left Y axis.
    Y,
    /// Right Y axis.
    Y2,
    /// Titles and fonts.
    Titles,
}

/// The tabs that act on the graph: a pie or a heat map has a size, colors and texts but no
/// axes, and only XY graphs have a second Y axis.
fn tabs_of(spec: &GraphSpec) -> Vec<(AxesTab, &'static str)> {
    if !spec.kind.has_axes() {
        return vec![(AxesTab::Frame, "Size and Colors"), (AxesTab::Titles, "Text")];
    }
    let mut tabs = vec![
        (AxesTab::Frame, "Frame and Crossing"),
        (AxesTab::X, "X axis"),
        (AxesTab::Y, "Y axis"),
    ];
    if spec.uses(Setting::SecondYAxis) {
        tabs.push((AxesTab::Y2, "Second Y axis"));
    }
    tabs.push((AxesTab::Titles, "Text"));
    tabs
}

/// State of the dialog.
pub struct FormatAxesState {
    /// Target graph sheet being edited.
    graph: SheetId,
    /// Active tab of the Format Axes dialog.
    pub(crate) tab: AxesTab,
    /// Working copy of the graph specification applied on OK / Apply.
    spec: GraphSpec,
    /// Font dialog open on one of the texts.
    font: Option<FontEdit>,
}

impl FormatAxesState {
    /// Dialog of a graph, opened on `tab`.
    pub fn new(app: &App, graph: SheetId, tab: AxesTab) -> Option<Self> {
        let spec = app.session.project.sheet(graph)?.as_graph()?.clone();
        let offered = tabs_of(&spec).iter().any(|(t, _)| *t == tab);
        let tab = if offered { tab } else { AxesTab::Frame };
        Some(Self { graph, tab, spec, font: None })
    }

    /// The same dialog with the Font dialog open on the graph title (screenshots).
    pub fn with_title_font(mut self) -> Self {
        let (font, size) = font_of(&mut self.spec, FontTarget::Title);
        self.font = Some(FontEdit { target: FontTarget::Title, font, size });
        self
    }
}

/// Text whose typeface the Font dialog edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FontTarget {
    /// Title of the graph.
    Title,
    /// Title of an axis (0 = X, 1 = left Y, 2 = right Y).
    AxisTitle(u8),
    /// Numbering of an axis.
    Numbers(u8),
    /// Entries of the legend.
    Legend,
}

/// The Font dialog: typeface and size being chosen for a text.
pub(super) struct FontEdit {
    /// Graph text element whose font is being edited.
    pub(super) target: FontTarget,
    /// Working copy of the selected font family and style.
    pub(super) font: TextFont,
    /// Working font size in points.
    pub(super) size: f32,
}

/// Returns a mutable reference to axis `k` (0 = X, 1 = left Y, 2 = right Y).
pub(super) fn axis_of(spec: &mut GraphSpec, k: u8) -> &mut Axis {
    match k {
        0 => &mut spec.x_axis,
        1 => &mut spec.y_axis,
        _ => &mut spec.y2_axis,
    }
}

/// Typeface and size of a text.
pub(super) fn font_of(spec: &mut GraphSpec, t: FontTarget) -> (TextFont, f32) {
    match t {
        FontTarget::Title => (spec.title_font.clone(), spec.title_size),
        FontTarget::AxisTitle(k) => {
            let a = axis_of(spec, k);
            (a.title_font.clone(), a.title_size)
        }
        FontTarget::Numbers(k) => {
            let a = axis_of(spec, k);
            (a.label_font.clone(), a.font_size)
        }
        FontTarget::Legend => (spec.legend.font.clone(), spec.legend.font_size),
    }
}

/// Writes an updated typeface and size back to `target` in `spec`.
fn set_font(spec: &mut GraphSpec, t: FontTarget, font: TextFont, size: f32) {
    match t {
        FontTarget::Title => {
            spec.title_font = font;
            spec.title_size = size;
        }
        FontTarget::AxisTitle(k) => {
            let a = axis_of(spec, k);
            a.title_font = font;
            a.title_size = size;
        }
        FontTarget::Numbers(k) => {
            let a = axis_of(spec, k);
            a.label_font = font;
            a.font_size = size;
        }
        FontTarget::Legend => {
            spec.legend.font = font;
            spec.legend.font_size = size;
        }
    }
}

/// Renders one framed scrollable selection list inside the Font dialog.
fn font_list(ui: &mut egui::Ui, title: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let p = crate::theme::ui_palette(ui);
    ui.vertical(|ui| {
        ui.label(tr(title));
        egui::Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border_strong))
            .corner_radius(2)
            .inner_margin(egui::Margin::same(4))
            .show(ui, |ui| {
                ui.set_width(width);
                egui::ScrollArea::vertical().id_salt(title).max_height(150.0).show(ui, |ui| {
                    crate::theme::clean_list_style(ui);
                    add(ui);
                });
            });
    });
}

/// Renders the family, style, size lists and OK/Cancel buttons of the Font dialog.
fn font_lists_row(
    ui: &mut egui::Ui,
    fe: &mut FontEdit,
    graph_family: &str,
    ok: &mut bool,
    cancel: &mut bool,
) {
    ui.horizontal_top(|ui| {
        font_list(ui, "Font:", 150.0, |ui| {
            for &f in variance_engine::render::metrics::GRAPH_FONTS {
                let current = fe.font.family.as_deref().unwrap_or(graph_family) == f;
                if ui.selectable_label(current, egui::RichText::new(f).size(14.0)).clicked() {
                    fe.font.family = (f != graph_family).then(|| f.to_string());
                }
            }
        });
        font_list(ui, "Style:", 110.0, |ui| {
            for (label, b, i) in [
                ("Regular", false, false),
                ("Bold", true, false),
                ("Italic", false, true),
                ("Bold italic", true, true),
            ] {
                let mut text = egui::RichText::new(tr(label)).size(14.0);
                if b {
                    text = text.strong();
                }
                if i {
                    text = text.italics();
                }
                if ui.selectable_label(fe.font.bold == b && fe.font.italic == i, text).clicked() {
                    fe.font.bold = b;
                    fe.font.italic = i;
                }
            }
        });
        font_list(ui, "Size:", 70.0, |ui| {
            ui.add(egui::DragValue::new(&mut fe.size).range(4.0..=96.0).speed(0.2));
            for s in [
                8.0f32, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0, 48.0, 72.0,
            ] {
                if ui.selectable_label((fe.size - s).abs() < 0.01, format!("{s}")).clicked() {
                    fe.size = s;
                }
            }
        });
        ui.vertical(|ui| {
            ui.add_space(18.0);
            if ui.add(egui::Button::new("OK").min_size(egui::vec2(80.0, 24.0))).clicked() {
                *ok = true;
            }
            if ui.add(egui::Button::new(tr("Cancel")).min_size(egui::vec2(80.0, 24.0))).clicked() {
                *cancel = true;
            }
        });
    });
}

/// Renders the color effects box and live text sample inside the Font dialog.
fn font_effects_and_preview(
    ui: &mut egui::Ui,
    fe: &mut FontEdit,
    graph_family: &str,
    foreground: Color,
) {
    ui.horizontal_top(|ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(150.0);
            ui.label(egui::RichText::new(tr("Effects")).strong());
            ui.label(tr("Color:"));
            ui.horizontal(|ui| {
                let mut auto = fe.font.color.is_none();
                if ui.checkbox(&mut auto, "Auto").changed() {
                    fe.font.color = if auto { None } else { Some(foreground) };
                }
                let mut c32 = crate::paint::c32(fe.font.color.unwrap_or(foreground));
                ui.add_enabled_ui(!auto, |ui| {
                    if ui.color_edit_button_srgba(&mut c32).changed() {
                        fe.font.color = Some(crate::paint::from_c32(c32));
                    }
                });
            });
        });
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(250.0);
            ui.set_height(70.0);
            ui.label(egui::RichText::new(tr("Preview")).strong());
            let mono = fe.font.family.as_deref().unwrap_or(graph_family).contains("Courier");
            let name = match (mono, fe.font.bold) {
                (false, false) => crate::theme::GRAPH,
                (false, true) => crate::theme::GRAPH_BOLD,
                (true, false) => crate::theme::COURIER,
                (true, true) => crate::theme::COURIER_BOLD,
            };
            let fallback =
                if mono { egui::FontFamily::Monospace } else { egui::FontFamily::Proportional };
            let family = crate::theme::family(ui.ctx(), name, fallback);
            let mut text = egui::RichText::new("AaBbYyZz")
                .font(egui::FontId::new(fe.size.clamp(6.0, 40.0), family))
                .color(crate::paint::c32(fe.font.color.unwrap_or(foreground)));
            if fe.font.italic {
                text = text.italics();
            }
            ui.vertical_centered(|ui| ui.label(text));
        });
    });
}

/// The Font dialog, over the Format Axes dialog.
fn font_window(ctx: &egui::Context, st: &mut FormatAxesState) {
    let foreground = st.spec.foreground;
    let graph_family = st.spec.font_family.clone();
    let Some(fe) = st.font.as_mut() else { return };
    let mut open = true;
    let mut ok = false;
    let mut cancel = false;
    crate::theme::dialog("Font").resizable(false).open(&mut open).show(ctx, |ui| {
        font_lists_row(ui, fe, &graph_family, &mut ok, &mut cancel);
        ui.add_space(6.0);
        font_effects_and_preview(ui, fe, &graph_family, foreground);
    });
    if ok {
        let (target, font, size) = (fe.target, fe.font.clone(), fe.size);
        set_font(&mut st.spec, target, font, size);
        st.font = None;
    } else if cancel || !open {
        st.font = None;
    }
}

/// Copies what the dialog edits into the graph (the rest of the graph may have changed
/// meanwhile: a legend moved, an object added).
fn merge(dst: &mut GraphSpec, src: &GraphSpec) {
    dst.x_axis = src.x_axis.clone();
    dst.y_axis = src.y_axis.clone();
    dst.y2_axis = src.y2_axis.clone();
    dst.frame = src.frame;
    dst.x_axis_at = src.x_axis_at;
    dst.y_axis_at = src.y_axis_at;
    dst.grid_style = src.grid_style;
    dst.axis_width = src.axis_width;
    dst.foreground = src.foreground;
    dst.background = src.background;
    dst.plot_background = src.plot_background;
    dst.width = src.width;
    dst.height = src.height;
    dst.show_title = src.show_title;
    dst.title = src.title.clone();
    dst.title_size = src.title_size;
    dst.title_offset = src.title_offset;
    dst.font_family = src.font_family.clone();
    dst.legend.font_size = src.legend.font_size;
    dst.title_font = src.title_font.clone();
    dst.legend.font = src.legend.font.clone();
}

/// Renders the X-axis tab, including date/time formatting and horizontal-graph notices.
fn x_axis_tab(ui: &mut egui::Ui, app: &App, st: &mut FormatAxesState, shown: Option<(f64, f64)>) {
    let categorical = st.spec.kind.is_categorical();
    let horizontal = st.spec.orientation == variance_engine::core::graph::Orientation::Horizontal;
    // X values that are dates or elapsed times: how the axis writes them.
    let times = app
        .session
        .project
        .table(st.spec.source, st.spec.source_output)
        .filter(|t| t.kind.has_x())
        .is_some_and(|t| {
            matches!(
                t.x_format,
                variance_engine::core::table::XFormat::Dates
                    | variance_engine::core::table::XFormat::ElapsedTime
            )
        });
    if times {
        use variance_engine::core::graph::TimeLabels;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr("Dates and times:")).strong());
            let a = &mut st.spec.x_axis;
            crate::theme::combo_box("fa_times")
                .width(300.0)
                .selected_text(tr(a.time_labels.label()))
                .show_ui(ui, |ui| {
                    for t in TimeLabels::ALL {
                        ui.selectable_value(&mut a.time_labels, t, tr(t.label()));
                    }
                });
        });
        ui.add_space(4.0);
    }
    if categorical && horizontal {
        ui.label(
            egui::RichText::new(
                tr("Horizontal graph: this tab formats the axis of the categories (vertical). The scale of the values (horizontal axis) is set in the Left Y axis tab."),
            )
            .weak(),
        );
        ui.add_space(4.0);
    }
    // The numeric options of a category axis would have no effect.
    let info = AxisInfo { letter: "X", numeric: !categorical, left: true, shown };
    axis_tab(ui, &mut st.spec.x_axis, info);
}

/// Renders the second (right) Y-axis tab when at least one data set is plotted on it.
fn y2_axis_tab(ui: &mut egui::Ui, st: &mut FormatAxesState, shown: Option<(f64, f64)>) {
    let used = st.spec.datasets.iter().any(|d| d.format.axis == YAxisSide::Right);
    if used {
        ui.checkbox(&mut st.spec.y2_axis.visible, tr("Show the right Y axis"));
        let info = AxisInfo { letter: "Y", numeric: true, left: false, shown };
        axis_tab(ui, &mut st.spec.y2_axis, info);
    } else {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(tr("No data set is plotted on the right Y axis."));
            ui.label(
                egui::RichText::new(tr(
                    "Right-click a data set of the graph › Plot on Second Y Axis.",
                ))
                .weak(),
            );
        });
    }
}

/// Renders the active tab body of the Format Axes dialog.
fn show_tab_body(ui: &mut egui::Ui, app: &mut App, st: &mut FormatAxesState) {
    // Ranges the axes show now: choosing segments keeps what the graph shows.
    let [shown_x, shown_y, shown_y2] =
        variance_engine::render::graph::shown_ranges(&app.session.project, &st.spec);
    egui::ScrollArea::vertical()
        .max_height(470.0)
        .min_scrolled_height(470.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_min_width(640.0);
            match st.tab {
                AxesTab::Frame => frame_tab(ui, app, st),
                AxesTab::X => x_axis_tab(ui, app, st, shown_x),
                AxesTab::Y => {
                    let info = AxisInfo { letter: "Y", numeric: true, left: true, shown: shown_y };
                    axis_tab(ui, &mut st.spec.y_axis, info);
                }
                AxesTab::Y2 => y2_axis_tab(ui, st, shown_y2),
                AxesTab::Titles => titles_tab(ui, app, st),
            }
        });
}

/// Shows the dialog; returns `false` once closed.
pub fn show(ctx: &egui::Context, app: &mut App, st: &mut FormatAxesState) -> bool {
    let mut open = true;
    let mut close = false;
    let mut apply = false;
    let name = app.session.project.sheet(st.graph).map_or_else(String::new, |s| s.name.clone());
    if app.session.project.sheet(st.graph).and_then(|s| s.as_graph()).is_none() {
        return false;
    }
    let title = if st.spec.kind.has_axes() { "Format Axes" } else { "Size and Text" };
    crate::theme::dialog(format!("{title} - {name}"))
        .resizable(false)
        .default_width(680.0)
        .open(&mut open)
        .show(ctx, |ui| {
            let tabs = tabs_of(&st.spec);
            crate::theme::tab_bar(ui, &mut st.tab, &tabs);
            ui.add_space(6.0);
            show_tab_body(ui, app, st);
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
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
    font_window(ctx, st);
    if apply {
        let spec = st.spec.clone();
        match app.session.edit_graph(st.graph, "Format axes", |g| merge(g, &spec)) {
            Ok(()) => {
                // The copy follows the graph (other changes made meanwhile are kept).
                if let Some(g) = app.session.project.sheet(st.graph).and_then(|s| s.as_graph()) {
                    st.spec = g.clone();
                }
            }
            Err(e) => {
                app.status(e.to_string());
                close = false;
            }
        }
    }
    open && !close
}
