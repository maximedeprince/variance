//! Settings of the graphs that are not drawn data set by data set: the variables of a bubble
//! plot, the colors of a heat map, the parts of a pie, the estimates of a forest plot, the
//! color of a dendrogram. The Format Graph dialog and the Inspector show the same controls.

use crate::format::{auto_color, color_edit};
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::graph::{Axis, GraphKind, GraphSpec, Setting};
use variance_engine::core::style::{ColorMap, ColorScheme, builtin_schemes};
use variance_engine::core::table::{DataTable, VariableType, letter};

/// Whether the graph has its own settings instead of a format for each data set.
pub(crate) fn has_own_settings(kind: GraphKind) -> bool {
    kind.is_heat_map()
        || kind.is_parts()
        || matches!(kind, GraphKind::Bubble | GraphKind::Forest | GraphKind::Dendrogram)
}

/// Whether the palette is one of these settings: it colors the groups of a bubble plot and the
/// parts of a whole.
pub(crate) fn offers_palette(kind: GraphKind) -> bool {
    kind.is_parts() || kind == GraphKind::Bubble
}

/// The settings of a graph of these kinds: `t` is its table, `palette` its colors. With
/// `choose_palette`, those that take their colors from the palette also offer another one.
pub(crate) fn own_settings(
    ui: &mut egui::Ui,
    t: &DataTable,
    palette: &ColorScheme,
    s: &mut GraphSpec,
    choose_palette: bool,
) {
    egui::Grid::new("own_settings").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        match s.kind {
            GraphKind::Bubble => bubble(ui, t, palette, s),
            GraphKind::Forest => forest(ui, palette, s),
            GraphKind::Dendrogram => {
                ui.label(tr("Color of lines and texts:"));
                color_edit(ui, &mut s.foreground);
                ui.end_row();
            }
            k if k.is_heat_map() => heat_map(ui, s),
            _ => parts(ui, t, s),
        }
        if choose_palette && offers_palette(s.kind) {
            palette_row(ui, s);
        }
    });
}

/// Name of a variable, or of a data set, in the lists.
fn name_of(t: &DataTable, d: usize) -> String {
    match t.datasets.get(d) {
        Some(set) if !set.title.is_empty() => format!("{}: {}", letter(d), set.title),
        _ => letter(d),
    }
}

/// Whether the variable `d` has numbers to place or to measure.
fn has_numbers(t: &DataTable, d: usize) -> bool {
    (0..t.used_rows()).any(|r| t.value(d, 0, r).is_some())
}

/// The variables of a bubble plot, and the outlines of its groups.
fn bubble(ui: &mut egui::Ui, t: &DataTable, palette: &ColorScheme, s: &mut GraphSpec) {
    ui.label(tr("X axis:"));
    axis_variable(ui, "own_x", t, &mut s.bubble.x, &mut s.x_axis);
    ui.end_row();
    ui.label(tr("Y axis:"));
    axis_variable(ui, "own_y", t, &mut s.bubble.y, &mut s.y_axis);
    ui.end_row();
    ui.label(tr("Color:"));
    ui.horizontal(|ui| {
        optional_variable(ui, "own_color", t, &mut s.bubble.color, |_| true);
        // Without a variable, every bubble has the same color.
        if s.uses(Setting::Color)
            && let Some(d) = s.datasets.first_mut()
        {
            auto_color(ui, &mut d.format.color, palette.color(0));
        }
    });
    ui.end_row();
    ui.label(tr("Size:"));
    optional_variable(ui, "own_size", t, &mut s.bubble.size, |d| has_numbers(t, d));
    ui.end_row();
    ui.label(tr("Labels:"));
    optional_variable(ui, "own_label", t, &mut s.bubble.label, |_| true);
    ui.end_row();
    ui.label(tr("Groups:"));
    ui.vertical(|ui| {
        ui.checkbox(&mut s.bubble.ellipses, tr("95% confidence ellipses"));
        ui.checkbox(&mut s.bubble.hulls, tr("Convex hulls"));
    });
    ui.end_row();
}

/// The variable plotted on an axis.
fn axis_variable(
    ui: &mut egui::Ui,
    id: &str,
    t: &DataTable,
    variable: &mut usize,
    axis: &mut Axis,
) {
    let before = *variable;
    crate::theme::combo_box(id).width(200.0).selected_text(name_of(t, before)).show_ui(ui, |ui| {
        for d in (0..t.datasets.len()).filter(|&d| has_numbers(t, d)) {
            ui.selectable_value(variable, d, name_of(t, d));
        }
    });
    if *variable != before {
        show_variable(axis, t, before, *variable);
    }
}

/// An axis that showed the variable `before` shows `after`: it takes its range, and its name
/// as a title, unless the title says something else than the variable it replaces.
fn show_variable(axis: &mut Axis, t: &DataTable, before: usize, after: usize) {
    let title = |d: usize| t.datasets.get(d).map_or("", |set| set.title.as_str());
    let (old, new) = (title(before), title(after));
    if axis.title.is_empty() || (!old.is_empty() && axis.title.starts_with(old)) {
        axis.title = new.to_string();
    }
    // The range, the ticks and the breaks were set for the values of the other variable.
    axis.auto_range = true;
    axis.major = None;
    axis.gap = None;
    axis.gap2 = None;
}

/// A variable that a bubble plot may do without.
fn optional_variable(
    ui: &mut egui::Ui,
    id: &str,
    t: &DataTable,
    variable: &mut Option<usize>,
    fits: impl Fn(usize) -> bool,
) {
    let text = variable.map_or_else(|| tr("(none)").into_owned(), |d| name_of(t, d));
    crate::theme::combo_box(id).width(200.0).selected_text(text).show_ui(ui, |ui| {
        ui.selectable_value(variable, None, tr("(none)"));
        for d in (0..t.datasets.len()).filter(|&d| fits(d)) {
            ui.selectable_value(variable, Some(d), name_of(t, d));
        }
    });
}

/// The colors and the cells of a heat map.
fn heat_map(ui: &mut egui::Ui, s: &mut GraphSpec) {
    let of_variables = s.kind == GraphKind::MvHeatmap;
    ui.label(tr("Colors:"));
    let mut map = s.heatmap.effective_colormap(of_variables);
    crate::theme::combo_box("own_colors").width(200.0).selected_text(tr(map.label())).show_ui(
        ui,
        |ui| {
            for c in ColorMap::ALL {
                if ui.selectable_value(&mut map, c, tr(c.label())).clicked() {
                    s.heatmap.choose_colormap(c);
                }
            }
        },
    );
    ui.end_row();
    ui.label(tr("Cells:"));
    ui.vertical(|ui| {
        ui.checkbox(&mut s.heatmap.show_values, tr("Show values"));
        ui.checkbox(&mut s.heatmap.cell_borders, tr("Cell borders"));
        if of_variables {
            ui.checkbox(
                &mut s.heatmap.dendrograms,
                tr("Dendrogram (hierarchical clustering of rows)"),
            );
        }
    });
    ui.end_row();
}

/// The data set whose parts are shown, and the look of a pie or a donut.
fn parts(ui: &mut egui::Ui, t: &DataTable, s: &mut GraphSpec) {
    if t.datasets.len() > 1 {
        ui.label(tr("Data set:"));
        let shown = s.parts_shown();
        let mut chosen = shown;
        crate::theme::combo_box("own_parts").width(200.0).selected_text(name_of(t, shown)).show_ui(
            ui,
            |ui| {
                for d in 0..t.datasets.len() {
                    ui.selectable_value(&mut chosen, d, name_of(t, d));
                }
            },
        );
        if chosen != shown {
            s.show_parts(chosen);
        }
        ui.end_row();
    }
    if s.kind == GraphKind::Donut {
        ui.label(tr("Hole:"));
        ui.add(egui::Slider::new(&mut s.pie.hole, 0.05..=0.9));
        ui.end_row();
    }
    if matches!(s.kind, GraphKind::Pie | GraphKind::Donut) {
        ui.label(tr("Start angle:"));
        ui.add(egui::Slider::new(&mut s.pie.start_angle, 0.0..=360.0).suffix("°"));
        ui.end_row();
        ui.label(tr("Labels:"));
        ui.checkbox(&mut s.pie.show_percent, tr("Show percentages"));
        ui.end_row();
    }
}

/// The estimates of a forest plot.
fn forest(ui: &mut egui::Ui, palette: &ColorScheme, s: &mut GraphSpec) {
    let Some(d) = s.datasets.first_mut() else { return };
    ui.label(tr("Color:"));
    auto_color(ui, &mut d.format.color, palette.color(0));
    ui.end_row();
    ui.label(tr("Size:"));
    ui.add(
        egui::DragValue::new(&mut d.format.symbol_size).range(0.0..=30.0).speed(0.2).suffix(" pt"),
    );
    ui.end_row();
}

/// The palette of the graph, a row of a grid.
pub(crate) fn palette_row(ui: &mut egui::Ui, s: &mut GraphSpec) {
    ui.label(tr("Palette:"));
    let shown = tr(&s.color_scheme).into_owned();
    crate::theme::combo_box("fg_scheme").selected_text(shown).show_ui(ui, |ui| {
        for sc in builtin_schemes() {
            if ui.selectable_label(s.color_scheme == sc.name, tr(&sc.name)).clicked() {
                s.apply_color_scheme(&sc);
            }
        }
    });
    ui.end_row();
}

/// Whether `d` is a variable of categories, whose levels the legend lists one by one.
fn of_categories(t: &DataTable, d: usize) -> bool {
    d < t.datasets.len() && t.variable_type(d) == VariableType::Categorical
}

/// Whether the legend has entries, with a place, a border and an order. That of a bubble plot
/// lists the levels of a categorical variable; the scale of a numeric one stays on the right.
pub(crate) fn legend_has_entries(t: Option<&DataTable>, s: &GraphSpec) -> bool {
    s.uses(Setting::LegendLayout)
        && (s.kind != GraphKind::Bubble
            || t.zip(s.bubble.color).is_some_and(|(t, c)| of_categories(t, c)))
}

/// What the legend of a bubble plot shows of its colors and of its sizes, in rows of a grid.
pub(crate) fn bubble_legend(ui: &mut egui::Ui, t: &DataTable, s: &mut GraphSpec) {
    let b = &mut s.bubble;
    if let Some(c) = b.color {
        ui.label(tr("Colors:"));
        ui.vertical(|ui| {
            ui.checkbox(&mut b.color_legend, tr("Show in the legend"));
            // The levels of a categorical variable follow the order of the legend.
            if !of_categories(t, c) {
                ui.checkbox(&mut b.reverse_color_legend, tr("Reverse order"));
            }
        });
        ui.end_row();
    }
    if b.size.is_some() {
        ui.label(tr("Sizes:"));
        ui.vertical(|ui| {
            ui.checkbox(&mut b.size_legend, tr("Show in the legend"));
            ui.checkbox(&mut b.reverse_size_legend, tr("Reverse order"));
        });
        ui.end_row();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_engine::core::table::{TableKind, YFormat};

    #[test]
    fn an_axis_takes_the_name_and_the_range_of_its_variable() {
        let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 2, 3);
        t.datasets[0].title = "Height".into();
        t.datasets[1].title = "Age".into();
        let axis = |title: &str| Axis {
            title: title.into(),
            auto_range: false,
            major: Some(0.1),
            ..Axis::default()
        };
        // No title, that of the variable, or that of the variable with its unit.
        for title in ["", "Height", "Height (m)"] {
            let mut a = axis(title);
            show_variable(&mut a, &t, 0, 1);
            assert_eq!((a.title.as_str(), a.auto_range, a.major), ("Age", true, None), "{title}");
        }
        let mut a = axis("Taille");
        show_variable(&mut a, &t, 0, 1);
        assert_eq!((a.title.as_str(), a.auto_range), ("Taille", true));
    }
}
