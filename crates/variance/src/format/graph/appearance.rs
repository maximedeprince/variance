//! Appearance tab of the Format Graph dialog: symbol, bar, dropline, error-bar, line, area,
//! and fitted-curve formatting controls. It shows those that the type of graph draws
//! ([`GraphSpec::uses`]), or the settings of its own that the graph has.

use super::{
    FormatGraphState, book_curve, curve_name, curves_of, own, palette_of, plot_choice, propagate,
    set_name,
};
use crate::app::App;
use crate::format::{auto_color, dash_combo, section};
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::graph::{
    AreaPosition, DataSetFormat, ErrorBarStyle, ErrorDirection, GraphKind, GraphSpec, LineShape,
    Setting, YAxisSide,
};
use variance_engine::core::style::{Color, FillPattern, SymbolShape};

/// Paints a symbol as the graphs draw it.
fn paint_symbol(
    painter: &egui::Painter,
    center: egui::Pos2,
    shape: SymbolShape,
    filled: bool,
    color: Color,
    size: f32,
) {
    use variance_engine::render::{DisplayList, Tag, kinds};
    let mut dl = DisplayList::default();
    kinds::symbol(&mut dl, shape, size, size, size, color, filled, Tag::None);
    crate::paint::paint(painter, &dl, center - egui::vec2(size, size), 1.0, &[]);
}

/// Symbol picker: a button showing the symbol, opening the palette of every shape, filled
/// and open (`filled` is `None` on the graphs that draw open symbols only).
fn symbol_picker(
    ui: &mut egui::Ui,
    shape: &mut SymbolShape,
    filled: Option<&mut bool>,
    color: Color,
) {
    let mut fill_chosen = filled.as_deref().copied().unwrap_or(false);
    let fills: &[bool] = if filled.is_some() { &[true, false] } else { &[false] };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(64.0, 24.0), egui::Sense::click());
    let visuals = ui.style().interact(&resp);
    ui.painter().rect(rect, 2.0, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
    paint_symbol(
        ui.painter(),
        rect.left_center() + egui::vec2(18.0, 0.0),
        *shape,
        fill_chosen,
        color,
        10.0,
    );
    let chev_rect = egui::Rect::from_center_size(
        rect.right_center() - egui::vec2(12.0, 0.0),
        egui::vec2(14.0, 14.0),
    );
    crate::theme::combo_chevron(ui, chev_rect, visuals, false);
    let state = tr(if fill_chosen { "filled" } else { "open" });
    let resp = resp.on_hover_text(crate::i18n::tr_args(
        "{} ({}): click to choose",
        &[&tr(shape.label()), &state],
    ));
    let accent = crate::theme::ui_palette(ui).accent;
    egui::Popup::menu(&resp).show(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        for &fill in fills {
            ui.horizontal(|ui| {
                for s in SymbolShape::ALL {
                    // Symbols made of lines are the same filled or open.
                    let lines =
                        matches!(s, SymbolShape::Plus | SymbolShape::Cross | SymbolShape::Dash);
                    if s == SymbolShape::None || (!fill && lines && fills.len() > 1) {
                        continue;
                    }
                    let (r, cell) =
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                    let chosen = *shape == s && (fill_chosen == fill || lines);
                    if chosen || cell.hovered() {
                        let a = if chosen { 70 } else { 35 };
                        ui.painter().rect_filled(r, 3.0, accent.gamma_multiply(a as f32 / 255.0));
                    }
                    paint_symbol(ui.painter(), r.center(), s, fill, Color::BLACK, 11.0);
                    let fstate = tr(if fill { "filled" } else { "open" });
                    let label = format!("{} ({fstate})", tr(s.label()));
                    if cell.on_hover_text(label).clicked() {
                        *shape = s;
                        fill_chosen = fill;
                    }
                }
            });
        }
    });
    if let Some(filled) = filled {
        *filled = fill_chosen;
    }
}

/// Shows data set `entry` (or, past the data sets, a fitted curve) in the Appearance tab.
fn select_entry(st: &mut FormatGraphState, entry: usize) {
    let n = st.spec.datasets.len();
    if entry < n {
        st.current = entry;
        st.curve = None;
    } else if entry - n < st.spec.curves.len() {
        st.curve = Some(entry - n);
    }
    st.global = false;
}

/// Renders the Appearance tab: the settings that the graph has of its own, or the format of the
/// selected data set (or fitted curve).
pub(super) fn appearance(ui: &mut egui::Ui, app: &mut App, st: &mut FormatGraphState) {
    let scheme = palette_of(app, &st.spec);
    let kind = st.spec.kind;
    if own::has_own_settings(kind) {
        section(ui, kind.label());
        if let Some(t) = app.session.project.table(st.spec.source, st.spec.source_output) {
            own::own_settings(ui, t, &scheme, &mut st.spec, true);
        }
        return;
    }
    let n = st.spec.datasets.len();
    let m = if st.spec.uses(Setting::FittedCurves) { st.spec.curves.len() } else { 0 };
    if n + m == 0 {
        ui.label(tr("This graph shows no data set: add some in the Plotted Data Sets tab."));
        return;
    }
    if st.curve.is_some_and(|c| c >= m) || (n == 0 && st.curve.is_none()) {
        st.curve = (m > 0).then_some(0);
    }
    st.current = st.current.min(n.saturating_sub(1));
    dataset_selector_row(ui, app, st, n, m);
    if let Some(c) = st.curve {
        curve_appearance(ui, app, st, c);
        return;
    }
    let fitted = if m > 0 { curves_of(app, &st.spec, st.current) } else { Vec::new() };
    let auto = scheme.color(st.current);
    let mut before = st.spec.datasets[st.current].format.clone();
    // A "points only" graph draws no connecting line, whatever its data sets say.
    if kind == GraphKind::XyPoints {
        before.line.show = false;
    }
    let mut f = before.clone();
    let shown_color = f.color.unwrap_or(auto);
    style_and_color_section(ui, st, &mut f, auto);
    // The sections below show what this graph draws, as it stands.
    let spec = st.spec.clone();
    symbols_section(ui, &spec, &mut f, shown_color);
    fill_and_border_section(ui, &spec, &mut f, shown_color);
    if spec.uses(Setting::DropLines) {
        droplines_section(ui, &mut f, shown_color);
    }
    if spec.uses(Setting::ErrorBars) {
        let auto = if kind.has_black_error_bars() { Color::BLACK } else { shown_color };
        error_bars_section(ui, &spec, &mut f, auto);
    }
    let jump = connecting_line_section(ui, &spec, &mut f, shown_color, &fitted);
    area_fill_section(ui, &spec, &mut f, shown_color);
    additional_options_section(ui, st, &mut f);
    commit_format_edit(st, kind, &before, f);
    if let Some(c) = jump {
        st.curve = Some(c);
    }
}

/// Top selector row choosing a data set, fitted curve, previous/next navigation, or Global mode.
fn dataset_selector_row(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut FormatGraphState,
    n: usize,
    m: usize,
) {
    let entry = st.curve.map_or(st.current, |c| n + c);
    let mut pick: Option<usize> = None;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Data set:")).strong());
        let label = match st.curve {
            Some(c) => curve_name(app, &st.spec, c),
            None if st.global => tr("All data sets (Global)").into_owned(),
            None => set_name(app, &st.spec, st.current),
        };
        crate::theme::combo_box("fg_set").width(300.0).selected_text(label).show_ui(ui, |ui| {
            for i in 0..n {
                let on = !st.global && st.curve.is_none() && st.current == i;
                if ui.selectable_label(on, set_name(app, &st.spec, i)).clicked() {
                    pick = Some(i);
                }
            }
            if m > 0 {
                ui.separator();
                ui.label(egui::RichText::new(tr("Fitted curves")).weak());
                for c in 0..m {
                    let on = st.curve == Some(c);
                    if ui.selectable_label(on, curve_name(app, &st.spec, c)).clicked() {
                        pick = Some(n + c);
                    }
                }
            }
        });
        if ui.add_enabled(entry > 0, egui::Button::new("<")).on_hover_text(tr("Previous")).clicked()
        {
            pick = Some(entry - 1);
        }
        if ui
            .add_enabled(entry + 1 < n + m, egui::Button::new(">"))
            .on_hover_text(tr("Next"))
            .clicked()
        {
            pick = Some(entry + 1);
        }
        ui.add_enabled_ui(st.curve.is_none(), |ui| {
            ui.checkbox(&mut st.global, "Global")
                .on_hover_text(tr("Change all the data sets at once"));
        });
    });
    if let Some(e) = pick {
        select_entry(st, e);
    }
}

/// Style summary (or center/error chooser) and primary data set color.
fn style_and_color_section(
    ui: &mut egui::Ui,
    st: &mut FormatGraphState,
    f: &mut DataSetFormat,
    auto: Color,
) {
    let kind = st.spec.kind;
    section(ui, "Style");
    if st.spec.uses(Setting::Center) {
        plot_choice(ui, kind, &mut st.spec.center, &mut st.spec.error_kind);
    } else {
        ui.label(egui::RichText::new(tr(kind.label()).as_ref()).weak());
    }
    if !st.spec.uses(Setting::Color) {
        return;
    }
    egui::Grid::new("fg_color").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Color:"));
        auto_color(ui, &mut f.color, auto);
        ui.end_row();
    });
}

/// Symbol visibility, shape picker, size, border, and fill toggle.
fn symbols_section(ui: &mut egui::Ui, spec: &GraphSpec, f: &mut DataSetFormat, shown: Color) {
    let (hide, shape, size, fill) = (
        spec.uses(Setting::HideSymbols),
        spec.uses(Setting::SymbolShape),
        spec.uses(Setting::SymbolSize),
        spec.uses(Setting::SymbolFill),
    );
    if !(hide || shape || size) {
        return;
    }
    section(ui, "Symbols");
    if hide {
        ui.checkbox(&mut f.show_symbols, tr("Show symbols"));
    }
    ui.add_enabled_ui(f.show_symbols || !hide, |ui| {
        egui::Grid::new("fg_sym").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            if shape {
                ui.label(tr("Shape:"));
                // The values over grouped bars are open black symbols.
                let color = if fill { shown } else { Color::BLACK };
                symbol_picker(ui, &mut f.symbol, fill.then_some(&mut f.symbol_filled), color);
            }
            if size {
                ui.label(tr("Size:"));
                ui.add(
                    egui::DragValue::new(&mut f.symbol_size)
                        .range(0.0..=30.0)
                        .speed(0.2)
                        .suffix(" pt"),
                );
            }
            ui.end_row();
            if fill {
                ui.label(tr("Border color:"));
                auto_color(ui, &mut f.symbol_border, shown);
                ui.label(tr("Border thickness:"));
                ui.add(
                    egui::DragValue::new(&mut f.symbol_border_width)
                        .range(0.0..=6.0)
                        .speed(0.05)
                        .suffix(" pt"),
                );
                ui.end_row();
                ui.label(tr("Fill:"));
                ui.checkbox(&mut f.symbol_filled, tr("Filled symbols"));
                ui.end_row();
            }
        });
    });
}

/// Fill, pattern and border of bars, boxes and violins, and thickness of the graphs made of
/// single lines (spikes, low-high lines).
fn fill_and_border_section(
    ui: &mut egui::Ui,
    spec: &GraphSpec,
    f: &mut DataSetFormat,
    auto: Color,
) {
    // The fill of an area graph is under "Area fill".
    let fill = spec.uses(Setting::Fill) && spec.kind != GraphKind::XyArea;
    let (pattern, border) = (spec.uses(Setting::Pattern), spec.uses(Setting::Border));
    if fill || pattern || border {
        section(ui, "Fill and border");
        egui::Grid::new("fg_bars").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            if fill {
                ui.label(tr("Fill color:"));
                auto_color(ui, &mut f.fill, auto);
            }
            if pattern {
                ui.label(tr("Pattern:"));
                crate::theme::combo_box("fg_pattern").selected_text(tr(f.pattern.label())).show_ui(
                    ui,
                    |ui| {
                        for p in FillPattern::ALL {
                            ui.selectable_value(&mut f.pattern, p, tr(p.label()));
                        }
                    },
                );
            }
            ui.end_row();
            if border {
                ui.label(tr("Border thickness:"));
                ui.add(
                    egui::DragValue::new(&mut f.border_width)
                        .range(0.0..=6.0)
                        .speed(0.05)
                        .suffix(" pt"),
                );
                ui.end_row();
            }
        });
    }
    if spec.uses(Setting::LineWidth) && !spec.uses(Setting::LineDash) {
        // These graphs are drawn with the thickness of the line of the data set.
        section(ui, if spec.kind == GraphKind::XySpikes { "Spikes" } else { "Line" });
        ui.horizontal(|ui| {
            ui.label(tr("Thickness:"));
            ui.add(
                egui::DragValue::new(&mut f.line.width).range(0.25..=20.0).speed(0.1).suffix(" pt"),
            );
        });
    }
}

/// Drop-line / spike baseline controls for XY graphs.
fn droplines_section(ui: &mut egui::Ui, f: &mut DataSetFormat, shown_color: Color) {
    section(ui, "Bars, spikes and droplines");
    ui.checkbox(&mut f.droplines.show, tr("Show bars, spikes or drop lines")).on_hover_text(tr(
        "A line from each point down (or up) to a baseline; wide ones look like bars",
    ));
    ui.add_enabled_ui(f.droplines.show, |ui| {
        egui::Grid::new("fg_drop").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Color:"));
            auto_color(ui, &mut f.droplines.color, shown_color);
            ui.label(tr("Width:"));
            ui.add(
                egui::DragValue::new(&mut f.droplines.width)
                    .range(0.25..=40.0)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label(tr("Pattern:"));
            dash_combo(ui, "fg_drop_dash", &mut f.droplines.dash);
            ui.label(tr("Begin at Y ="));
            ui.add(egui::DragValue::new(&mut f.droplines.baseline).speed(0.1));
            ui.end_row();
        });
    });
}

/// Error-bar visibility, color, direction, style, and line thickness controls.
fn error_bars_section(ui: &mut egui::Ui, spec: &GraphSpec, f: &mut DataSetFormat, auto: Color) {
    section(ui, "Error bars");
    ui.checkbox(&mut f.error_bars.show, tr("Show error bars"));
    ui.add_enabled_ui(f.error_bars.show, |ui| {
        egui::Grid::new("fg_err").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Color:"));
            auto_color(ui, &mut f.error_bars.color, auto);
            ui.label(tr("Direction:"));
            crate::theme::combo_box("fg_edir")
                .selected_text(tr(f.error_bars.direction.label()))
                .show_ui(ui, |ui| {
                    for d in ErrorDirection::ALL {
                        ui.selectable_value(&mut f.error_bars.direction, d, tr(d.label()));
                    }
                });
            ui.end_row();
            ui.label(tr("Style:"));
            crate::theme::combo_box("fg_estyle")
                .selected_text(tr(f.error_bars.style.label()))
                .show_ui(ui, |ui| {
                    for s in ErrorBarStyle::ALL {
                        if s != ErrorBarStyle::Band || spec.uses(Setting::ErrorBand) {
                            ui.selectable_value(&mut f.error_bars.style, s, tr(s.label()));
                        }
                    }
                });
            ui.label(tr("Thickness:"));
            ui.add(
                egui::DragValue::new(&mut f.error_bars.width)
                    .range(0.25..=6.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
        });
    });
}

/// Line of the data set: the one that joins the points, or the survival curve itself. Returns
/// a curve index when the user jumps to format a fitted curve.
fn connecting_line_section(
    ui: &mut egui::Ui,
    spec: &GraphSpec,
    f: &mut DataSetFormat,
    auto: Color,
    fitted: &[usize],
) -> Option<usize> {
    // The points of a graph of points only can be connected: it becomes one of points and
    // lines (see `commit_format_edit`).
    let mut lined = spec.clone();
    if lined.kind == GraphKind::XyPoints {
        lined.kind = GraphKind::XyPointsLines;
    }
    let (connects, dash) = (lined.uses(Setting::Line), lined.uses(Setting::LineDash));
    if !dash && fitted.is_empty() {
        return None;
    }
    section(ui, if dash && !connects { "Curve" } else { "Connecting line or curve" });
    if connects {
        ui.checkbox(&mut f.line.show, tr("Connect the points"));
    }
    if dash {
        ui.add_enabled_ui(f.line.show || !connects, |ui| {
            line_format_grid(ui, &lined, f, auto);
            if lined.uses(Setting::LineEnds) {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut f.line.start_at_origin, tr("Line starts at the origin"));
                    ui.checkbox(&mut f.line.gap_at_symbols, tr("Break lines around symbols"));
                });
            }
        });
    }
    let mut jump = None;
    if !fitted.is_empty() {
        // The fitted curve is not the connecting line: it has its own format.
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(tr(
                    "This data set also has a fitted curve, formatted on its own:",
                ))
                .weak(),
            );
            if ui.link(tr("Format the fitted curve")).clicked() {
                jump = Some(fitted[0]);
            }
        });
    }
    jump
}

/// Color, thickness, pattern and shape of the line of a data set.
fn line_format_grid(ui: &mut egui::Ui, spec: &GraphSpec, f: &mut DataSetFormat, auto: Color) {
    egui::Grid::new("fg_line").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
        if spec.uses(Setting::Line) {
            ui.label(tr("Color:"));
            auto_color(ui, &mut f.line.color, auto);
        }
        ui.label(tr("Thickness:"));
        // A survival curve is never thinner than 1.5 pt.
        let thinnest = if spec.kind.is_survival() { 1.5 } else { 0.25 };
        let mut width = f.line.width.max(thinnest);
        let thickness = egui::DragValue::new(&mut width).range(thinnest..=10.0).speed(0.05);
        if ui.add(thickness.suffix(" pt")).changed() {
            f.line.width = width;
        }
        if spec.uses(Setting::Line) {
            ui.end_row();
        }
        ui.label(tr("Pattern:"));
        dash_combo(ui, "fg_dash", &mut f.line.dash);
        if spec.uses(Setting::LineShape) {
            ui.label(tr("Style:"));
            crate::theme::combo_box("fg_lshape").selected_text(tr(f.line.shape.label())).show_ui(
                ui,
                |ui| {
                    for sh in LineShape::ALL {
                        ui.selectable_value(&mut f.line.shape, sh, tr(sh.label()));
                    }
                },
            );
        }
        ui.end_row();
    });
}

/// Area fill options for XY graphs.
fn area_fill_section(
    ui: &mut egui::Ui,
    spec: &GraphSpec,
    f: &mut DataSetFormat,
    shown_color: Color,
) {
    let area = spec.kind == GraphKind::XyArea;
    if !area && !spec.uses(Setting::AreaFill) {
        return;
    }
    section(ui, "Area fill");
    if area {
        egui::Grid::new("fg_area").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Fill color:"));
            auto_color(ui, &mut f.fill, shown_color);
            ui.end_row();
        });
    } else {
        ui.checkbox(&mut f.area.show, tr("Fill the area below the line"));
        ui.add_enabled_ui(f.area.show, |ui| {
            egui::Grid::new("fg_area").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Fill color:"));
                auto_color(ui, &mut f.area.color, shown_color.with_alpha(70));
                ui.label(tr("Position:"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut f.area.position, AreaPosition::Below, tr("Below"));
                    ui.radio_value(&mut f.area.position, AreaPosition::Above, tr("Above"));
                });
                ui.end_row();
            });
        });
    }
}

/// Y-axis assignment, point labels, and per-data-set legend visibility/text.
fn additional_options_section(ui: &mut egui::Ui, st: &mut FormatGraphState, f: &mut DataSetFormat) {
    let (right_axis, labels, legend, entry) = (
        st.spec.uses(Setting::SecondYAxis),
        st.spec.uses(Setting::PointLabels),
        st.spec.uses(Setting::Legend),
        st.spec.uses(Setting::LegendEntry),
    );
    if !(right_axis || labels || legend) {
        return;
    }
    section(ui, "Additional options");
    egui::Grid::new("fg_more").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        if right_axis {
            ui.label(tr("Plot data on:"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut f.axis, YAxisSide::Left, tr("Y axis"));
                ui.radio_value(&mut f.axis, YAxisSide::Right, tr("Second Y axis"));
            });
            ui.end_row();
        }
        if labels {
            ui.label(tr("Labels:"));
            ui.checkbox(&mut f.label_points, tr("Show the row label next to each point"));
            ui.end_row();
        }
        if legend {
            ui.label(tr("Legend:"));
            ui.checkbox(&mut st.spec.legend.show, tr("Show the legend"));
            ui.end_row();
        }
        if entry
            && !st.global
            && let Some(d) = st.spec.datasets.get_mut(st.current)
        {
            ui.label("");
            ui.checkbox(&mut d.in_legend, tr("Show this data set in the legend"));
            ui.end_row();
            ui.label(tr("Legend text:"));
            ui.add_enabled(
                d.in_legend,
                egui::TextEdit::singleline(&mut d.legend_text)
                    .hint_text(tr("the title of the data set"))
                    .desired_width(260.0),
            );
            ui.end_row();
        }
    });
}

/// Applies changed formatting back to the working graph spec (or globally to all data sets).
fn commit_format_edit(
    st: &mut FormatGraphState,
    kind: GraphKind,
    before: &DataSetFormat,
    f: DataSetFormat,
) {
    if f == *before {
        return;
    }
    if f.axis == YAxisSide::Right && before.axis != YAxisSide::Right {
        st.spec.y2_axis.visible = true;
    }
    // A "points only" graph gets a connecting line: it becomes a graph of points and connecting
    // lines, the line shown for the data sets that ask for it.
    if kind == GraphKind::XyPoints && f.line.show && !before.line.show {
        for d in &mut st.spec.datasets {
            d.format.line.show = false;
        }
        st.spec.kind = GraphKind::XyPointsLines;
    }
    if st.global {
        let mut targets: Vec<&mut DataSetFormat> =
            st.spec.datasets.iter_mut().map(|d| &mut d.format).collect();
        propagate(before, &f, &mut targets);
    } else {
        st.spec.datasets[st.current].format = f;
    }
}

/// Appearance of a curve fitted by an analysis.
fn curve_appearance(ui: &mut egui::Ui, app: &mut App, st: &mut FormatGraphState, c: usize) {
    let scheme = palette_of(app, &st.spec);
    // The curves of a survival graph are those of its data sets: the analysis adds the band.
    let survival = st.spec.kind.is_survival();
    let cv = book_curve(app, &st.spec.curves[c]).cloned();
    // Its data set gives its automatic color.
    let set = cv
        .as_ref()
        .and_then(|cv| cv.dataset)
        .and_then(|d| st.spec.datasets.iter().position(|p| p.dataset == d));
    let auto = set.map_or(Color::rgb(90, 90, 90), |i| {
        st.spec.datasets[i].format.color.unwrap_or_else(|| scheme.color(i))
    });
    let set_label = set.map(|i| set_name(app, &st.spec, i));
    let analysis = app
        .session
        .project
        .sheet(st.spec.curves[c].results)
        .map_or_else(|| "?".to_string(), |s| s.name.clone());
    let has_band = cv.as_ref().is_some_and(|cv| !cv.lower.is_empty());
    let pc = &mut st.spec.curves[c];
    section(ui, "Fitted curve");
    ui.label(
        egui::RichText::new(match &set_label {
            Some(s) => crate::i18n::tr_args(
                "Curve computed by the analysis \"{}\" for {}.",
                &[&analysis, s],
            ),
            None => crate::i18n::tr_args("Curve computed by the analysis \"{}\".", &[&analysis]),
        })
        .weak(),
    );
    if !survival {
        ui.checkbox(&mut pc.line.show, tr("Show the curve"));
    }
    ui.add_enabled_ui(pc.line.show || survival, |ui| {
        egui::Grid::new("fg_curve").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Color:"));
            auto_color(ui, &mut pc.line.color, auto);
            if survival {
                return;
            }
            ui.label(tr("Thickness:"));
            ui.add(
                egui::DragValue::new(&mut pc.line.width)
                    .range(0.25..=10.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label(tr("Pattern:"));
            dash_combo(ui, "fg_curve_dash", &mut pc.line.dash);
            ui.end_row();
        });
    });
    section(ui, "Confidence band");
    ui.add_enabled(
        has_band,
        egui::Checkbox::new(&mut pc.show_band, tr("Show the confidence band")),
    )
    .on_disabled_hover_text(tr("The analysis computed no band for this curve"));
    if let (Some(i), Some(s)) = (set, set_label) {
        ui.add_space(8.0);
        if ui.link(crate::i18n::tr_args("Format the symbols and lines of {}", &[&s])).clicked() {
            st.current = i;
            st.curve = None;
        }
    }
}
