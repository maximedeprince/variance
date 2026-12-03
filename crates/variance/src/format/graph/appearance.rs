//! Appearance tab of the Format Graph dialog: symbol, bar, dropline, error-bar, line, area,
//! and fitted-curve formatting controls.

use super::{
    FormatGraphState, book_curve, curve_name, curves_of, is_xy, plot_choice, propagate, set_name,
};
use crate::app::App;
use crate::format::{auto_color, dash_combo, section};
use eframe::egui;
use variance_engine::core::graph::{
    AreaPosition, DataSetFormat, ErrorBarStyle, ErrorDirection, GraphKind, LineShape, YAxisSide,
};
use variance_engine::core::style::{Color, FillPattern, LineDash, SymbolShape};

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
/// and open.
fn symbol_picker(ui: &mut egui::Ui, shape: &mut SymbolShape, filled: &mut bool, color: Color) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(64.0, 24.0), egui::Sense::click());
    let visuals = ui.style().interact(&resp);
    ui.painter().rect(rect, 2.0, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
    paint_symbol(
        ui.painter(),
        rect.left_center() + egui::vec2(18.0, 0.0),
        *shape,
        *filled,
        color,
        10.0,
    );
    let chev_rect = egui::Rect::from_center_size(
        rect.right_center() - egui::vec2(12.0, 0.0),
        egui::vec2(14.0, 14.0),
    );
    crate::theme::combo_chevron(ui, chev_rect, visuals, false);
    let resp = resp.on_hover_text(format!(
        "{} ({}): click to choose",
        shape.label(),
        if *filled { "filled" } else { "open" }
    ));
    let accent = crate::theme::ui_palette(ui).accent;
    egui::Popup::menu(&resp).show(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
        for fill in [true, false] {
            ui.horizontal(|ui| {
                for s in SymbolShape::ALL {
                    // Symbols made of lines are the same filled or open.
                    let lines =
                        matches!(s, SymbolShape::Plus | SymbolShape::Cross | SymbolShape::Dash);
                    if s == SymbolShape::None || (!fill && lines) {
                        continue;
                    }
                    let (r, cell) =
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                    let chosen = *shape == s && (*filled == fill || lines);
                    if chosen || cell.hovered() {
                        let a = if chosen { 70 } else { 35 };
                        ui.painter().rect_filled(r, 3.0, accent.gamma_multiply(a as f32 / 255.0));
                    }
                    paint_symbol(ui.painter(), r.center(), s, fill, Color::BLACK, 11.0);
                    let label = format!("{} ({})", s.label(), if fill { "filled" } else { "open" });
                    if cell.on_hover_text(label).clicked() {
                        *shape = s;
                        *filled = fill;
                    }
                }
            });
        }
    });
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

/// Renders the Appearance tab for the selected data set (or fitted curve).
pub(super) fn appearance(ui: &mut egui::Ui, app: &mut App, st: &mut FormatGraphState) {
    let n = st.spec.datasets.len();
    let m = st.spec.curves.len();
    if n + m == 0 {
        ui.label("This graph shows no data set: add some in the Plotted Data Sets tab.");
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
    let fitted = curves_of(app, &st.spec, st.current);
    let kind = st.spec.kind;
    let scheme = variance_engine::core::style::scheme_by_name(&st.spec.color_scheme);
    let auto = scheme.color(st.current);
    let mut before = st.spec.datasets[st.current].format.clone();
    // A "points only" graph draws no connecting line, whatever its data sets say.
    if kind == GraphKind::XyPoints {
        before.line.show = false;
    }
    let mut f = before.clone();
    let shown_color = f.color.unwrap_or(auto);
    style_and_color_section(ui, st, &mut f, auto);
    symbols_section(ui, &mut f, shown_color);
    bars_and_spikes_section(ui, kind, &mut f, auto);
    if is_xy(kind) {
        droplines_section(ui, &mut f, shown_color);
    }
    error_bars_section(ui, &mut f, auto);
    let jump = connecting_line_section(ui, kind, &mut f, auto, &fitted);
    if is_xy(kind) {
        area_fill_section(ui, kind, &mut f, shown_color);
    }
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
        ui.label(egui::RichText::new("Data set:").strong());
        let label = match st.curve {
            Some(c) => curve_name(app, &st.spec, c),
            None if st.global => "All data sets (Global)".to_string(),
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
                ui.label(egui::RichText::new("Fitted curves").weak());
                for c in 0..m {
                    let on = st.curve == Some(c);
                    if ui.selectable_label(on, curve_name(app, &st.spec, c)).clicked() {
                        pick = Some(n + c);
                    }
                }
            }
        });
        if ui.add_enabled(entry > 0, egui::Button::new("<")).on_hover_text("Previous").clicked() {
            pick = Some(entry - 1);
        }
        if ui.add_enabled(entry + 1 < n + m, egui::Button::new(">")).on_hover_text("Next").clicked()
        {
            pick = Some(entry + 1);
        }
        ui.add_enabled_ui(st.curve.is_none(), |ui| {
            ui.checkbox(&mut st.global, "Global").on_hover_text("Change all the data sets at once");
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
    if crate::dialogs::has_plot_choice(kind) {
        plot_choice(ui, &mut st.spec.center, &mut st.spec.error_kind);
    } else {
        ui.label(egui::RichText::new(kind.label()).weak());
    }
    egui::Grid::new("fg_color").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Color:");
        auto_color(ui, &mut f.color, auto);
        ui.end_row();
    });
}

/// Symbol visibility, shape picker, size, border, and fill toggle.
fn symbols_section(ui: &mut egui::Ui, f: &mut DataSetFormat, shown_color: Color) {
    section(ui, "Symbols");
    ui.checkbox(&mut f.show_symbols, "Show symbols");
    ui.add_enabled_ui(f.show_symbols, |ui| {
        egui::Grid::new("fg_sym").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Shape:");
            symbol_picker(ui, &mut f.symbol, &mut f.symbol_filled, shown_color);
            ui.label("Size:");
            ui.add(
                egui::DragValue::new(&mut f.symbol_size).range(0.0..=30.0).speed(0.2).suffix(" pt"),
            );
            ui.end_row();
            ui.label("Border color:");
            auto_color(ui, &mut f.symbol_border, shown_color);
            ui.label("Border thickness:");
            ui.add(
                egui::DragValue::new(&mut f.symbol_border_width)
                    .range(0.0..=6.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label("Fill:");
            ui.checkbox(&mut f.symbol_filled, "Filled symbols");
            ui.end_row();
        });
    });
}

/// Bar/violin fill, pattern, border width, and XY spike thickness controls.
fn bars_and_spikes_section(ui: &mut egui::Ui, kind: GraphKind, f: &mut DataSetFormat, auto: Color) {
    let bars = matches!(
        kind,
        GraphKind::ColumnBar
            | GraphKind::ColumnScatterBar
            | GraphKind::GroupedInterleaved
            | GraphKind::GroupedStacked
            | GraphKind::GroupedSeparated
            | GraphKind::XyBars
            | GraphKind::XySpikes
            | GraphKind::GroupedScatterBars
            | GraphKind::ColumnViolin
            | GraphKind::ColumnBoxViolin
            | GraphKind::ColumnRaincloud
            | GraphKind::GroupedViolin
            | GraphKind::ColumnFloatingBar
    );
    if bars {
        section(ui, "Bars, spikes and areas");
        egui::Grid::new("fg_bars").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Fill color:");
            auto_color(ui, &mut f.fill, auto);
            ui.label("Pattern:");
            crate::theme::combo_box("fg_pattern").selected_text(f.pattern.label()).show_ui(
                ui,
                |ui| {
                    for p in FillPattern::ALL {
                        ui.selectable_value(&mut f.pattern, p, p.label());
                    }
                },
            );
            ui.end_row();
            ui.label("Border thickness:");
            ui.add(
                egui::DragValue::new(&mut f.border_width)
                    .range(0.0..=6.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
        });
    }
    if kind == GraphKind::XySpikes {
        // The spikes of this graph type are drawn with the thickness of the data set's line
        // (its connecting line is hidden).
        section(ui, "Spikes");
        ui.horizontal(|ui| {
            ui.label("Thickness:");
            ui.add(
                egui::DragValue::new(&mut f.line.width).range(0.25..=20.0).speed(0.1).suffix(" pt"),
            );
        });
    }
}

/// Drop-line / spike baseline controls for XY graphs.
fn droplines_section(ui: &mut egui::Ui, f: &mut DataSetFormat, shown_color: Color) {
    section(ui, "Bars, spikes and droplines");
    ui.checkbox(&mut f.droplines.show, "Show bars, spikes or drop lines").on_hover_text(
        "A line from each point down (or up) to a baseline; wide ones look like bars",
    );
    ui.add_enabled_ui(f.droplines.show, |ui| {
        egui::Grid::new("fg_drop").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Color:");
            auto_color(ui, &mut f.droplines.color, shown_color);
            ui.label("Width:");
            ui.add(
                egui::DragValue::new(&mut f.droplines.width)
                    .range(0.25..=40.0)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label("Pattern:");
            dash_combo(ui, "fg_drop_dash", &mut f.droplines.dash);
            ui.label("Begin at Y =");
            ui.add(egui::DragValue::new(&mut f.droplines.baseline).speed(0.1));
            ui.end_row();
        });
    });
}

/// Error-bar visibility, color, direction, style, and line thickness controls.
fn error_bars_section(ui: &mut egui::Ui, f: &mut DataSetFormat, auto: Color) {
    section(ui, "Error bars");
    ui.checkbox(&mut f.error_bars.show, "Show error bars");
    ui.add_enabled_ui(f.error_bars.show, |ui| {
        egui::Grid::new("fg_err").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Color:");
            auto_color(ui, &mut f.error_bars.color, auto);
            ui.label("Direction:");
            crate::theme::combo_box("fg_edir")
                .selected_text(match f.error_bars.direction {
                    ErrorDirection::Both => "Both",
                    ErrorDirection::Up => "Above",
                    ErrorDirection::Down => "Below",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.error_bars.direction, ErrorDirection::Both, "Both");
                    ui.selectable_value(&mut f.error_bars.direction, ErrorDirection::Up, "Above");
                    ui.selectable_value(&mut f.error_bars.direction, ErrorDirection::Down, "Below");
                });
            ui.end_row();
            ui.label("Style:");
            crate::theme::combo_box("fg_estyle")
                .selected_text(match f.error_bars.style {
                    ErrorBarStyle::TBar => "T bar",
                    ErrorBarStyle::ShortT => "Short T bar",
                    ErrorBarStyle::Line => "Line",
                    ErrorBarStyle::Band => "Band",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.error_bars.style, ErrorBarStyle::TBar, "T bar");
                    ui.selectable_value(
                        &mut f.error_bars.style,
                        ErrorBarStyle::ShortT,
                        "Short T bar",
                    );
                    ui.selectable_value(&mut f.error_bars.style, ErrorBarStyle::Line, "Line");
                    ui.selectable_value(&mut f.error_bars.style, ErrorBarStyle::Band, "Band");
                });
            ui.label("Thickness:");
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

/// Connecting line section; returns a curve index when the user jumps to format a fitted curve.
fn connecting_line_section(
    ui: &mut egui::Ui,
    kind: GraphKind,
    f: &mut DataSetFormat,
    auto: Color,
    fitted: &[usize],
) -> Option<usize> {
    section(ui, "Connecting line or curve");
    let no_line = matches!(kind, GraphKind::XyBars | GraphKind::XySpikes);
    ui.add_enabled(!no_line, egui::Checkbox::new(&mut f.line.show, "Connect the points"))
        .on_disabled_hover_text("Bars and spikes graphs have no connecting line (Graph Type…)");
    ui.add_enabled_ui(f.line.show && !no_line, |ui| {
        egui::Grid::new("fg_line").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Color:");
            auto_color(ui, &mut f.line.color, auto);
            ui.label("Thickness:");
            ui.add(
                egui::DragValue::new(&mut f.line.width)
                    .range(0.25..=10.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label("Pattern:");
            crate::theme::combo_box("fg_dash").selected_text(f.line.dash.label()).show_ui(
                ui,
                |ui| {
                    for d in LineDash::ALL {
                        ui.selectable_value(&mut f.line.dash, d, d.label());
                    }
                },
            );
            ui.label("Style:");
            crate::theme::combo_box("fg_lshape")
                .selected_text(match f.line.shape {
                    LineShape::Straight => "Straight",
                    LineShape::Stepped => "Staircase",
                    LineShape::HalfStepped => "Staircase in the middle",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.line.shape, LineShape::Straight, "Straight");
                    ui.selectable_value(&mut f.line.shape, LineShape::Stepped, "Staircase");
                    ui.selectable_value(
                        &mut f.line.shape,
                        LineShape::HalfStepped,
                        "Staircase in the middle",
                    );
                });
            ui.end_row();
        });
        if is_xy(kind) {
            ui.horizontal(|ui| {
                ui.checkbox(&mut f.line.start_at_origin, "Line starts at the origin");
                ui.checkbox(&mut f.line.gap_at_symbols, "Break lines around symbols");
            });
        }
    });
    let mut jump = None;
    if !fitted.is_empty() {
        // The fitted curve is not the connecting line: it has its own format.
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("This data set also has a fitted curve, formatted on its own:")
                    .weak(),
            );
            if ui.link("Format the fitted curve").clicked() {
                jump = Some(fitted[0]);
            }
        });
    }
    jump
}

/// Area fill options for XY graphs.
fn area_fill_section(
    ui: &mut egui::Ui,
    kind: GraphKind,
    f: &mut DataSetFormat,
    shown_color: Color,
) {
    section(ui, "Area fill");
    if kind == GraphKind::XyArea {
        egui::Grid::new("fg_area").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Fill color:");
            auto_color(ui, &mut f.fill, shown_color);
            ui.end_row();
        });
    } else {
        ui.checkbox(&mut f.area.show, "Fill the area below the line");
        ui.add_enabled_ui(f.area.show, |ui| {
            egui::Grid::new("fg_area").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label("Fill color:");
                auto_color(ui, &mut f.area.color, shown_color.with_alpha(70));
                ui.label("Position:");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut f.area.position, AreaPosition::Below, "Below");
                    ui.radio_value(&mut f.area.position, AreaPosition::Above, "Above");
                });
                ui.end_row();
            });
        });
    }
}

/// Y-axis assignment, point labels, and per-data-set legend visibility/text.
fn additional_options_section(ui: &mut egui::Ui, st: &mut FormatGraphState, f: &mut DataSetFormat) {
    section(ui, "Additional options");
    egui::Grid::new("fg_more").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label("Plot data on:");
        ui.horizontal(|ui| {
            ui.radio_value(&mut f.axis, YAxisSide::Left, "Y axis");
            ui.radio_value(&mut f.axis, YAxisSide::Right, "Second Y axis");
        });
        ui.end_row();
        ui.label("Labels:");
        ui.checkbox(&mut f.label_points, "Show the row label next to each point");
        ui.end_row();
        ui.label("Legend:");
        ui.checkbox(&mut st.spec.legend.show, "Show the legend");
        ui.end_row();
        if !st.global
            && let Some(d) = st.spec.datasets.get_mut(st.current)
        {
            ui.label("");
            ui.checkbox(&mut d.in_legend, "Show this data set in the legend");
            ui.end_row();
            ui.label("Legend text:");
            ui.add_enabled(
                d.in_legend,
                egui::TextEdit::singleline(&mut d.legend_text)
                    .hint_text("the title of the data set")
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
    let scheme = variance_engine::core::style::scheme_by_name(&st.spec.color_scheme);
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
            Some(s) => format!("Curve computed by the analysis \"{analysis}\" for {s}."),
            None => format!("Curve computed by the analysis \"{analysis}\"."),
        })
        .weak(),
    );
    ui.checkbox(&mut pc.line.show, "Show the curve");
    ui.add_enabled_ui(pc.line.show, |ui| {
        egui::Grid::new("fg_curve").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Color:");
            auto_color(ui, &mut pc.line.color, auto);
            ui.label("Thickness:");
            ui.add(
                egui::DragValue::new(&mut pc.line.width)
                    .range(0.25..=10.0)
                    .speed(0.05)
                    .suffix(" pt"),
            );
            ui.end_row();
            ui.label("Pattern:");
            dash_combo(ui, "fg_curve_dash", &mut pc.line.dash);
            ui.end_row();
        });
    });
    section(ui, "Confidence band");
    ui.add_enabled(has_band, egui::Checkbox::new(&mut pc.show_band, "Show the confidence band"))
        .on_disabled_hover_text("The analysis computed no band for this curve");
    if let (Some(i), Some(s)) = (set, set_label) {
        ui.add_space(8.0);
        if ui.link(format!("Format the symbols and lines of {s}")).clicked() {
            st.current = i;
            st.curve = None;
        }
    }
}
