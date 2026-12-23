//! Tab contents of the Format Axes dialog: frame and origin, individual axis scale/ticks,
//! and graph/axis titles and fonts.

use super::{FontEdit, FontTarget, FormatAxesState, axis_of, font_of};
use crate::app::App;
use crate::format::{color_edit, length, section, unit};
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::graph::{
    Axis, AxisGap, AxisScale, BreakStyle, ExtraTick, FrameStyle, GraphSpec, Setting, TickDirection,
    YAxisSide,
};
use variance_engine::core::style::{Color, LineDash};
use variance_engine::render::RenderOptions;

/// Metadata identifying the axis currently edited by [`axis_tab`].
#[derive(Clone, Copy)]
pub(super) struct AxisInfo {
    /// Display letter (`"X"` or `"Y"`) used in labels and widget salt keys.
    pub(super) letter: &'static str,
    /// Whether the axis carries numeric values rather than evenly spaced categories.
    pub(super) numeric: bool,
    /// `true` for the X and left Y axes, `false` for the second (right) Y axis.
    pub(super) left: bool,
    /// Current rendered range of the axis, used to initialize manual bounds when adding breaks.
    pub(super) shown: Option<(f64, f64)>,
}

/// Renders the Frame and Crossing tab.
pub(super) fn frame_tab(ui: &mut egui::Ui, app: &mut App, st: &mut FormatAxesState) {
    let (factor, unit_name) = unit(app);
    let axes = st.spec.kind.has_axes();
    frame_size_section(ui, &mut st.spec, factor, unit_name);
    frame_colors_section(ui, &mut st.spec);
    if !axes {
        return;
    }
    section(ui, "Frame and Grid Lines");
    ui.horizontal_top(|ui| {
        frame_preview(ui, app, &st.spec);
        ui.add_space(12.0);
        frame_grid_controls(ui, &mut st.spec);
    });
    frame_origin_section(ui, &mut st.spec);
}

/// Plot area dimensions, aspect-ratio presets, and scientific journal figure presets.
fn frame_size_section(ui: &mut egui::Ui, s: &mut GraphSpec, factor: f32, unit_name: &str) {
    section(ui, "Plot area size");
    let axes = s.kind.has_axes();
    egui::Grid::new("fa_size").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(tr(if axes { "X axis length:" } else { "Width:" }));
        length(ui, &mut s.width, factor, unit_name, (40.0, 2000.0));
        ui.label(tr("Shape:"));
        let shapes = [
            ("Square", 1.0f32),
            ("Wide (4:3)", 0.75),
            ("Very wide (16:9)", 9.0 / 16.0),
            ("Tall (3:4)", 4.0 / 3.0),
        ];
        crate::theme::combo_box("fa_shape").selected_text(tr("Choose…")).show_ui(ui, |ui| {
            for (label, ratio) in shapes {
                if ui.selectable_label(false, tr(label)).clicked() {
                    s.height = (s.width * ratio).clamp(40.0, 2000.0);
                }
            }
        });
        ui.end_row();
        ui.label(tr(if axes { "Y axis length:" } else { "Height:" }));
        length(ui, &mut s.height, factor, unit_name, (40.0, 2000.0));
        ui.label(tr("Journal preset:"));
        crate::theme::combo_box("fa_journal")
            .width(210.0)
            .selected_text(tr("Apply preset…"))
            .show_ui(ui, |ui| {
                for preset in variance_engine::core::layout::JournalPreset::ALL {
                    if ui.selectable_label(false, tr(preset.label)).clicked() {
                        preset.apply_to_graph(s);
                    }
                }
            });
        ui.end_row();
    });
}

/// Axis stroke width and foreground/background color controls.
fn frame_colors_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    let axes = s.kind.has_axes();
    section(ui, if axes { "Axes: thickness and color" } else { "Colors" });
    egui::Grid::new("fa_colors").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
        if axes {
            ui.label(tr("Thickness of axes:"));
            crate::theme::combo_box("fa_thick")
                .selected_text(format!("{} pt", s.axis_width))
                .show_ui(ui, |ui| {
                    for w in [0.25f32, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0] {
                        ui.selectable_value(&mut s.axis_width, w, format!("{w} pt"));
                    }
                });
        }
        ui.label(tr("Plot area color:"));
        ui.horizontal(|ui| {
            let mut filled = s.plot_background.is_some();
            if ui.checkbox(&mut filled, "").changed() {
                s.plot_background = filled.then_some(Color::rgb(245, 245, 245));
            }
            if let Some(c) = s.plot_background.as_mut() {
                color_edit(ui, c);
            } else {
                ui.label(egui::RichText::new(tr("transparent")).weak());
            }
        });
        ui.end_row();
        ui.label(tr(if axes { "Color of axes and texts:" } else { "Color of lines and texts:" }));
        color_edit(ui, &mut s.foreground);
        ui.label(tr("Page background:"));
        color_edit(ui, &mut s.background);
        ui.end_row();
    });
}

/// Live thumbnail preview of the graph inside the Frame tab.
fn frame_preview(ui: &mut egui::Ui, app: &App, spec: &GraphSpec) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(230.0, 170.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 3.0, egui::Color32::WHITE);
    ui.painter().rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(0.7, crate::theme::ui_palette(ui).border_strong),
        egui::StrokeKind::Inside,
    );
    let dl = variance_engine::render::graph::render_spec(
        &app.session.project,
        spec,
        RenderOptions::default(),
    );
    let inner = rect.shrink(6.0);
    let zoom = (inner.width() / dl.width.max(1.0)).min(inner.height() / dl.height.max(1.0));
    let size = egui::vec2(dl.width * zoom, dl.height * zoom);
    crate::paint::paint(
        &ui.painter().with_clip_rect(inner),
        &dl,
        inner.center() - size / 2.0,
        zoom,
        &[],
    );
}

/// Combo box toggling X and/or Y grid lines together.
fn grid_combo(ui: &mut egui::Ui, id: &str, x: &mut bool, y: &mut bool) {
    let current = match (*x, *y) {
        (false, false) => "None",
        (false, true) => "Horizontal (Y)",
        (true, false) => "Vertical (X)",
        (true, true) => "Both",
    };
    crate::theme::combo_box(id).width(200.0).selected_text(tr(current)).show_ui(ui, |ui| {
        for (label, vx, vy) in [
            ("None", false, false),
            ("Horizontal (Y)", false, true),
            ("Vertical (X)", true, false),
            ("Both", true, true),
        ] {
            if ui.selectable_label(current == label, tr(label)).clicked() {
                *x = vx;
                *y = vy;
            }
        }
    });
}

/// Frame style, axis visibility, major/minor grid toggles, and grid stroke styling.
fn frame_grid_controls(ui: &mut egui::Ui, s: &mut GraphSpec) {
    egui::Grid::new("fa_frame").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
        ui.label(tr("Frame style:"));
        crate::theme::combo_box("fa_fstyle")
            .width(200.0)
            .selected_text(tr(match s.frame {
                FrameStyle::Axes => "No frame (X and Y axes)",
                FrameStyle::OffsetAxes => "Offset X and Y axes",
                FrameStyle::Frame => "Plain frame",
                FrameStyle::FrameWithTicks => "Frame with ticks",
            }))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.frame, FrameStyle::Axes, tr("No frame (X and Y axes)"));
                ui.selectable_value(
                    &mut s.frame,
                    FrameStyle::OffsetAxes,
                    tr("Offset X and Y axes"),
                );
                ui.selectable_value(&mut s.frame, FrameStyle::Frame, tr("Plain frame"));
                ui.selectable_value(
                    &mut s.frame,
                    FrameStyle::FrameWithTicks,
                    tr("Frame with ticks"),
                );
            });
        ui.end_row();
        ui.label(tr("Hide axes:"));
        let current = match (s.x_axis.visible, s.y_axis.visible) {
            (true, true) => "Show X and Y",
            (false, true) => "Hide X",
            (true, false) => "Hide Y",
            (false, false) => "Hide X and Y",
        };
        crate::theme::combo_box("fa_hide").width(200.0).selected_text(tr(current)).show_ui(
            ui,
            |ui| {
                for (label, x, y) in [
                    ("Show X and Y", true, true),
                    ("Hide X", false, true),
                    ("Hide Y", true, false),
                    ("Hide X and Y", false, false),
                ] {
                    if ui.selectable_label(current == label, tr(label)).clicked() {
                        s.x_axis.visible = x;
                        s.y_axis.visible = y;
                    }
                }
            },
        );
        ui.end_row();
        ui.label(tr("Major grid:"));
        {
            let (mut x, mut y) = (s.x_axis.grid, s.y_axis.grid);
            grid_combo(ui, "fa_major", &mut x, &mut y);
            s.x_axis.grid = x;
            s.y_axis.grid = y;
        }
        ui.end_row();
        ui.label(tr("Minor grid:"));
        {
            let (mut x, mut y) = (s.x_axis.minor_grid, s.y_axis.minor_grid);
            grid_combo(ui, "fa_minor", &mut x, &mut y);
            s.x_axis.minor_grid = x;
            s.y_axis.minor_grid = y;
        }
        ui.end_row();
        // Color, thickness and pattern of the grid lines.
        ui.label(tr("Grid lines:"));
        ui.horizontal(|ui| {
            let g = &mut s.grid_style;
            let mut auto = g.color.is_none();
            if ui.checkbox(&mut auto, "Auto").changed() {
                g.color = (!auto).then_some(Color::rgb(200, 200, 200));
            }
            if let Some(c) = g.color.as_mut() {
                color_edit(ui, c);
            }
            crate::theme::combo_box("fa_gridw")
                .width(64.0)
                .selected_text(format!("{} pt", g.width))
                .show_ui(ui, |ui| {
                    for w in [0.25f32, 0.5, 0.75, 1.0, 1.5, 2.0] {
                        ui.selectable_value(&mut g.width, w, format!("{w} pt"));
                    }
                });
            crate::theme::combo_box("fa_gridd")
                .width(90.0)
                .selected_text(tr(g.dash.label()))
                .show_ui(ui, |ui| {
                    for d in LineDash::ALL {
                        ui.selectable_value(&mut g.dash, d, tr(d.label()));
                    }
                });
        });
        ui.end_row();
    });
}

/// Controls where the X and Y axes cross each other.
fn frame_origin_section(ui: &mut egui::Ui, s: &mut GraphSpec) {
    section(ui, "Origin");
    let categorical = s.kind.is_categorical();
    egui::Grid::new("fa_origin").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.label(tr("X axis:"));
        ui.horizontal(|ui| {
            let mut at = s.x_axis_at.is_some();
            ui.radio_value(&mut at, false, tr("At the bottom"));
            ui.radio_value(&mut at, true, tr("Crosses the Y axis at Y ="));
            if at != s.x_axis_at.is_some() {
                s.x_axis_at = at.then_some(0.0);
            }
            if let Some(v) = s.x_axis_at.as_mut() {
                ui.add(egui::DragValue::new(v).speed(0.1));
            }
        });
        ui.end_row();
        ui.label(tr("Y axis:"));
        ui.add_enabled_ui(!categorical, |ui| {
            ui.horizontal(|ui| {
                let mut at = s.y_axis_at.is_some();
                ui.radio_value(&mut at, false, tr("At the left"));
                ui.radio_value(&mut at, true, tr("Crosses the X axis at X ="));
                if at != s.y_axis_at.is_some() {
                    s.y_axis_at = at.then_some(0.0);
                }
                if let Some(v) = s.y_axis_at.as_mut() {
                    ui.add(egui::DragValue::new(v).speed(0.1));
                }
            });
        })
        .response
        .on_disabled_hover_text(tr("The X axis of this graph shows categories"));
        ui.end_row();
    });
}

/// Tab of one axis: breaks/direction, scale, range, ticks, regular spacing, and extra ticks.
pub(super) fn axis_tab(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    axis_breaks_row(ui, a, info);
    if info.numeric {
        ui.checkbox(&mut a.auto_range, tr("Automatic range and tick spacing"));
    }
    axis_range_section(ui, a, info);
    axis_ticks_section(ui, a, info);
    axis_regular_ticks_section(ui, a, info);
    axis_extra_ticks_section(ui, a, info);
}

/// Segment count / reverse direction and scale pickers at the top of an axis tab.
fn axis_breaks_row(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    ui.horizontal(|ui| {
        ui.label(tr("Breaks and direction:"));
        let segments = if a.gap.is_none() {
            1
        } else if a.gap2.is_some() {
            3
        } else {
            2
        };
        let current = match (segments, a.reverse) {
            (1, false) => "Standard",
            (1, true) => "Reverse",
            (2, false) => "Two segments",
            (2, true) => "Two segments, reversed",
            (_, false) => "Three segments",
            (_, true) => "Three segments, reversed",
        };
        ui.add_enabled_ui(info.numeric, |ui| {
            crate::theme::combo_box(("fa_dir", info.letter, info.left))
                .width(190.0)
                .selected_text(tr(current))
                .show_ui(ui, |ui| {
                    for (label, n, rev) in [
                        ("Standard", 1, false),
                        ("Reverse", 1, true),
                        ("Two segments", 2, false),
                        ("Two segments, reversed", 2, true),
                        ("Three segments", 3, false),
                        ("Three segments, reversed", 3, true),
                    ] {
                        if ui.selectable_label(current == label, tr(label)).clicked() {
                            apply_axis_segments(a, n, rev, info.shown);
                        }
                    }
                });
        });
        ui.add_space(12.0);
        ui.label(tr("Scale:"));
        ui.add_enabled_ui(info.numeric, |ui| {
            crate::theme::combo_box(("fa_scale", info.letter, info.left))
                .width(150.0)
                .selected_text(tr(a.scale.label()))
                .show_ui(ui, |ui| {
                    for s in AxisScale::ALL {
                        ui.selectable_value(&mut a.scale, s, tr(s.label()));
                    }
                });
        });
    });
}

/// Updates an axis's direction and 1/2/3-segment break configuration.
fn apply_axis_segments(a: &mut Axis, n: u8, rev: bool, shown: Option<(f64, f64)>) {
    a.reverse = rev;
    // Gaps are placed in the range the axis shows, which stops being automatic (it would move
    // the gaps when the data change).
    if n > 1 && a.auto_range {
        if let Some((lo, hi)) = shown {
            a.min = lo;
            a.max = hi;
        }
        a.auto_range = false;
    }
    let at = |f: f64| a.min + (a.max - a.min) * f;
    match n {
        1 => {
            a.gap = None;
            a.gap2 = None;
        }
        2 => {
            if a.gap.is_none() {
                a.gap = Some(AxisGap { from: at(0.3), to: at(0.7), split: 0.5 });
            }
            a.gap2 = None;
        }
        _ => {
            if a.gap.is_none() || a.gap2.is_none() {
                a.gap = Some(AxisGap { from: at(0.2), to: at(0.4), split: 0.33 });
                a.gap2 = Some(AxisGap { from: at(0.6), to: at(0.8), split: 0.67 });
            }
        }
    }
}

/// Range minimum/maximum inputs and segment-gap editors.
fn axis_range_section(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    section(ui, "Range");
    if !info.numeric {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(tr(
                    "The categories are evenly spaced: the range of this axis cannot be changed.",
                ))
                .weak(),
            );
        });
        return;
    }
    ui.add_enabled_ui(!a.auto_range, |ui| {
        egui::Grid::new(("fa_range", info.letter, info.left))
            .num_columns(4)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(tr("Minimum:"));
                ui.add(egui::DragValue::new(&mut a.min).speed(0.1));
                ui.label(tr("Maximum:"));
                ui.add(egui::DragValue::new(&mut a.max).speed(0.1));
                ui.end_row();
            });
    });
    if a.gap.is_some() {
        let three = a.gap2.is_some();
        egui::Grid::new(("fa_gap", info.letter, info.left))
            .num_columns(6)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                // The position of each break along the axis (fraction of its length).
                let gap_row = |ui: &mut egui::Ui, g: &mut AxisGap, label: &str, end: &str| {
                    ui.label(tr(label));
                    ui.add(egui::DragValue::new(&mut g.from).speed(0.1));
                    ui.label(tr("to:"));
                    ui.add(egui::DragValue::new(&mut g.to).speed(0.1));
                    ui.label(tr(end));
                    let mut pct = g.split * 100.0;
                    if ui
                        .add(egui::DragValue::new(&mut pct).range(10.0..=90.0).suffix(" %"))
                        .changed()
                    {
                        g.split = pct / 100.0;
                    }
                    ui.end_row();
                };
                if let Some(g) = a.gap.as_mut() {
                    let label = if three { "First gap from:" } else { "Gap from:" };
                    gap_row(ui, g, label, "First segment ends at:");
                }
                if let Some(g) = a.gap2.as_mut() {
                    gap_row(ui, g, "Second gap from:", "Second segment ends at:");
                }
            });
        ui.horizontal(|ui| {
            ui.label(tr("Break marks:"));
            crate::theme::combo_box(("fa_break", info.letter, info.left))
                .selected_text(tr(a.break_style.label()))
                .show_ui(ui, |ui| {
                    for s in BreakStyle::ALL {
                        ui.selectable_value(&mut a.break_style, s, tr(s.label()));
                    }
                });
        });
    }
}

/// Tick direction, label rotation angle, and tick length controls.
fn axis_ticks_section(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    section(ui, "All ticks");
    egui::Grid::new(("fa_ticks", info.letter, info.left)).num_columns(4).spacing([12.0, 6.0]).show(
        ui,
        |ui| {
            ui.label(tr("Ticks direction:"));
            crate::theme::combo_box(("fa_tdir", info.letter, info.left))
                .selected_text(tr(match a.ticks {
                    TickDirection::Out => "Out",
                    TickDirection::In => "In",
                    TickDirection::Cross => "Crossing",
                    TickDirection::None => "None",
                }))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut a.ticks, TickDirection::Out, tr("Out"));
                    ui.selectable_value(&mut a.ticks, TickDirection::In, tr("In"));
                    ui.selectable_value(&mut a.ticks, TickDirection::Cross, tr("Crossing"));
                    ui.selectable_value(&mut a.ticks, TickDirection::None, tr("None"));
                });
            ui.label(tr("Tick label angle:"));
            crate::theme::combo_box(("fa_angle", info.letter, info.left))
                .selected_text(format!("{}°", a.label_angle))
                .show_ui(ui, |ui| {
                    for v in [0.0f32, 30.0, 45.0, 60.0, 90.0] {
                        ui.selectable_value(&mut a.label_angle, v, format!("{v}°"));
                    }
                });
            ui.end_row();
            ui.label(tr("Ticks length:"));
            let current = if a.tick_length <= 3.0 {
                "Short"
            } else if a.tick_length <= 5.0 {
                "Normal"
            } else if a.tick_length <= 8.0 {
                "Long"
            } else {
                "Very long"
            };
            crate::theme::combo_box(("fa_tlen", info.letter, info.left))
                .selected_text(tr(current))
                .show_ui(ui, |ui| {
                    for (label, v) in
                        [("Short", 3.0f32), ("Normal", 5.0), ("Long", 8.0), ("Very long", 12.0)]
                    {
                        ui.selectable_value(&mut a.tick_length, v, tr(label));
                    }
                });
            ui.end_row();
        },
    );
}

/// Major/minor tick spacing, decimal formatting, prefix/suffix, and log power labels.
fn axis_regular_ticks_section(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    section(ui, "Regularly spaced ticks");
    egui::Grid::new(("fa_reg", info.letter, info.left)).num_columns(4).spacing([12.0, 6.0]).show(
        ui,
        |ui| {
            ui.label(tr("Major tick spacing:"));
            ui.horizontal(|ui| {
                let mut auto = a.major.is_none() || a.auto_range;
                ui.add_enabled_ui(info.numeric && !a.auto_range, |ui| {
                    if ui.checkbox(&mut auto, "auto").changed() {
                        a.major = if auto {
                            None
                        } else {
                            Some(((a.max - a.min) / 5.0).abs().max(1e-12))
                        };
                    }
                    if let Some(m) = a.major.as_mut().filter(|_| !auto) {
                        ui.add(egui::DragValue::new(m).speed(0.1).range(1e-12..=1e12));
                    }
                });
            });
            ui.label(tr("Decimals:"));
            ui.add_enabled_ui(info.numeric, |ui| {
                crate::theme::combo_box(("fa_dec", info.letter, info.left))
                    .selected_text(a.decimals.map_or_else(|| "Auto".to_string(), |d| d.to_string()))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.decimals, None, "Auto");
                        for d in 0u8..=6 {
                            ui.selectable_value(&mut a.decimals, Some(d), d.to_string());
                        }
                    });
            });
            ui.end_row();
            ui.label(tr("Minor ticks:"));
            ui.add_enabled_ui(info.numeric, |ui| {
                crate::theme::combo_box(("fa_minor", info.letter, info.left))
                    .selected_text(if a.minor == 0 {
                        tr("None").into_owned()
                    } else {
                        a.minor.to_string()
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.minor, 0, tr("None"));
                        for m in 1u8..=9 {
                            ui.selectable_value(&mut a.minor, m, m.to_string());
                        }
                    });
            });
            ui.label(tr("Thousands:"));
            ui.add_enabled_ui(info.numeric, |ui| {
                ui.checkbox(&mut a.thousands, tr("Separate thousands (10,000)"));
            });
            ui.end_row();
            ui.label(tr("Prefix:"));
            ui.add_enabled(
                info.numeric,
                egui::TextEdit::singleline(&mut a.prefix).desired_width(70.0),
            );
            ui.label(tr("Suffix:"));
            ui.add_enabled(
                info.numeric,
                egui::TextEdit::singleline(&mut a.suffix).desired_width(70.0),
            );
            ui.end_row();
            if matches!(a.scale, AxisScale::Log10 | AxisScale::Log2) {
                ui.label(tr("Log axis:"));
                ui.checkbox(&mut a.power_labels, tr("Label as powers of 10"));
                ui.end_row();
            }
        },
    );
}

/// Table of user-placed extra ticks and reference grid lines.
fn axis_extra_ticks_section(ui: &mut egui::Ui, a: &mut Axis, info: AxisInfo) {
    section(ui, "Extra ticks and grid lines");
    if !info.numeric {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(tr(
                    "Additional ticks cannot be placed on an axis of categories.",
                ))
                .weak(),
            );
        });
        return;
    }
    let mut remove = None;
    egui::Grid::new(("fa_extra", info.letter, info.left))
        .num_columns(4)
        .striped(true)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            ui.strong(crate::i18n::tr_args("At {} =", &[&info.letter]));
            ui.strong(tr("Line"));
            ui.strong(tr("Text"));
            ui.label("");
            ui.end_row();
            for (i, e) in a.extra.iter_mut().enumerate() {
                ui.add(egui::DragValue::new(&mut e.value).speed(0.1));
                ui.checkbox(&mut e.line, "");
                ui.add(
                    egui::TextEdit::singleline(&mut e.text)
                        .hint_text(tr("the value"))
                        .desired_width(220.0),
                );
                if ui.small_button("✖").on_hover_text(tr("Remove")).clicked() {
                    remove = Some(i);
                }
                ui.end_row();
            }
        });
    if let Some(i) = remove {
        a.extra.remove(i);
    }
    if ui.button(tr("+ Add a tick or a grid line")).clicked() {
        let value = if a.auto_range { 0.0 } else { (a.min + a.max) / 2.0 };
        a.extra.push(ExtraTick {
            value,
            text: String::new(),
            line: true,
            dash: LineDash::default(),
        });
    }
}

/// Renders the Text tab (graph title, axis titles, tick label fonts, and default graph font).
pub(super) fn titles_tab(ui: &mut egui::Ui, app: &mut App, st: &mut FormatAxesState) {
    let (factor, unit_name) = unit(app);
    let mut open_font: Option<FontTarget> = None;
    let s = &mut st.spec;
    let font_button =
        |ui: &mut egui::Ui, enabled: bool, t: FontTarget, open: &mut Option<FontTarget>| {
            if ui.add_enabled(enabled, egui::Button::new(tr("Font…"))).clicked() {
                *open = Some(t);
            }
        };
    section(ui, "Graph title");
    egui::Grid::new("fa_title").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.checkbox(&mut s.show_title, tr("Show graph title"));
        ui.add_enabled_ui(s.show_title, |ui| {
            ui.add_sized([280.0, 22.0], egui::TextEdit::singleline(&mut s.title));
        });
        font_button(ui, s.show_title, FontTarget::Title, &mut open_font);
        ui.end_row();
        ui.label(tr("Distance from top of graph:"));
        let mut top = 8.0 + s.title_offset.1;
        length(ui, &mut top, factor, unit_name, (0.0, 400.0));
        s.title_offset.1 = top - 8.0;
        ui.end_row();
    });
    let axes = s.kind.has_axes();
    let right_used = s.datasets.iter().any(|d| d.format.axis == YAxisSide::Right);
    // The axes of the graph: number, name, whether something is plotted against it.
    let mut rows = vec![(0u8, "X axis", true), (1u8, "Y axis", true)];
    if s.uses(Setting::SecondYAxis) {
        rows.push((2u8, "Second Y axis", right_used));
    }
    if axes {
        section(ui, "Axis titles");
        egui::Grid::new("fa_axis_titles").num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("");
            ui.strong(tr("Title"));
            ui.label("");
            ui.strong(tr("Shift from automatic place"));
            ui.end_row();
            for &(k, label, enabled) in &rows {
                let a = axis_of(s, k);
                ui.label(tr(label));
                ui.add_enabled_ui(enabled, |ui| {
                    ui.add_sized([240.0, 22.0], egui::TextEdit::singleline(&mut a.title));
                });
                font_button(ui, enabled, FontTarget::AxisTitle(k), &mut open_font);
                ui.add_enabled_ui(enabled, |ui| {
                    // X titles move up and down, Y titles left and right.
                    let v = if k == 0 { &mut a.title_offset.1 } else { &mut a.title_offset.0 };
                    length(ui, v, factor, unit_name, (-400.0, 400.0));
                });
                ui.end_row();
            }
        });
    }
    // The color scale of a heat map has its own font.
    let entries = s.uses(Setting::Legend) && !s.kind.is_heat_map();
    if axes || entries {
        section(ui, if axes { "Tick labels" } else { "Legend" });
    }
    egui::Grid::new("fa_numbers").num_columns(3).spacing([12.0, 6.0]).show(ui, |ui| {
        for &(k, _, enabled) in rows.iter().filter(|_| axes) {
            let a = axis_of(s, k);
            ui.label(tr(["X axis:", "Y axis:", "Second Y axis:"][usize::from(k)]));
            font_button(ui, enabled, FontTarget::Numbers(k), &mut open_font);
            let bold_txt = if a.label_font.bold { tr(", bold") } else { "".into() };
            let italic_txt = if a.label_font.italic { tr(", italic") } else { "".into() };
            ui.label(
                egui::RichText::new(format!("{} pt{bold_txt}{italic_txt}", a.font_size)).weak(),
            );
            ui.end_row();
        }
        if entries {
            ui.label(tr("Legend:"));
            font_button(ui, true, FontTarget::Legend, &mut open_font);
            ui.label(egui::RichText::new(format!("{} pt", s.legend.font_size)).weak());
            ui.end_row();
        }
    });
    section(ui, "Font of the graph");
    ui.horizontal(|ui| {
        ui.label(tr("Every text uses, unless its own font says otherwise:"));
        crate::theme::combo_box("fa_family").selected_text(&s.font_family).show_ui(ui, |ui| {
            for &f in variance_engine::render::metrics::GRAPH_FONTS {
                ui.selectable_value(&mut s.font_family, f.to_string(), f);
            }
        });
    });
    if let Some(target) = open_font {
        let (font, size) = font_of(&mut st.spec, target);
        st.font = Some(FontEdit { target, font, size });
    }
}
