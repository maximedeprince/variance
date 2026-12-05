//! Plotted Data Sets, Graph Settings, and Annotations tabs of the Format Graph dialog.

use super::{FormatGraphState, GraphTab, curve_name, set_name};
use crate::app::App;
use crate::format::{auto_color, section};
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::graph::{
    BarLabels, GraphKind, GraphSpec, LegendPosition, LetterCase, Orientation, PairwiseLabel,
    ScatterStyle, SeriesPlacement, Whiskers,
};
use variance_engine::core::style::ColorMap;
use variance_engine::core::{SheetId, SheetKind};

/// Renders the Plotted Data Sets tab: drawing order, add/replace/remove, placement, curves, nudge.
pub(super) fn datasets_tab(ui: &mut egui::Ui, app: &mut App, st: &mut FormatGraphState) {
    ui.label(
        egui::RichText::new(tr(
            "The order of the list is the drawing and legend order: the first data set is drawn \
             first (behind the others) and listed first in the legend. Data sets from other tables \
             can also be added or swapped in place.",
        ))
        .weak(),
    );
    ui.add_space(4.0);
    ui.horizontal_top(|ui| {
        datasets_list_panel(ui, app, st);
        datasets_actions_panel(ui, app, st);
    });
    datasets_curves_section(ui, app, st);
    let grouped = st.spec.kind.supports_series_placement();
    if let Some(d) = st.spec.datasets.get_mut(st.current) {
        section(ui, "Selected data set");
        ui.checkbox(&mut d.visible, tr("Visible (a hidden data set keeps its format)"));
        if grouped {
            ui.horizontal(|ui| {
                ui.label(tr("Series placement:"));
                crate::theme::combo_box("fg_placement")
                    .selected_text(tr(d.placement.label()))
                    .show_ui(ui, |ui| {
                        for p in SeriesPlacement::ALL {
                            ui.selectable_value(&mut d.placement, p, tr(p.label()));
                        }
                    });
            });
        }
        ui.horizontal(|ui| {
            ui.label(tr("Shift all points by:"));
            ui.add(
                egui::DragValue::new(&mut d.format.nudge.0).prefix("X ").speed(0.5).suffix(" pt"),
            );
            ui.add(
                egui::DragValue::new(&mut d.format.nudge.1).prefix("Y ").speed(0.5).suffix(" pt"),
            );
        });
    }
}

/// Candidate tables and their data sets: `(sheet_id, output_idx, sheet_name, dataset_titles)`.
fn project_tables(
    app: &App,
    primary: (SheetId, Option<usize>),
) -> Vec<(SheetId, Option<usize>, String, Vec<String>)> {
    let mut out = Vec::new();
    let push_table = |out: &mut Vec<_>, id: SheetId, output: Option<usize>, name: String| {
        if let Some(t) = app.session.project.table(id, output)
            && !t.datasets.is_empty()
        {
            let titles = t
                .datasets
                .iter()
                .enumerate()
                .map(|(i, ds)| {
                    if ds.title.is_empty() {
                        variance_engine::core::table::letter(i)
                    } else {
                        ds.title.clone()
                    }
                })
                .collect();
            out.push((id, output, name, titles));
        }
    };
    if let Some(s) = app.session.project.sheet(primary.0) {
        push_table(&mut out, primary.0, primary.1, s.name.clone());
    }
    for id in app.session.sheets(SheetKind::Data) {
        if id == primary.0 && primary.1.is_none() {
            continue;
        }
        if let Some(s) = app.session.project.sheet(id) {
            push_table(&mut out, id, None, s.name.clone());
        }
    }
    for id in app.session.sheets(SheetKind::Results) {
        let Some(s) = app.session.project.sheet(id) else { continue };
        let Some(book) = s.as_results().and_then(|r| r.book.as_ref()) else { continue };
        for (k, o) in book.outputs.iter().enumerate() {
            if id == primary.0 && primary.1 == Some(k) {
                continue;
            }
            push_table(&mut out, id, Some(k), format!("{} ({})", s.name, o.name));
        }
    }
    out
}

/// Renders a menu of data sets grouped by source table, invoking `pick` on click.
fn dataset_picker_menu(
    ui: &mut egui::Ui,
    tables: &[(SheetId, Option<usize>, String, Vec<String>)],
    primary: (SheetId, Option<usize>),
    skip: impl Fn(SheetId, Option<usize>, usize) -> bool,
    mut pick: impl FnMut(SheetId, Option<usize>, usize),
) {
    for (idx, (id, output, name, titles)) in tables.iter().enumerate() {
        let avail: Vec<(usize, &str)> = titles
            .iter()
            .enumerate()
            .filter(|(d, _)| !skip(*id, *output, *d))
            .map(|(d, t)| (d, t.as_str()))
            .collect();
        if avail.is_empty() {
            continue;
        }
        if idx == 0 && (*id, *output) == primary {
            for (d, label) in avail {
                if ui.button(label).clicked() {
                    pick(*id, *output, d);
                    ui.close();
                }
            }
            if tables.len() > 1 {
                ui.separator();
            }
        } else {
            ui.menu_button(name.as_str(), |ui| {
                for (d, label) in avail {
                    if ui.button(label).clicked() {
                        pick(*id, *output, d);
                        ui.close();
                    }
                }
            });
        }
    }
}

/// Framed list of currently plotted data sets in drawing order.
fn datasets_list_panel(ui: &mut egui::Ui, app: &App, st: &mut FormatGraphState) {
    let n = st.spec.datasets.len();
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_size(egui::vec2(380.0, 260.0));
        ui.vertical(|ui| {
            // In drawing order, as in the legend and the Data Sets on Graph window.
            for i in 0..n {
                let label = set_name(app, &st.spec, i);
                let visible = st.spec.datasets[i].visible;
                let text = if visible {
                    egui::RichText::new(label)
                } else {
                    egui::RichText::new(crate::i18n::tr_args("{} (hidden)", &[&label])).weak()
                };
                if ui.selectable_label(st.current == i, text).clicked() {
                    st.current = i;
                }
            }
        });
    });
}

/// Add, replace, remove, and drawing-order buttons beside the plotted data set list.
fn datasets_actions_panel(ui: &mut egui::Ui, app: &App, st: &mut FormatGraphState) {
    let n = st.spec.datasets.len();
    let primary = (st.spec.source, st.spec.source_output);
    let tables = project_tables(app, primary);
    let plotted_keys: Vec<(SheetId, Option<usize>, usize)> = st
        .spec
        .datasets
        .iter()
        .map(|p| {
            let p_src = p.source.unwrap_or(primary.0);
            let p_out = if p.source.is_some() { p.source_output } else { primary.1 };
            (p_src, p_out, p.dataset)
        })
        .collect();
    let already_plotted =
        |id: SheetId, out: Option<usize>, d: usize| plotted_keys.contains(&(id, out, d));
    let has_addable = tables
        .iter()
        .any(|(id, out, _, titles)| (0..titles.len()).any(|d| !already_plotted(*id, *out, d)));
    ui.vertical(|ui| {
        ui.strong(tr("Plotted data"));
        ui.add_enabled_ui(has_addable, |ui| {
            ui.menu_button(tr("Add…"), |ui| {
                dataset_picker_menu(ui, &tables, primary, already_plotted, |id, out, d| {
                    let slot = st.spec.datasets.len();
                    let plotted = st.spec.plotted_from(id, out, d, slot);
                    st.spec.datasets.push(plotted);
                    st.current = st.spec.datasets.len() - 1;
                });
            });
        });
        ui.add_enabled_ui(n > 0 && !tables.is_empty(), |ui| {
            ui.menu_button(tr("Replace…"), |ui| {
                dataset_picker_menu(
                    ui,
                    &tables,
                    primary,
                    |_, _, _| false,
                    |id, out, d| {
                        if let Some(cur) = st.spec.datasets.get_mut(st.current) {
                            if (id, out) == primary {
                                cur.source = None;
                                cur.source_output = None;
                            } else {
                                cur.source = Some(id);
                                cur.source_output = out;
                            }
                            cur.dataset = d;
                        }
                    },
                );
            });
        });
        if ui.add_enabled(n > 0, egui::Button::new(tr("Remove"))).clicked() && st.current < n {
            st.spec.datasets.remove(st.current);
            st.current = st.current.saturating_sub(1);
        }
        ui.add_space(8.0);
        ui.strong(tr("Reorder"));
        let i = st.current;
        // The list is in drawing order: "First" is drawn first (behind), "Last" in front.
        if ui.add_enabled(i > 0, egui::Button::new(tr("First"))).clicked() {
            let d = st.spec.datasets.remove(i);
            st.spec.datasets.insert(0, d);
            st.current = 0;
        }
        if ui.add_enabled(i > 0, egui::Button::new(tr("Up"))).clicked() {
            st.spec.datasets.swap(i, i - 1);
            st.current = i - 1;
        }
        if ui.add_enabled(n > 1, egui::Button::new(tr("Reverse"))).clicked() {
            st.spec.datasets.reverse();
            st.current = n - 1 - i;
        }
        if ui.add_enabled(n > 1 && i + 1 < n, egui::Button::new(tr("Down"))).clicked() {
            st.spec.datasets.swap(i, i + 1);
            st.current = i + 1;
        }
        if ui.add_enabled(n > 1 && i + 1 < n, egui::Button::new(tr("Last"))).clicked() {
            let d = st.spec.datasets.remove(i);
            st.spec.datasets.push(d);
            st.current = n - 1;
        }
    });
}

/// Toggle, format-jump, and remove controls for fitted curves attached to the graph.
fn datasets_curves_section(ui: &mut egui::Ui, app: &App, st: &mut FormatGraphState) {
    if st.spec.curves.is_empty() {
        return;
    }
    section(ui, "Fitted curves");
    let mut remove = None;
    let mut format = None;
    egui::Grid::new("fg_curves").num_columns(3).spacing([12.0, 4.0]).show(ui, |ui| {
        for k in 0..st.spec.curves.len() {
            let name = curve_name(app, &st.spec, k);
            ui.checkbox(&mut st.spec.curves[k].line.show, name);
            if ui.button(tr("Format…")).clicked() {
                format = Some(k);
            }
            if ui.button(tr("Remove")).clicked() {
                remove = Some(k);
            }
            ui.end_row();
        }
    });
    if let Some(k) = format {
        st.curve = Some(k);
        st.tab = GraphTab::Appearance;
    }
    if let Some(k) = remove {
        st.spec.curves.remove(k);
        st.curve = None;
    }
}

/// Renders the Graph Settings tab: whole-graph layout, palette, legend, and kind-specific options.
pub(super) fn settings_tab(ui: &mut egui::Ui, _app: &mut App, st: &mut FormatGraphState) {
    settings_graph_section(ui, &mut st.spec);
    settings_legend_section(ui, &mut st.spec);
    settings_kind_section(ui, &mut st.spec);
}

/// Orientation, bar width, scatter spread, whiskers, identity line, and color scheme.
fn settings_graph_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    let kind = s.kind;
    section(ui, "Graph");
    egui::Grid::new("fg_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        if kind.is_categorical() && kind.has_axes() {
            ui.label(tr("Orientation:"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut s.orientation, Orientation::Vertical, tr("Vertical"));
                ui.radio_value(&mut s.orientation, Orientation::Horizontal, tr("Horizontal"));
            });
            ui.end_row();
            ui.label(tr("Width of bars and groups:"));
            ui.add(egui::Slider::new(&mut s.bar_width, 0.1..=1.0).show_value(true));
            ui.end_row();
            ui.label(tr("Individual points:"));
            ui.checkbox(&mut s.show_points, tr("Show the values over bars and boxes"));
            ui.end_row();
        }
        // The points of the scatter plots, and the values shown over bars, boxes and violins.
        if matches!(
            kind,
            GraphKind::ColumnScatter
                | GraphKind::ColumnScatterBar
                | GraphKind::ColumnRaincloud
                | GraphKind::NestedSuperPlot
                | GraphKind::GroupedScatter
                | GraphKind::ColumnEstimation
        ) || (kind.is_categorical() && s.show_points)
        {
            ui.label(tr("Scatter appearance:"));
            crate::theme::combo_box("fg_scatter")
                .selected_text(tr(s.scatter_style.label()))
                .show_ui(ui, |ui| {
                    for st in ScatterStyle::ALL {
                        ui.selectable_value(&mut s.scatter_style, st, tr(st.label()));
                    }
                });
            ui.end_row();
        }
        if matches!(
            kind,
            GraphKind::ColumnBox
                | GraphKind::GroupedBox
                | GraphKind::ColumnBoxViolin
                | GraphKind::ColumnRaincloud
        ) {
            ui.label(tr("Whiskers:"));
            crate::theme::combo_box("fg_whisk").selected_text(tr(s.whiskers.label())).show_ui(
                ui,
                |ui| {
                    for w in Whiskers::ALL {
                        ui.selectable_value(&mut s.whiskers, w, tr(w.label()));
                    }
                },
            );
            ui.end_row();
        }
        if matches!(kind, GraphKind::XyPoints | GraphKind::XyPointsLines | GraphKind::XyLines) {
            ui.label(tr("Y = X line:"));
            ui.checkbox(&mut s.identity_line, tr("Show the line Y = X"));
            ui.end_row();
        }
        ui.label(tr("Palette:"));
        crate::theme::combo_box("fg_scheme").selected_text(&s.color_scheme).show_ui(ui, |ui| {
            for sc in variance_engine::core::style::builtin_schemes() {
                if ui.selectable_label(s.color_scheme == sc.name, &sc.name).clicked() {
                    s.apply_color_scheme(&sc);
                }
            }
        });
        ui.end_row();
    });
}

/// Legend visibility, anchor position, border, and entry ordering controls.
fn settings_legend_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    section(ui, "Legend");
    egui::Grid::new("fg_legend").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Legend:"));
        ui.checkbox(&mut s.legend.show, tr("Show the legend"));
        ui.end_row();
        ui.label(tr("Position:"));
        let label = |p: LegendPosition| match p {
            LegendPosition::Right => "Right",
            LegendPosition::InsideTopRight => "Inside, top right",
            LegendPosition::InsideTopLeft => "Inside, top left",
            LegendPosition::Bottom => "Below",
        };
        let before = s.legend.position;
        crate::theme::combo_box("fg_legpos").selected_text(tr(label(s.legend.position))).show_ui(
            ui,
            |ui| {
                for p in [
                    LegendPosition::Right,
                    LegendPosition::InsideTopRight,
                    LegendPosition::InsideTopLeft,
                    LegendPosition::Bottom,
                ] {
                    ui.selectable_value(&mut s.legend.position, p, tr(label(p)));
                }
            },
        );
        if s.legend.position != before {
            s.legend.offset = (0.0, 0.0);
        }
        ui.end_row();
        ui.label(tr("Options:"));
        ui.horizontal(|ui| {
            ui.checkbox(&mut s.legend.border, tr("Border"));
            ui.checkbox(&mut s.legend.reverse, tr("Reverse order"));
        });
        ui.end_row();
    });
}

/// Heat map and pie/donut specific settings sections.
fn settings_kind_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    match s.kind {
        GraphKind::GroupedHeatmap | GraphKind::MvHeatmap => {
            section(ui, "Heat map");
            egui::Grid::new("fg_heat").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Colors:"));
                let mut cmap = s.heatmap.effective_colormap(s.kind == GraphKind::MvHeatmap);
                crate::theme::combo_box("fg_cmap").selected_text(tr(cmap.label())).show_ui(
                    ui,
                    |ui| {
                        for c in ColorMap::ALL {
                            if ui.selectable_value(&mut cmap, c, tr(c.label())).clicked() {
                                s.heatmap.choose_colormap(c);
                            }
                        }
                    },
                );
                ui.end_row();
                ui.label(tr("Cells:"));
                ui.horizontal(|ui| {
                    ui.checkbox(&mut s.heatmap.show_values, tr("Show values"));
                    ui.checkbox(&mut s.heatmap.cell_borders, tr("Cell borders"));
                });
                ui.end_row();
            });
        }
        GraphKind::Pie | GraphKind::Donut => {
            section(ui, "Pie");
            egui::Grid::new("fg_pie").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                if s.kind == GraphKind::Donut {
                    ui.label(tr("Hole:"));
                    ui.add(egui::Slider::new(&mut s.pie.hole, 0.05..=0.9));
                    ui.end_row();
                }
                ui.label(tr("Start angle:"));
                ui.add(egui::Slider::new(&mut s.pie.start_angle, 0.0..=360.0).suffix("°"));
                ui.end_row();
                ui.label(tr("Labels:"));
                ui.checkbox(&mut s.pie.show_percent, tr("Show percentages"));
                ui.end_row();
            });
        }
        _ => {}
    }
}

/// Labels on bars, and the annotations added from analyses (comparisons, letters, number at
/// risk).
pub(super) fn annotations_tab(ui: &mut egui::Ui, _app: &mut App, st: &mut FormatGraphState) {
    bar_labels_section(ui, &mut st.spec);
    analysis_annotations_section(ui, &mut st.spec);
}

/// Controls for numeric/count labels drawn on bar graphs.
fn bar_labels_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    let fg = s.foreground;
    section(ui, "Labels on bars");
    let bars = matches!(
        s.kind,
        GraphKind::ColumnBar
            | GraphKind::ColumnScatterBar
            | GraphKind::GroupedInterleaved
            | GraphKind::GroupedSeparated
            | GraphKind::GroupedStacked
    );
    if !bars {
        ui.label(
            egui::RichText::new(tr(
                "Labels go on bar graphs: column bars, interleaved, separated or stacked bars.",
            ))
            .weak(),
        );
    }
    ui.add_enabled_ui(bars, |ui| {
        let mut on = s.bar_labels.is_some();
        if ui.checkbox(&mut on, tr("Show labels on the bars")).changed() {
            s.bar_labels = on.then(BarLabels::default);
        }
        let Some(l) = s.bar_labels.as_mut() else { return };
        egui::Grid::new("fg_barlabels").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Show:"));
            ui.horizontal(|ui| {
                ui.checkbox(&mut l.value, tr("Value plotted"));
                ui.checkbox(&mut l.count, tr("Number of values (n)"));
            });
            ui.end_row();
            ui.label(tr("Decimals:"));
            crate::theme::combo_box("fg_bl_dec")
                .selected_text(
                    l.decimals.map_or_else(|| tr("Automatic").into_owned(), |d| d.to_string()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut l.decimals, None, tr("Automatic"));
                    for d in 0..=6u8 {
                        ui.selectable_value(&mut l.decimals, Some(d), d.to_string());
                    }
                });
            ui.end_row();
            ui.label(tr("Prefix and suffix:"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut l.prefix)
                        .desired_width(70.0)
                        .hint_text(tr("prefix")),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut l.suffix)
                        .desired_width(70.0)
                        .hint_text(tr("suffix")),
                );
                ui.checkbox(&mut l.thousands, tr("Thousands separator"));
            });
            ui.end_row();
            ui.label(tr("Font:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut l.font_size).range(4.0..=36.0).suffix(" pt"));
                auto_color(ui, &mut l.color, fg);
            });
            ui.end_row();
            ui.label(tr("Direction:"));
            ui.horizontal(|ui| {
                // Same words in French, masculine after « Sens » (`tr` gives the feminine forms
                // of the bar orientation), so they are not translated.
                ui.radio_value(&mut l.vertical, false, "Horizontal");
                ui.radio_value(&mut l.vertical, true, "Vertical");
            });
            ui.end_row();
            ui.label(tr("Position:"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut l.inside, false, tr("Above the bars"));
                ui.radio_value(&mut l.inside, true, tr("Inside the top of the bars"));
            });
            ui.end_row();
        });
    });
}

/// Controls for significance brackets, compact letter display, and number-at-risk table.
fn analysis_annotations_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    if s.pairwise.is_none() && s.letters.is_none() && s.risk_table.is_none() {
        return;
    }
    section(ui, "Annotations from analyses");
    let mut remove = (false, false, false);
    egui::Grid::new("fg_annot").num_columns(3).spacing([12.0, 6.0]).show(ui, |ui| {
        if let Some(pw) = s.pairwise.as_mut() {
            ui.label(tr("Significance brackets:"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut pw.label, PairwiseLabel::Asterisks, tr("Asterisks"));
                ui.radio_value(&mut pw.label, PairwiseLabel::PValues, tr("P values"));
                let mut only = pw.threshold.is_some();
                if ui.checkbox(&mut only, tr("only P ≤")).changed() {
                    pw.threshold = only.then_some(0.05);
                }
                if let Some(t) = pw.threshold.as_mut() {
                    ui.add(egui::DragValue::new(t).range(0.0..=1.0).speed(0.001));
                }
                ui.add(egui::DragValue::new(&mut pw.font_size).range(4.0..=36.0).suffix(" pt"));
            });
            remove.0 = ui.button(tr("Remove")).clicked();
            ui.end_row();
        }
        if let Some(l) = s.letters.as_mut() {
            ui.label(tr("Compact letter display:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut l.font_size).range(4.0..=36.0).suffix(" pt"));
                ui.checkbox(&mut l.outside, tr("Above the plot area"));
                crate::theme::combo_box("fg_letters_case")
                    .selected_text(tr(match l.style {
                        LetterCase::Lower => "a, b, c",
                        LetterCase::Upper => "A, B, C",
                        LetterCase::Numbers => "1, 2, 3",
                    }))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut l.style, LetterCase::Lower, "a, b, c");
                        ui.selectable_value(&mut l.style, LetterCase::Upper, "A, B, C");
                        ui.selectable_value(&mut l.style, LetterCase::Numbers, "1, 2, 3");
                    });
            });
            remove.1 = ui.button(tr("Remove")).clicked();
            ui.end_row();
        }
        if let Some(r) = s.risk_table.as_mut() {
            ui.label(tr("Number at risk:"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut r.font_size).range(4.0..=36.0).suffix(" pt"));
                ui.checkbox(&mut r.show_title, tr("Title"));
                ui.checkbox(&mut r.color_rows, tr("Group colors"));
                ui.checkbox(&mut r.separators, tr("Separators"));
                ui.checkbox(&mut r.border, tr("Border"));
            });
            remove.2 = ui.button(tr("Remove")).clicked();
            ui.end_row();
        }
    });
    if remove.0 {
        s.pairwise = None;
    }
    if remove.1 {
        s.letters = None;
    }
    if remove.2 {
        s.risk_table = None;
    }
}
