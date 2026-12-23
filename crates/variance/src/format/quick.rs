//! Quick formatting from the context menu of a graph: colors, symbols, fills, error bars and
//! lines of a data set, scale and ticks of an axis, size and style of a text.

use crate::app::App;
use crate::icons::Icon;
use crate::menus::widgets::{Leading, action_row, sep, submenu};
use eframe::egui;
use variance_engine::core::SheetId;
use variance_engine::core::graph::{
    Axis, AxisScale, DataSetFormat, ErrorBarStyle, ErrorDirection, GraphSpec, Setting, TextFont,
    TickDirection,
};
use variance_engine::core::style::{Color, FillPattern, LineDash, SymbolShape};

/// Colors offered by the quick formatting menus.
const COLORS: [(&str, Color); 16] = [
    ("Black", Color::rgb(0, 0, 0)),
    ("Dark gray", Color::rgb(0x59, 0x59, 0x59)),
    ("Gray", Color::rgb(0x9E, 0x9E, 0x9E)),
    ("White", Color::rgb(0xFF, 0xFF, 0xFF)),
    ("Red", Color::rgb(0xC0, 0x1E, 0x1E)),
    ("Orange", Color::rgb(0xE0, 0x7B, 0x24)),
    ("Yellow", Color::rgb(0xF2, 0xC2, 0x1B)),
    ("Brown", Color::rgb(0x8C, 0x56, 0x2E)),
    ("Green", Color::rgb(0x1E, 0x8A, 0x46)),
    ("Teal", Color::rgb(0x1A, 0x93, 0x8C)),
    ("Light blue", Color::rgb(0x5B, 0xA4, 0xE6)),
    ("Blue", Color::rgb(0x1F, 0x5F, 0xC8)),
    ("Navy", Color::rgb(0x1B, 0x2F, 0x6E)),
    ("Purple", Color::rgb(0x6E, 0x4B, 0xC1)),
    ("Pink", Color::rgb(0xD9, 0x5B, 0x9A)),
    ("Magenta", Color::rgb(0xB0, 0x2A, 0x9C)),
];

/// Thicknesses offered (points; 0 = none).
const THICKNESS: [(&str, f32); 9] = [
    ("None", 0.0),
    ("0.25 pt", 0.25),
    ("0.5 pt", 0.5),
    ("1 pt", 1.0),
    ("2 pt", 2.0),
    ("3 pt", 3.0),
    ("4 pt", 4.0),
    ("5 pt", 5.0),
    ("6 pt", 6.0),
];

/// Font sizes offered (points).
const FONT_SIZES: [f32; 12] = [6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0];

/// Applies an undoable edit to graph `id`, reporting any error in the status bar.
fn edit(app: &mut App, id: SheetId, label: &str, f: impl FnOnce(&mut GraphSpec)) {
    if let Err(e) = app.session.edit_graph(id, label, f) {
        app.status(e.to_string());
    }
}

/// Applies an undoable edit to data set `index` of graph `id`.
fn edit_dataset(
    app: &mut App,
    id: SheetId,
    index: usize,
    label: &str,
    change: impl FnOnce(&mut DataSetFormat),
) {
    edit(app, id, label, |g| {
        if let Some(d) = g.datasets.get_mut(index) {
            change(&mut d.format);
        }
    });
}

/// A palette of colors, four per row. Returns the color clicked, `Some(None)` for the
/// automatic color when it is offered.
#[expect(
    clippy::option_option,
    reason = "the inner option is the value of an optional color (None = automatic)"
)]
fn palette(ui: &mut egui::Ui, automatic: Option<&str>) -> Option<Option<Color>> {
    let mut chosen = None;
    if let Some(label) = automatic
        && action_row(ui, true, Leading::Swatch(None), label, "")
    {
        chosen = Some(None);
    }
    if automatic.is_some() {
        sep(ui);
    }
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        for row in COLORS.chunks(4) {
            ui.horizontal(|ui| {
                for (name, c) in row {
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(24.0, 18.0), egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        let stroke = if resp.hovered() {
                            egui::Stroke::new(1.5, p.accent)
                        } else {
                            egui::Stroke::new(1.0, p.border_strong.gamma_multiply(0.7))
                        };
                        ui.painter().rect(
                            rect,
                            3.0,
                            crate::paint::c32(*c),
                            stroke,
                            egui::StrokeKind::Inside,
                        );
                    }
                    if resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(crate::i18n::tr(name))
                        .clicked()
                    {
                        chosen = Some(Some(*c));
                        ui.close();
                    }
                }
            });
        }
    });
    chosen
}

/// A list of choices; returns the one clicked. `current` is checked.
fn choices<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    items: &[(&str, T)],
    current: Option<T>,
) -> Option<T> {
    let mut chosen = None;
    for (label, v) in items {
        if action_row(ui, true, Leading::Check(current == Some(*v)), label, "") {
            chosen = Some(*v);
        }
    }
    chosen
}

/// Quick formatting of data set `i` of the graph `id`: what this graph draws of its format.
pub(crate) fn dataset_menu(ui: &mut egui::Ui, app: &mut App, id: SheetId, i: usize, g: &GraphSpec) {
    let Some(f) = g.datasets.get(i).map(|d| d.format.clone()) else { return };
    let any = |settings: &[Setting]| settings.iter().any(|&s| g.uses(s));
    if any(&[Setting::Color, Setting::SymbolShape, Setting::SymbolSize]) {
        dataset_symbol_menus(ui, app, id, i, g, &f);
        sep(ui);
    }
    if any(&[Setting::Fill, Setting::Pattern, Setting::Border]) {
        dataset_fill_menus(ui, app, id, i, g, &f);
        sep(ui);
    }
    if any(&[Setting::ErrorBars, Setting::LineWidth]) {
        if g.uses(Setting::ErrorBars) {
            dataset_error_bar_menu(ui, app, id, i, g, &f);
        }
        if g.uses(Setting::LineWidth) {
            dataset_line_menu(ui, app, id, i, g, &f);
        }
        sep(ui);
    }
    dataset_order_actions(ui, app, id, i, g, &f);
}

/// Submenus for symbol color, shape, and size of a data set.
fn dataset_symbol_menus(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    i: usize,
    g: &GraphSpec,
    f: &DataSetFormat,
) {
    let symbols = g.uses(Setting::SymbolShape);
    if g.uses(Setting::Color) {
        let label = if symbols { "Symbol Color" } else { "Color" };
        submenu(ui, true, Leading::Icon(Icon::Palette), label, |ui| {
            if let Some(c) = palette(ui, Some("Automatic (palette)")) {
                edit_dataset(app, id, i, "Symbol color", |f| f.color = c);
            }
        });
    }
    if symbols {
        submenu(ui, true, Leading::Icon(Icon::Points), "Symbol Shape", |ui| {
            let items: Vec<(&str, SymbolShape)> =
                SymbolShape::ALL.iter().map(|s| (s.label(), *s)).collect();
            if let Some(s) = choices(ui, &items, Some(f.symbol)) {
                edit_dataset(app, id, i, "Symbol shape", |f| {
                    f.symbol = s;
                    f.show_symbols = s != SymbolShape::None;
                });
            }
        });
    }
    if !g.uses(Setting::SymbolSize) {
        return;
    }
    submenu(ui, true, Leading::Icon(Icon::Ellipse), "Symbol Size", |ui| {
        let items: [(&str, f32); 11] = [
            ("Hidden", 0.0),
            ("2 pt", 2.0),
            ("3 pt", 3.0),
            ("4 pt", 4.0),
            ("5 pt", 5.0),
            ("6 pt", 6.0),
            ("8 pt", 8.0),
            ("10 pt", 10.0),
            ("12 pt", 12.0),
            ("14 pt", 14.0),
            ("16 pt", 16.0),
        ];
        // The points of a scatter plot cannot be hidden: they are the graph.
        let hides = g.uses(Setting::HideSymbols);
        let current = if f.show_symbols || !hides { f.symbol_size } else { 0.0 };
        if let Some(v) = choices(ui, &items[usize::from(!hides)..], Some(current)) {
            edit_dataset(app, id, i, "Symbol size", |f| {
                f.show_symbols = v > 0.0;
                if v > 0.0 {
                    f.symbol_size = v;
                }
            });
        }
    });
}

/// Submenus for bar/area fill color, pattern, and border thickness.
fn dataset_fill_menus(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    i: usize,
    g: &GraphSpec,
    f: &DataSetFormat,
) {
    if g.uses(Setting::Fill) {
        submenu(ui, true, Leading::Icon(Icon::Highlight), "Fill Color", |ui| {
            if let Some(c) = palette(ui, Some("Automatic (from the symbol color)")) {
                edit_dataset(app, id, i, "Fill color", |f| f.fill = c);
            }
        });
    }
    if g.uses(Setting::Pattern) {
        submenu(ui, true, Leading::Icon(Icon::Grid), "Fill Pattern", |ui| {
            let items: Vec<(&str, FillPattern)> =
                FillPattern::ALL.iter().map(|p| (p.label(), *p)).collect();
            if let Some(p) = choices(ui, &items, Some(f.pattern)) {
                edit_dataset(app, id, i, "Fill pattern", |f| f.pattern = p);
            }
        });
    }
    if g.uses(Setting::Border) {
        submenu(ui, true, Leading::Icon(Icon::Rect), "Border Thickness", |ui| {
            if let Some(w) = choices(ui, &THICKNESS, Some(f.border_width)) {
                edit_dataset(app, id, i, "Border thickness", |f| f.border_width = w);
            }
        });
    }
}

/// Submenu for error bar color, style, direction, and thickness.
fn dataset_error_bar_menu(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    i: usize,
    g: &GraphSpec,
    f: &DataSetFormat,
) {
    submenu(ui, true, Leading::Icon(Icon::Anova), "Error Bars", |ui| {
        submenu(ui, true, Leading::Icon(Icon::Palette), "Color", |ui| {
            if let Some(c) = palette(ui, Some("Automatic (data set color)")) {
                edit_dataset(app, id, i, "Error bar color", |f| f.error_bars.color = c);
            }
        });
        submenu(ui, true, Leading::None, "Style", |ui| {
            let items = [
                ("T bar", ErrorBarStyle::TBar),
                ("Short T bar", ErrorBarStyle::ShortT),
                ("Line", ErrorBarStyle::Line),
                ("Band", ErrorBarStyle::Band),
            ];
            let offered = if g.uses(Setting::ErrorBand) { &items[..] } else { &items[..3] };
            if let Some(s) = choices(ui, offered, Some(f.error_bars.style)) {
                edit_dataset(app, id, i, "Error bar style", |f| f.error_bars.style = s);
            }
        });
        submenu(ui, true, Leading::None, "Direction", |ui| {
            let items = [
                ("Both", Some(ErrorDirection::Both)),
                ("Above", Some(ErrorDirection::Up)),
                ("Below", Some(ErrorDirection::Down)),
                ("None", None),
            ];
            let current = f.error_bars.show.then_some(f.error_bars.direction);
            if let Some(d) = choices(ui, &items, Some(current)) {
                edit_dataset(app, id, i, "Error bar side", |f| {
                    f.error_bars.show = d.is_some();
                    if let Some(d) = d {
                        f.error_bars.direction = d;
                    }
                });
            }
        });
        submenu(ui, true, Leading::Icon(Icon::Line), "Thickness", |ui| {
            if let Some(w) = choices(ui, &THICKNESS[1..], Some(f.error_bars.width)) {
                edit_dataset(app, id, i, "Error bar thickness", |f| f.error_bars.width = w);
            }
        });
    });
}

/// Submenu for the color, the thickness and the dash pattern of the line of a data set.
fn dataset_line_menu(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    i: usize,
    g: &GraphSpec,
    f: &DataSetFormat,
) {
    // The line that joins points can be hidden; a survival curve or spikes cannot.
    let connects = g.uses(Setting::Line);
    submenu(ui, true, Leading::Icon(Icon::Line), "Line", |ui| {
        if connects {
            submenu(ui, true, Leading::Icon(Icon::Palette), "Color", |ui| {
                if let Some(c) = palette(ui, Some("Automatic (data set color)")) {
                    edit_dataset(app, id, i, "Line color", |f| f.line.color = c);
                }
            });
        }
        submenu(ui, true, Leading::Icon(Icon::Line), "Thickness", |ui| {
            let current = if f.line.show || !connects { f.line.width } else { 0.0 };
            if let Some(w) = choices(ui, &THICKNESS[usize::from(!connects)..], Some(current)) {
                edit_dataset(app, id, i, "Line thickness", |f| {
                    if connects {
                        f.line.show = w > 0.0;
                    }
                    if w > 0.0 {
                        f.line.width = w;
                    }
                });
            }
        });
        if !g.uses(Setting::LineDash) {
            return;
        }
        submenu(ui, true, Leading::None, "Pattern", |ui| {
            let items: Vec<(&str, LineDash)> =
                LineDash::ALL.iter().map(|d| (d.label(), *d)).collect();
            if let Some(d) = choices(ui, &items, Some(f.line.dash)) {
                edit_dataset(app, id, i, "Line pattern", |f| {
                    f.line.dash = d;
                    if connects {
                        f.line.show = true;
                    }
                });
            }
        });
    });
}

/// Drawing-order swaps and format-copy action for data set `i`.
fn dataset_order_actions(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    i: usize,
    g: &GraphSpec,
    f: &DataSetFormat,
) {
    let n = g.datasets.len();
    let scheme = variance_engine::core::style::find_scheme(
        &app.session.project.color_schemes,
        &g.color_scheme,
    );
    if action_row(ui, i > 0, Leading::Icon(Icon::SendBack), "Send Back", "") {
        edit(app, id, "Move data set back", |g| swap_datasets(g, &scheme, i, i - 1));
        app.ui.graph.clear();
    }
    if action_row(ui, i + 1 < n, Leading::Icon(Icon::BringFront), "Bring Forward", "") {
        edit(app, id, "Move data set forward", |g| swap_datasets(g, &scheme, i, i + 1));
        app.ui.graph.clear();
    }
    // The data sets of a heat map have no format.
    if g.kind.is_heat_map() {
        return;
    }
    if action_row(
        ui,
        n > 1,
        Leading::Icon(Icon::MatchGraphs),
        "Apply This Format to All Data Sets",
        "",
    ) {
        edit(app, id, "Copy this style to the other data sets", |g| {
            for (k, d) in g.datasets.iter_mut().enumerate() {
                if k != i {
                    let keep = (
                        d.format.color,
                        d.format.fill,
                        d.format.line.color,
                        d.format.error_bars.color,
                        d.format.axis,
                        d.format.nudge,
                    );
                    d.format = f.clone();
                    (
                        d.format.color,
                        d.format.fill,
                        d.format.line.color,
                        d.format.error_bars.color,
                        d.format.axis,
                        d.format.nudge,
                    ) = keep;
                }
            }
        });
    }
}

/// Exchanges the places of data sets `a` and `b` (the later ones are drawn over the earlier
/// ones), each keeping its color: automatic colors follow the place, so they are fixed first.
pub(crate) fn swap_datasets(
    g: &mut GraphSpec,
    scheme: &variance_engine::core::style::ColorScheme,
    a: usize,
    b: usize,
) {
    if a.max(b) >= g.datasets.len() {
        return;
    }
    for k in [a, b] {
        if g.datasets[k].format.color.is_none() {
            g.datasets[k].format.color = Some(scheme.color(k));
        }
    }
    g.datasets.swap(a, b);
}

/// Quick formatting of axis `k` (0 = X, 1 = left Y, 2 = right Y); `numeric`: the axis shows
/// values (not categories).
pub(crate) fn axis_menu(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    k: u8,
    g: &GraphSpec,
    numeric: bool,
) {
    let a = match k {
        0 => &g.x_axis,
        1 => &g.y_axis,
        _ => &g.y2_axis,
    };
    if numeric {
        submenu(ui, true, Leading::Icon(Icon::Rulers), "Scale", |ui| {
            let items: Vec<(&str, AxisScale)> =
                AxisScale::ALL.iter().map(|s| (s.label(), *s)).collect();
            if let Some(s) = choices(ui, &items, Some(a.scale)) {
                edit(app, id, "Axis scale", |g| axis_of(g, k).scale = s);
            }
        });
    }
    submenu(ui, true, Leading::Icon(Icon::Rulers), "Ticks", |ui| {
        let items = [
            ("Out", TickDirection::Out),
            ("In", TickDirection::In),
            ("Crossing", TickDirection::Cross),
            ("None", TickDirection::None),
        ];
        if let Some(t) = choices(ui, &items, Some(a.ticks)) {
            edit(app, id, "Axis ticks", |g| axis_of(g, k).ticks = t);
        }
    });
    if numeric && action_row(ui, true, Leading::Check(a.grid), "Grid Lines", "") {
        edit(app, id, "Grid lines", |g| {
            let a = axis_of(g, k);
            a.grid = !a.grid;
        });
    }
    submenu(ui, true, Leading::Icon(Icon::FontLarger), "Numbering Font Size", |ui| {
        let items: Vec<(String, f32)> =
            FONT_SIZES.iter().map(|s| (format!("{s} pt"), *s)).collect();
        let items: Vec<(&str, f32)> = items.iter().map(|(l, s)| (l.as_str(), *s)).collect();
        if let Some(s) = choices(ui, &items, Some(a.font_size)) {
            edit(app, id, "Axis numbering size", |g| axis_of(g, k).font_size = s);
        }
    });
}

/// Returns a mutable reference to axis `k` (0 = X, 1 = left Y, 2 = right Y).
fn axis_of(g: &mut GraphSpec, k: u8) -> &mut Axis {
    match k {
        0 => &mut g.x_axis,
        1 => &mut g.y_axis,
        _ => &mut g.y2_axis,
    }
}

/// A text of a graph whose size and style the quick menu changes.
#[derive(Clone, Copy)]
pub(crate) enum TextTarget {
    /// The title of the graph.
    Title,
    /// The title of axis `k` (0 = X, 1 = left Y, 2 = right Y).
    AxisTitle(u8),
    /// The legend.
    Legend,
}

/// Returns mutable references to the font size and style of `target`.
fn text_of(g: &mut GraphSpec, t: TextTarget) -> (&mut f32, &mut TextFont) {
    match t {
        TextTarget::Title => (&mut g.title_size, &mut g.title_font),
        TextTarget::AxisTitle(0) => (&mut g.x_axis.title_size, &mut g.x_axis.title_font),
        TextTarget::AxisTitle(1) => (&mut g.y_axis.title_size, &mut g.y_axis.title_font),
        TextTarget::AxisTitle(_) => (&mut g.y2_axis.title_size, &mut g.y2_axis.title_font),
        TextTarget::Legend => (&mut g.legend.font_size, &mut g.legend.font),
    }
}

/// Quick formatting of a text: size, bold, italic and color.
pub(crate) fn text_menu(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    g: &GraphSpec,
    t: TextTarget,
) {
    let (size, font) = match t {
        TextTarget::Title => (g.title_size, g.title_font.clone()),
        TextTarget::AxisTitle(0) => (g.x_axis.title_size, g.x_axis.title_font.clone()),
        TextTarget::AxisTitle(1) => (g.y_axis.title_size, g.y_axis.title_font.clone()),
        TextTarget::AxisTitle(_) => (g.y2_axis.title_size, g.y2_axis.title_font.clone()),
        TextTarget::Legend => (g.legend.font_size, g.legend.font.clone()),
    };
    submenu(ui, true, Leading::Icon(Icon::FontLarger), "Font Size", |ui| {
        let items: Vec<(String, f32)> =
            FONT_SIZES.iter().map(|s| (format!("{s} pt"), *s)).collect();
        let items: Vec<(&str, f32)> = items.iter().map(|(l, s)| (l.as_str(), *s)).collect();
        if let Some(s) = choices(ui, &items, Some(size)) {
            edit(app, id, "Font size", |g| *text_of(g, t).0 = s);
        }
    });
    if action_row(ui, true, Leading::Check(font.bold), "Bold", "") {
        edit(app, id, "Bold", |g| {
            let f = text_of(g, t).1;
            f.bold = !f.bold;
        });
    }
    if action_row(ui, true, Leading::Check(font.italic), "Italic", "") {
        edit(app, id, "Italic", |g| {
            let f = text_of(g, t).1;
            f.italic = !f.italic;
        });
    }
    submenu(ui, true, Leading::Icon(Icon::TextColor), "Text Color", |ui| {
        if let Some(c) = palette(ui, Some("Automatic (color of the axes)")) {
            edit(app, id, "Text color", |g| text_of(g, t).1.color = c);
        }
    });
}
