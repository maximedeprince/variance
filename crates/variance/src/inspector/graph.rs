//! Graph property editor shared by the right-hand inspector and the Format Graph fallback.

use super::{annotation_editor, color_button, combo, opt_color};
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::views::graph::FormatFocus;
use eframe::egui;
use variance_engine::core::SheetId;
use variance_engine::core::graph::{
    Axis, AxisGap, AxisScale, Center, ErrorBarStyle, ErrorDirection, ErrorKind, FrameStyle,
    GraphKind, GraphSpec, LegendPosition, LineShape, Orientation, PairwiseLabel, PlottedDataSet,
    ScatterStyle, TickDirection, Whiskers, YAxisSide,
};
use variance_engine::core::style::{
    Color, ColorMap, ColorScheme, FillPattern, LineDash, SymbolShape, builtin_schemes,
};
use variance_engine::core::table::TableKind;
use variance_engine::render::Tag;

/// Axis property editor (title, visibility, scale, range, ticks, grid, gap, labels).
fn axis_editor(ui: &mut egui::Ui, a: &mut Axis, key: &str, numeric: bool) {
    ui.horizontal(|ui| {
        ui.label(tr("Title:"));
        ui.text_edit_singleline(&mut a.title);
    });
    ui.checkbox(&mut a.visible, tr("Show axis"));
    if numeric {
        let scales: Vec<(AxisScale, &str)> =
            AxisScale::ALL.iter().map(|s| (*s, s.label())).collect();
        combo(ui, &format!("{key}scale"), "Scale:", &mut a.scale, &scales);
        ui.checkbox(&mut a.auto_range, tr("Automatic range"));
        if !a.auto_range {
            ui.horizontal(|ui| {
                ui.label("Min");
                ui.add(egui::DragValue::new(&mut a.min).speed(0.1));
                ui.label("Max");
                ui.add(egui::DragValue::new(&mut a.max).speed(0.1));
            });
        }
        ui.horizontal(|ui| {
            let mut auto = a.major.is_none();
            if ui.checkbox(&mut auto, tr("Auto ticks")).changed() {
                a.major = if auto { None } else { Some(((a.max - a.min) / 5.0).abs().max(1e-12)) };
            }
            if let Some(m) = a.major.as_mut() {
                ui.label(tr("Interval"));
                ui.add(egui::DragValue::new(m).speed(0.1).range(1e-12..=1e12));
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("Minor ticks"));
            ui.add(egui::DragValue::new(&mut a.minor).range(0..=9));
            ui.checkbox(&mut a.reverse, tr("Reverse"));
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut a.grid, tr("Grid"));
            ui.checkbox(&mut a.minor_grid, tr("Minor grid"));
            ui.checkbox(&mut a.thousands, "1,000");
        });
        ui.horizontal(|ui| {
            let mut has_gap = a.gap.is_some();
            if ui.checkbox(&mut has_gap, tr("Discontinuous axis")).changed() {
                a.gap = has_gap.then_some(AxisGap {
                    from: a.min + (a.max - a.min) * 0.3,
                    to: a.min + (a.max - a.min) * 0.7,
                    split: 0.5,
                });
            }
            if let Some(g) = a.gap.as_mut() {
                ui.add(
                    egui::DragValue::new(&mut g.from).speed(0.1).prefix(format!("{} ", tr("from"))),
                );
                ui.add(egui::DragValue::new(&mut g.to).speed(0.1).prefix(format!("{} ", tr("to"))));
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("Decimals"));
            let mut auto = a.decimals.is_none();
            if ui.checkbox(&mut auto, "auto").changed() {
                a.decimals = if auto { None } else { Some(1) };
            }
            if let Some(d) = a.decimals.as_mut() {
                ui.add(egui::DragValue::new(d).range(0..=10));
            }
        });
        ui.horizontal(|ui| {
            ui.label(tr("Prefix"));
            ui.add(egui::TextEdit::singleline(&mut a.prefix).desired_width(40.0));
            ui.label(tr("Suffix"));
            ui.add(egui::TextEdit::singleline(&mut a.suffix).desired_width(40.0));
        });
    }
    combo(
        ui,
        &format!("{key}ticks"),
        "Ticks:",
        &mut a.ticks,
        &[
            (TickDirection::Out, "Out"),
            (TickDirection::In, "In"),
            (TickDirection::Cross, "Cross"),
            (TickDirection::None, "None"),
        ],
    );
    ui.horizontal(|ui| {
        ui.label(tr("Font"));
        ui.add(egui::DragValue::new(&mut a.font_size).range(4.0..=72.0));
        ui.label(tr("Title"));
        ui.add(egui::DragValue::new(&mut a.title_size).range(4.0..=72.0));
        ui.label("Angle");
        ui.add(egui::DragValue::new(&mut a.label_angle).range(-90.0..=90.0));
    });
}

/// Format of a graph (inspector and Format Graph dialog). `focus` opens one part of it
/// (and closes the others) when the user picked an element of the graph.
pub fn graph_editor(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    full: bool,
    focus: Option<FormatFocus>,
) {
    let Some(g) = app.session.project.sheet(id).and_then(|s| s.as_graph()).cloned() else {
        return;
    };
    let mut e = g.clone();
    let table = app.session.project.table(g.source, g.source_output).cloned();
    let tkind = table.as_ref().map(|t| t.kind);
    let names: Vec<String> = table
        .as_ref()
        .map(|t| t.datasets.iter().map(|d| d.title.clone()).collect())
        .unwrap_or_default();
    // Selected annotation first: this is what the user is working on.
    if let Some(Tag::Annotation(i)) = app.ui.graph.selected
        && let Some(a) = e.annotations.get_mut(i)
    {
        egui::CollapsingHeader::new(tr("Selected object")).default_open(true).show(ui, |ui| {
            annotation_editor(ui, a);
            if ui.button(tr("Delete object")).clicked() {
                app.cmd(Cmd::Object(crate::objects::ObjectOp::Delete));
            }
        });
    }
    graph_general_section(ui, &mut e, tkind, focus);
    graph_axes_section(ui, &mut e, full, focus);
    graph_kind_section(ui, &mut e, &names);
    graph_datasets_section(ui, app.ui.graph.selected, &mut e, &names, focus);
    graph_individual_points_section(ui, app, id, &g, table.as_ref());
    graph_curves_section(ui, &mut e);
    graph_analysis_annotations_section(ui, &mut e);
    if e != g
        && let Err(err) = app.session.edit_graph_live(id, "Format graph", |spec| *spec = e)
    {
        app.status(err.to_string());
    }
    let _ = GraphSpec::resize;
}

/// Top "Graph" collapsing section: type, title, palette, size, frame, colors, and legend.
fn graph_general_section(
    ui: &mut egui::Ui,
    e: &mut GraphSpec,
    tkind: Option<TableKind>,
    focus: Option<FormatFocus>,
) {
    use FormatFocus as F;
    egui::CollapsingHeader::new(tr("Graph"))
        .default_open(true)
        .open(focus.map(|f| matches!(f, F::Graph | F::Title | F::Legend)))
        .show(ui, |ui| {
            graph_type_and_palette(ui, e, tkind);
            graph_summary_options(ui, e);
            graph_frame_and_legend(ui, e);
        });
}

/// Graph kind, title, color scheme, and size rows inside the Graph section.
fn graph_type_and_palette(ui: &mut egui::Ui, e: &mut GraphSpec, tkind: Option<TableKind>) {
    if let Some(k) = tkind {
        let mut kinds: Vec<(GraphKind, &str)> = Vec::new();
        // The table's own families first, then every other one.
        for f in GraphKind::families(k).iter().chain(GraphKind::all_families()) {
            for g in GraphKind::for_table(*f) {
                if !kinds.iter().any(|(x, _)| x == g) {
                    kinds.push((*g, g.label()));
                }
            }
        }
        let mut kind = e.kind;
        combo(ui, "gkind", "Type:", &mut kind, &kinds);
        if kind != e.kind {
            e.set_kind(kind);
        }
    }
    ui.horizontal(|ui| {
        ui.checkbox(&mut e.show_title, tr("Title"));
        ui.text_edit_singleline(&mut e.title);
    });
    ui.horizontal(|ui| {
        ui.label(tr("Palette:"));
        crate::theme::combo_box("scheme").selected_text(&e.color_scheme).show_ui(ui, |ui| {
            for s in builtin_schemes() {
                let n = s.name.clone();
                if ui.selectable_label(e.color_scheme == n, &n).clicked() {
                    e.apply_color_scheme(&s);
                }
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label(tr("Size (pt)"));
        ui.add(egui::DragValue::new(&mut e.width).range(40.0..=2000.0));
        ui.label("×");
        ui.add(egui::DragValue::new(&mut e.height).range(40.0..=2000.0));
    });
}

/// Error bar, center, whisker, scatter, bar width, and orientation controls.
fn graph_summary_options(ui: &mut egui::Ui, e: &mut GraphSpec) {
    if e.kind.is_categorical()
        || matches!(e.kind, GraphKind::XyPoints | GraphKind::XyPointsLines | GraphKind::XyLines)
    {
        combo(
            ui,
            "errk",
            "Error bars:",
            &mut e.error_kind,
            &ErrorKind::ALL.iter().map(|k| (*k, k.label())).collect::<Vec<_>>(),
        );
        combo(
            ui,
            "center",
            "Center:",
            &mut e.center,
            &[
                (Center::Mean, "Mean"),
                (Center::Median, "Median"),
                (Center::GeometricMean, "Geometric mean"),
            ],
        );
    }
    if matches!(e.kind, GraphKind::ColumnBox | GraphKind::GroupedBox) {
        combo(
            ui,
            "whisk",
            "Whiskers:",
            &mut e.whiskers,
            &Whiskers::ALL.iter().map(|w| (*w, w.label())).collect::<Vec<_>>(),
        );
    }
    if matches!(
        e.kind,
        GraphKind::ColumnScatter
            | GraphKind::ColumnScatterBar
            | GraphKind::GroupedScatter
            | GraphKind::ColumnEstimation
    ) {
        combo(
            ui,
            "scat",
            "Scatter:",
            &mut e.scatter_style,
            &ScatterStyle::ALL.map(|s| (s, s.label())),
        );
    }
    if e.kind.is_categorical() {
        ui.add(egui::Slider::new(&mut e.bar_width, 0.1..=1.0).text(tr("Bar width")));
        ui.checkbox(&mut e.show_points, tr("Show individual points"));
        combo(
            ui,
            "orient",
            "Orientation:",
            &mut e.orientation,
            &[(Orientation::Vertical, "Vertical"), (Orientation::Horizontal, "Horizontal")],
        );
    }
}

/// Frame style, axis width, background colors, legend, and title font controls.
fn graph_frame_and_legend(ui: &mut egui::Ui, e: &mut GraphSpec) {
    combo(
        ui,
        "frame",
        "Frame:",
        &mut e.frame,
        &[
            (FrameStyle::Axes, "X & Y axes"),
            (FrameStyle::OffsetAxes, "Detach the X and Y axes"),
            (FrameStyle::Frame, "Plain frame"),
            (FrameStyle::FrameWithTicks, "Frame with ticks"),
        ],
    );
    ui.horizontal(|ui| {
        ui.label(tr("Axis width"));
        ui.add(egui::DragValue::new(&mut e.axis_width).range(0.25..=6.0).speed(0.05));
    });
    color_button(ui, "Background", &mut e.background);
    opt_color(ui, "Plot area", &mut e.plot_background, Color::rgb(245, 245, 245));
    ui.horizontal(|ui| {
        ui.checkbox(&mut e.legend.show, tr("Legend"));
        let label = |p: LegendPosition| match p {
            LegendPosition::Right => "Right",
            LegendPosition::InsideTopRight => "Inside, top right",
            LegendPosition::InsideTopLeft => "Inside, top left",
            LegendPosition::Bottom => "Below",
        };
        let before = e.legend.position;
        crate::theme::combo_box("legpos").selected_text(tr(label(e.legend.position))).show_ui(
            ui,
            |ui| {
                for p in [
                    LegendPosition::Right,
                    LegendPosition::InsideTopRight,
                    LegendPosition::InsideTopLeft,
                    LegendPosition::Bottom,
                ] {
                    ui.selectable_value(&mut e.legend.position, p, tr(label(p)));
                }
            },
        );
        // A position picked in the list replaces the position dragged with the mouse.
        if e.legend.position != before {
            e.legend.offset = (0.0, 0.0);
        }
        ui.checkbox(&mut e.legend.border, tr("Border"));
    });
    if e.legend.show {
        ui.horizontal(|ui| {
            ui.label(tr("Legend font"));
            ui.add(egui::DragValue::new(&mut e.legend.font_size).range(4.0..=48.0).speed(0.2));
            ui.checkbox(&mut e.legend.reverse, tr("Reverse order"));
            if e.legend.offset != (0.0, 0.0)
                && ui
                    .small_button(tr("Restore position"))
                    .on_hover_text(tr("Undo the dragging of the legend"))
                    .clicked()
            {
                e.legend.offset = (0.0, 0.0);
            }
        });
    }
    ui.horizontal(|ui| {
        ui.label(tr("Title font"));
        ui.add(egui::DragValue::new(&mut e.title_size).range(4.0..=72.0).speed(0.2));
        if e.title_offset != (0.0, 0.0) && ui.small_button(tr("Restore title position")).clicked() {
            e.title_offset = (0.0, 0.0);
        }
    });
}

/// X, Y, and optional second Y axis collapsing sections.
fn graph_axes_section(
    ui: &mut egui::Ui,
    e: &mut GraphSpec,
    full: bool,
    focus: Option<FormatFocus>,
) {
    if !e.kind.has_axes() {
        return;
    }
    egui::CollapsingHeader::new(tr("X axis"))
        .default_open(full)
        .open(focus.map(|f| f == FormatFocus::XAxis))
        .show(ui, |ui| axis_editor(ui, &mut e.x_axis, "x", !e.kind.is_categorical()));
    egui::CollapsingHeader::new(tr("Y axis"))
        .default_open(full)
        .open(focus.map(|f| f == FormatFocus::YAxis))
        .show(ui, |ui| axis_editor(ui, &mut e.y_axis, "y", true));
    if e.datasets.iter().any(|d| d.format.axis == YAxisSide::Right) {
        egui::CollapsingHeader::new(tr("Second Y axis"))
            .default_open(full)
            .open(focus.map(|f| f == FormatFocus::Y2Axis))
            .show(ui, |ui| axis_editor(ui, &mut e.y2_axis, "y2", true));
    }
}

/// Specialized collapsing section for heat maps, pies/donuts, and bubble plots.
fn graph_kind_section(ui: &mut egui::Ui, e: &mut GraphSpec, names: &[String]) {
    match e.kind {
        GraphKind::GroupedHeatmap | GraphKind::MvHeatmap => {
            egui::CollapsingHeader::new(tr("Heat map")).default_open(true).show(ui, |ui| {
                let mut cmap = e.heatmap.effective_colormap(e.kind == GraphKind::MvHeatmap);
                let before = cmap;
                combo(
                    ui,
                    "cmap",
                    "Colors:",
                    &mut cmap,
                    &ColorMap::ALL.iter().map(|c| (*c, c.label())).collect::<Vec<_>>(),
                );
                if cmap != before {
                    e.heatmap.choose_colormap(cmap);
                }
                ui.checkbox(&mut e.heatmap.show_values, tr("Show values"));
                ui.checkbox(&mut e.heatmap.cell_borders, tr("Cell borders"));
                if e.kind == GraphKind::MvHeatmap {
                    ui.checkbox(
                        &mut e.heatmap.dendrograms,
                        tr("Dendrogram (hierarchical clustering of rows)"),
                    );
                }
            });
        }
        GraphKind::Pie | GraphKind::Donut => {
            egui::CollapsingHeader::new(tr("Pie")).default_open(true).show(ui, |ui| {
                if e.kind == GraphKind::Donut {
                    ui.add(egui::Slider::new(&mut e.pie.hole, 0.05..=0.9).text(tr("Hole")));
                }
                ui.checkbox(&mut e.pie.show_percent, tr("Show percentages"));
                ui.add(
                    egui::Slider::new(&mut e.pie.start_angle, 0.0..=360.0).text(tr("Start angle")),
                );
            });
        }
        GraphKind::Bubble => {
            egui::CollapsingHeader::new(tr("Bubble plot")).default_open(true).show(ui, |ui| {
                let pick = |ui: &mut egui::Ui, label: &str, v: &mut usize| {
                    crate::theme::combo_box_label(tr(label))
                        .selected_text(names.get(*v).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| {
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(v, i, n);
                            }
                        });
                };
                pick(ui, "X", &mut e.bubble.x);
                pick(ui, "Y", &mut e.bubble.y);
                for (label, slot) in [
                    ("Color", &mut e.bubble.color),
                    ("Size", &mut e.bubble.size),
                    ("Label", &mut e.bubble.label),
                ] {
                    let text = slot
                        .and_then(|i| names.get(i).cloned())
                        .unwrap_or_else(|| tr("(none)").into_owned());
                    crate::theme::combo_box_label(tr(label)).selected_text(text).show_ui(
                        ui,
                        |ui| {
                            ui.selectable_value(slot, None, tr("(none)"));
                            for (i, n) in names.iter().enumerate() {
                                ui.selectable_value(slot, Some(i), n);
                            }
                        },
                    );
                }
                ui.checkbox(&mut e.bubble.ellipses, tr("95% confidence ellipses"));
                ui.checkbox(&mut e.bubble.hulls, tr("Convex hulls"));
            });
        }
        _ => {}
    }
}

/// Plotted data sets collapsing section (per-dataset styles, add/remove).
fn graph_datasets_section(
    ui: &mut egui::Ui,
    selected: Option<Tag>,
    e: &mut GraphSpec,
    names: &[String],
    focus: Option<FormatFocus>,
) {
    egui::CollapsingHeader::new(tr("Data sets"))
        .default_open(true)
        .open(focus.map(|f| matches!(f, FormatFocus::DataSet(_))))
        .show(ui, |ui| {
            let selected_ds = match (selected, focus) {
                (_, Some(FormatFocus::DataSet(i))) | (Some(Tag::DataSet(i)), _) => Some(i),
                _ => None,
            };
            let scheme = variance_engine::core::style::scheme_by_name(&e.color_scheme);
            let mut remove = None;
            for (i, d) in e.datasets.iter_mut().enumerate() {
                let title =
                    names.get(d.dataset).cloned().unwrap_or_else(|| format!("#{}", d.dataset + 1));
                egui::CollapsingHeader::new(format!(
                    "{} {}",
                    if Some(i) == selected_ds { "▶" } else { "" },
                    title
                ))
                .id_salt(("ds", i))
                .default_open(Some(i) == selected_ds)
                .open(focus.map(|f| f == FormatFocus::DataSet(i)))
                .show(ui, |ui| {
                    if graph_dataset_entry(ui, i, d, &scheme) {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                e.datasets.remove(i);
            }
            let missing: Vec<usize> =
                (0..names.len()).filter(|d| !e.datasets.iter().any(|p| p.dataset == *d)).collect();
            if !missing.is_empty() {
                ui.menu_button(tr("+ Add data set"), |ui| {
                    for d in missing {
                        if ui.button(&names[d]).clicked() {
                            let mut all: Vec<usize> =
                                e.datasets.iter().map(|p| p.dataset).collect();
                            all.push(d);
                            let formats: Vec<_> = e.datasets.clone();
                            e.set_datasets(&all);
                            for (k, f) in formats.into_iter().enumerate() {
                                e.datasets[k] = f;
                            }
                            ui.close();
                        }
                    }
                });
            }
        });
}

/// Property controls for one plotted data set; returns `true` if "Remove from graph" was clicked.
fn graph_dataset_entry(
    ui: &mut egui::Ui,
    i: usize,
    d: &mut PlottedDataSet,
    scheme: &ColorScheme,
) -> bool {
    let f = &mut d.format;
    ui.checkbox(&mut d.visible, "Visible");
    opt_color(ui, "Color", &mut f.color, scheme.color(i));
    ui.horizontal(|ui| {
        ui.checkbox(&mut f.show_symbols, tr("Symbols"));
        crate::theme::combo_box(("sym", i)).selected_text(tr(f.symbol.label())).show_ui(ui, |ui| {
            for s in SymbolShape::ALL {
                ui.selectable_value(&mut f.symbol, s, tr(s.label()));
            }
        });
        ui.add(egui::DragValue::new(&mut f.symbol_size).range(0.0..=30.0).speed(0.2));
        ui.checkbox(&mut f.symbol_filled, tr("Filled"));
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut f.line.show, tr("Line"));
        ui.add(egui::DragValue::new(&mut f.line.width).range(0.25..=10.0).speed(0.05));
        crate::theme::combo_box(("dash", i)).selected_text(tr(f.line.dash.label())).show_ui(
            ui,
            |ui| {
                for dsh in LineDash::ALL {
                    ui.selectable_value(&mut f.line.dash, dsh, tr(dsh.label()));
                }
            },
        );
        crate::theme::combo_box(("shape", i)).selected_text(tr(f.line.shape.label())).show_ui(
            ui,
            |ui| {
                for sh in LineShape::ALL {
                    ui.selectable_value(&mut f.line.shape, sh, tr(sh.label()));
                }
            },
        );
    });
    ui.horizontal(|ui| {
        ui.label(tr("Fill"));
        crate::theme::combo_box(("pat", i)).selected_text(tr(f.pattern.label())).show_ui(
            ui,
            |ui| {
                for p in FillPattern::ALL {
                    ui.selectable_value(&mut f.pattern, p, tr(p.label()));
                }
            },
        );
        ui.label(tr("Border"));
        ui.add(egui::DragValue::new(&mut f.border_width).range(0.0..=6.0).speed(0.05));
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut f.error_bars.show, tr("Error bars"));
        crate::theme::combo_box(("ebs", i)).selected_text(tr(f.error_bars.style.label())).show_ui(
            ui,
            |ui| {
                for s in ErrorBarStyle::ALL {
                    ui.selectable_value(&mut f.error_bars.style, s, tr(s.label()));
                }
            },
        );
        crate::theme::combo_box(("ebd", i))
            .selected_text(tr(f.error_bars.direction.label()))
            .show_ui(ui, |ui| {
                for s in ErrorDirection::ALL {
                    ui.selectable_value(&mut f.error_bars.direction, s, tr(s.label()));
                }
            });
    });
    ui.horizontal(|ui| {
        let mut right = f.axis == YAxisSide::Right;
        if ui.checkbox(&mut right, tr("Second Y axis")).changed() {
            f.axis = if right { YAxisSide::Right } else { YAxisSide::Left };
        }
        ui.checkbox(&mut f.label_points, tr("Label points"));
    });
    ui.horizontal(|ui| {
        ui.label(tr("Nudge"));
        ui.add(egui::DragValue::new(&mut f.nudge.0).prefix("x ").speed(0.5));
        ui.add(egui::DragValue::new(&mut f.nudge.1).prefix("y ").speed(0.5));
    });
    ui.small_button(tr("Remove from graph")).clicked()
}

/// Summary and reset button when individual points or bars have custom point overrides.
fn graph_individual_points_section(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    g: &GraphSpec,
    table: Option<&variance_engine::core::table::DataTable>,
) {
    // Points and bars formatted one by one (Format Points on the data).
    let individual = match app.session.project.sheet(g.source).map(|s| &s.content) {
        Some(variance_engine::core::SheetContent::Results(r)) => {
            r.point_formats.iter().filter(|(o, _)| *o == g.source_output.unwrap_or(0)).count()
        }
        _ => table.map_or(0, |t| t.point_formats.len()),
    };
    if individual == 0 {
        return;
    }
    egui::CollapsingHeader::new(tr("Format of individual points")).default_open(true).show(
        ui,
        |ui| {
            ui.label(crate::i18n::tr_args(
                "{} point(s) or bar(s) have their own format (Format Points on the data).",
                &[&individual],
            ));
            if ui
                .button(tr("Clear the formats of individual points"))
                .on_hover_text(tr("Every point takes back the format of its data set"))
                .clicked()
                && let Err(err) = app.session.clear_point_formats(id)
            {
                app.status(err.to_string());
            }
        },
    );
}

/// Fitted curves section (stroke width and confidence band toggle per curve).
fn graph_curves_section(ui: &mut egui::Ui, e: &mut GraphSpec) {
    if e.curves.is_empty() {
        return;
    }
    egui::CollapsingHeader::new(tr("Fitted curves")).show(ui, |ui| {
        for (i, c) in e.curves.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(crate::i18n::tr_args("Curve {}", &[&(i + 1)]));
                ui.add(egui::DragValue::new(&mut c.line.width).range(0.25..=8.0).speed(0.05));
                ui.checkbox(&mut c.show_band, tr("Band"));
            });
        }
    });
}

/// Analysis-derived annotations section: significance brackets, compact letters, and risk table.
fn graph_analysis_annotations_section(ui: &mut egui::Ui, e: &mut GraphSpec) {
    if e.pairwise.is_none() && e.letters.is_none() && e.risk_table.is_none() {
        return;
    }
    egui::CollapsingHeader::new(tr("Annotations from analyses")).default_open(true).show(
        ui,
        |ui| {
            let mut remove = (false, false, false);
            if let Some(p) = e.pairwise.as_mut() {
                ui.horizontal(|ui| {
                    ui.strong(tr("Significance brackets"));
                    remove.0 = ui.small_button(tr("Remove")).clicked();
                });
                combo(
                    ui,
                    "pwl",
                    "Show:",
                    &mut p.label,
                    &[
                        (PairwiseLabel::Asterisks, "Asterisks"),
                        (PairwiseLabel::PValues, "P values"),
                    ],
                );
                ui.horizontal(|ui| {
                    let mut only = p.threshold.is_some();
                    if ui.checkbox(&mut only, tr("Only P ≤")).changed() {
                        p.threshold = only.then_some(0.05);
                    }
                    if let Some(t) = p.threshold.as_mut() {
                        ui.add(egui::DragValue::new(t).range(0.0..=1.0).speed(0.001));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Font"));
                    ui.add(egui::DragValue::new(&mut p.font_size).range(4.0..=36.0));
                    ui.label(tr("Line"));
                    ui.add(egui::DragValue::new(&mut p.line_width).range(0.25..=4.0).speed(0.05));
                });
            }
            if let Some(l) = e.letters.as_mut() {
                ui.horizontal(|ui| {
                    ui.strong(tr("Compact letter display"));
                    remove.1 = ui.small_button(tr("Remove")).clicked();
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Font"));
                    ui.add(egui::DragValue::new(&mut l.font_size).range(4.0..=36.0));
                    ui.checkbox(&mut l.outside, tr("Outside plot area"));
                });
            }
            if let Some(r) = e.risk_table.as_mut() {
                ui.horizontal(|ui| {
                    ui.strong(tr("Number at risk"));
                    remove.2 = ui.small_button(tr("Remove")).clicked();
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Font"));
                    ui.add(egui::DragValue::new(&mut r.font_size).range(4.0..=36.0));
                    ui.checkbox(&mut r.show_title, tr("Title"));
                });
            }
            if remove.0 {
                e.pairwise = None;
            }
            if remove.1 {
                e.letters = None;
            }
            if remove.2 {
                e.risk_table = None;
            }
        },
    );
}
