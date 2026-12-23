//! Every setting on every kind of graph: the drawing changes exactly when
//! [`GraphSpec::uses`] says that the graph uses the setting. The dialogs and the menus
//! offer the settings listed there and no other.

use crate::{DisplayList, RenderOptions, graph::render_spec};
use variance_core::graph::{
    AreaPosition, Axis, BarLabels, Center, DataSetFormat, ErrorBarStyle, ErrorDirection, ErrorKind,
    FrameStyle, GraphKind, GraphSpec, LegendPosition, LetterCase, LettersSpec, LineFormat,
    LineShape, Orientation, PairwiseLabel, PairwiseSpec, PlottedCurve, ScatterStyle,
    SeriesPlacement, Setting, Whiskers, YAxisSide,
};
use variance_core::results::{Curve, PlotComparison, ResultBook, ResultsSheet};
use variance_core::style::{Color, ColorMap, FillPattern, LineDash, SymbolShape};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_core::{ParamSet, Project, SheetContent, SheetId};

/// A color that no palette holds.
const INK: Color = Color::rgb(1, 2, 3);

/// One change of a graph.
type Change = Box<dyn Fn(&mut GraphSpec)>;

fn graph(f: impl Fn(&mut GraphSpec) + 'static) -> Change {
    Box::new(f)
}

/// The same change on every data set.
fn sets(f: impl Fn(&mut DataSetFormat) + 'static) -> Change {
    Box::new(move |g| g.datasets.iter_mut().for_each(|d| f(&mut d.format)))
}

/// Every setting, with the changes it covers: each must show on the graphs that use it.
#[expect(clippy::too_many_lines, reason = "one entry per setting, in the order of the list")]
fn settings() -> Vec<(Setting, Vec<Change>)> {
    use Setting as S;
    vec![
        (S::Color, vec![sets(|f| f.color = Some(INK))]),
        (S::HideSymbols, vec![sets(|f| f.show_symbols = !f.show_symbols)]),
        (S::SymbolShape, vec![sets(|f| f.symbol = SymbolShape::Star)]),
        (S::SymbolSize, vec![sets(|f| f.symbol_size = 13.0)]),
        (
            S::SymbolFill,
            vec![
                sets(|f| f.symbol_filled = false),
                sets(|f| f.symbol_border = Some(INK)),
                sets(|f| f.symbol_border_width = 3.0),
            ],
        ),
        (S::Fill, vec![sets(|f| f.fill = Some(INK))]),
        (S::Pattern, vec![sets(|f| f.pattern = FillPattern::Checks)]),
        (S::Border, vec![sets(|f| f.border_width = 4.0)]),
        (
            S::ErrorBars,
            vec![
                sets(|f| f.error_bars.show = false),
                sets(|f| f.error_bars.style = ErrorBarStyle::ShortT),
                sets(|f| f.error_bars.style = ErrorBarStyle::Line),
                sets(|f| f.error_bars.direction = ErrorDirection::Up),
                sets(|f| f.error_bars.direction = ErrorDirection::Down),
                sets(|f| f.error_bars.width = 4.0),
                sets(|f| f.error_bars.color = Some(INK)),
            ],
        ),
        (S::Line, vec![sets(|f| f.line.show = false), sets(|f| f.line.color = Some(INK))]),
        (S::LineWidth, vec![sets(|f| f.line.width = 5.0)]),
        (S::LineDash, vec![sets(|f| f.line.dash = LineDash::Dash)]),
        (S::LineShape, vec![sets(|f| f.line.shape = LineShape::HalfStepped)]),
        (
            S::LineEnds,
            vec![sets(|f| f.line.start_at_origin = true), sets(|f| f.line.gap_at_symbols = true)],
        ),
        (S::DropLines, vec![sets(|f| f.droplines.show = true)]),
        (
            S::AreaFill,
            vec![
                sets(|f| f.area.show = true),
                sets(|f| {
                    f.area.show = true;
                    f.area.position = AreaPosition::Above;
                }),
            ],
        ),
        (S::PointLabels, vec![sets(|f| f.label_points = true)]),
        (
            S::DataSets,
            vec![
                graph(|g| g.datasets[1].visible = false),
                graph(|g| g.datasets.swap(0, 1)),
                graph(|g| drop(g.datasets.remove(0))),
            ],
        ),
        (S::Placement, vec![graph(|g| g.datasets[1].placement = SeriesPlacement::Stacked)]),
        (S::Shift, vec![sets(|f| f.nudge = (7.0, 5.0))]),
        (S::SecondYAxis, vec![graph(|g| g.datasets[0].format.axis = YAxisSide::Right)]),
        (
            S::LegendEntry,
            vec![
                graph(|g| g.datasets[0].in_legend = false),
                graph(|g| g.datasets[0].legend_text = "Its own text".into()),
            ],
        ),
        (S::Center, vec![graph(|g| g.center = Center::Median)]),
        (
            S::ErrorKind,
            vec![
                graph(|g| g.error_kind = ErrorKind::Sem),
                graph(|g| g.error_kind = ErrorKind::Ci95),
                graph(|g| g.error_kind = ErrorKind::None),
            ],
        ),
        (
            S::Whiskers,
            vec![
                graph(|g| g.whiskers = Whiskers::MinMax),
                graph(|g| g.whiskers = Whiskers::P10P90),
            ],
        ),
        (
            S::ScatterStyle,
            vec![
                graph(|g| g.scatter_style = ScatterStyle::Classic),
                graph(|g| g.scatter_style = ScatterStyle::Expanded),
            ],
        ),
        (S::BarWidth, vec![graph(|g| g.bar_width = 0.4)]),
        (S::ShowPoints, vec![graph(|g| g.show_points = !g.show_points)]),
        (S::Orientation, vec![graph(|g| g.orientation = Orientation::Horizontal)]),
        (S::Stagger, vec![graph(|g| g.stagger_replicates = true)]),
        (S::IdentityLine, vec![graph(|g| g.identity_line = true)]),
        (S::Rows, vec![graph(|g| g.reverse_rows = true), graph(|g| g.transpose = true)]),
        (S::BarLabels, vec![graph(|g| g.bar_labels = Some(BarLabels::default()))]),
        (S::Legend, vec![graph(|g| g.legend.show = !g.legend.show)]),
        (
            S::LegendLayout,
            vec![
                graph(|g| g.legend.position = LegendPosition::Bottom),
                graph(|g| g.legend.position = LegendPosition::InsideTopLeft),
                graph(|g| g.legend.border = true),
                graph(|g| g.legend.reverse = true),
            ],
        ),
    ]
}

/// A table for the graphs of a type: scattered values with a far one in each data set, twelve
/// values per group so that every length of whisker differs.
fn table(kind: TableKind) -> DataTable {
    let (rows, n_sets, reps) = match kind {
        TableKind::Grouped | TableKind::Contingency => (4, 3, 12),
        TableKind::XY => (6, 3, 3),
        TableKind::Nested => (5, 3, 3),
        TableKind::MultipleVariables => (9, 5, 1),
        _ => (12, 3, 1),
    };
    let mut t = DataTable::new(kind, YFormat::Replicates, reps, n_sets, rows);
    for r in 0..rows {
        if kind.has_x() {
            t.set_number(GridCol::X, r, r as f64 + 1.0);
        }
        t.row_titles[r] = format!("Row {}", r + 1);
        for d in 0..n_sets {
            for s in 0..t.subcolumns() {
                let scattered = 5.0
                    + 1.3 * ((r * 7 + d * 3 + s * 5) % 11) as f64
                    + 2.0 * d as f64
                    + 0.37 * r as f64;
                let far = if kind == TableKind::Grouped { s == 4 } else { r == 4 && s == 0 };
                let v = match kind {
                    TableKind::Survival => f64::from((r + d) % 4 != 3),
                    _ if far => scattered + 40.0,
                    _ => scattered,
                };
                t.set_number(GridCol::Y(d, s), r, v);
            }
        }
    }
    for (d, set) in t.datasets.iter_mut().enumerate() {
        set.title = format!("Set {}", d + 1);
    }
    if kind == TableKind::MultipleVariables {
        // The last variable is a category.
        for r in 0..rows {
            t.set_text(GridCol::Y(n_sets - 1, 0), r, ["Ctrl", "Drug"][r % 2]);
        }
    }
    t
}

/// A project with a table of the type, and an analysis with comparisons and a fitted curve.
fn project(kind: TableKind) -> (Project, SheetId, SheetId) {
    let mut p = Project::new();
    let data = p.add_sheet("Data", SheetContent::Data(table(kind))).unwrap();
    let line = |shift: f64| (0..8).map(|x| (x as f64, 20.0 + x as f64 + shift)).collect();
    let mut rs = ResultsSheet::new("fit", data, ParamSet::default());
    rs.book = Some(ResultBook {
        comparisons: vec![PlotComparison { a: 0, b: 1, row: None, p: 0.002 }],
        letters: vec!["a".into(), "b".into(), "b".into()],
        curves: vec![Curve {
            name: "Fit".into(),
            dataset: Some(0),
            points: line(0.0),
            lower: line(-3.0),
            upper: line(3.0),
            staircase: false,
            marks: Vec::new(),
            on_output: None,
        }],
        ..ResultBook::default()
    });
    let results = p.add_sheet("Fit", SheetContent::Results(rs)).unwrap();
    (p, data, results)
}

/// The kinds of graph, each with the first type of table that has it.
fn kinds() -> Vec<(GraphKind, TableKind)> {
    let mut out: Vec<(GraphKind, TableKind)> = Vec::new();
    for &t in &TableKind::ALL {
        for &k in GraphKind::for_table(t) {
            if out.iter().all(|(seen, _)| *seen != k) {
                out.push((k, t));
            }
        }
    }
    out
}

/// A graph on fixed axes: a setting that only moves the range of an axis draws nothing.
fn spec_of(kind: GraphKind, table: TableKind, data: SheetId) -> GraphSpec {
    let mut g = GraphSpec::new(data, table, &[0, 1, 2]);
    g.set_kind(kind);
    if table != TableKind::Survival {
        let x_max = if kind.is_xy() { 8.0 } else { 70.0 };
        for (axis, max) in [(&mut g.x_axis, x_max), (&mut g.y_axis, 70.0), (&mut g.y2_axis, 90.0)] {
            (axis.auto_range, axis.min, axis.max) = (false, 0.0, max);
        }
    }
    g.y2_axis.visible = true;
    g.legend.show = false;
    g
}

fn draw(p: &Project, g: &GraphSpec) -> DisplayList {
    render_spec(p, g, RenderOptions::default())
}

#[test]
fn graphs_draw_the_settings_they_use_and_no_other() {
    let settings = settings();
    let mut wrong = Vec::new();
    for (kind, table) in kinds() {
        let (p, data, _) = project(table);
        let plain = spec_of(kind, table, data);
        // Everything that can be shown, so that its format can be seen.
        let mut shown = plain.clone();
        shown.show_points = true;
        for d in &mut shown.datasets {
            d.format.show_symbols = true;
            d.format.line.show = true;
        }
        for (setting, changes) in &settings {
            // The parts of a whole are those of the first data set: the dialog has a list of
            // its own to choose it.
            if kind.is_parts() && *setting == Setting::DataSets {
                continue;
            }
            let of_legend =
                matches!(setting, Setting::Legend | Setting::LegendLayout | Setting::LegendEntry);
            let bases = [&plain, &shown].map(|g| {
                let mut g = g.clone();
                if of_legend {
                    // The legend of a bubble plot lists the levels of its color variable.
                    g.legend.show = true;
                    g.bubble.color = Some(4);
                }
                (draw(&p, &g), g)
            });
            for (k, change) in changes.iter().enumerate() {
                let mut seen = false;
                let mut used = false;
                for (before, base) in &bases {
                    let mut g = base.clone();
                    change(&mut g);
                    let drawn = draw(&p, &g) != *before;
                    seen |= drawn;
                    used |= base.uses(*setting);
                    if drawn && !base.uses(*setting) {
                        wrong.push(format!("{kind:?}: {setting:?} ({k}) is drawn, not listed"));
                    }
                }
                if used && !seen {
                    wrong.push(format!("{kind:?}: {setting:?} ({k}) is listed, not drawn"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} mismatches:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn analyses_are_drawn_on_the_graphs_that_use_them() {
    for (kind, table) in kinds() {
        let (p, data, results) = project(table);
        let plain = spec_of(kind, table, data);
        let before = draw(&p, &plain);
        let mut brackets = plain.clone();
        brackets.pairwise = Some(PairwiseSpec {
            results,
            label: PairwiseLabel::Asterisks,
            threshold: None,
            font_size: 10.0,
            line_width: 1.0,
            hidden: Vec::new(),
            prefix: "P = ".into(),
            color: None,
            offsets: Vec::new(),
        });
        let mut letters = plain.clone();
        letters.letters = Some(LettersSpec {
            results,
            font_size: 11.0,
            outside: false,
            style: LetterCase::default(),
        });
        for g in [&brackets, &letters] {
            assert_eq!(draw(&p, g) != before, g.uses(Setting::Comparisons), "{kind:?}");
        }
        // Lying bars have neither.
        brackets.orientation = Orientation::Horizontal;
        let mut lying = plain.clone();
        lying.orientation = Orientation::Horizontal;
        assert_eq!(
            draw(&p, &brackets) != draw(&p, &lying),
            brackets.uses(Setting::Comparisons),
            "{kind:?}, horizontal"
        );
        let mut curve = plain.clone();
        curve.curves.push(PlottedCurve {
            results,
            curve: 0,
            line: LineFormat::default(),
            show_band: true,
        });
        assert_eq!(draw(&p, &curve) != before, plain.uses(Setting::FittedCurves), "{kind:?}");
    }
}

/// The color that the dialogs show beside "Auto" is the one drawn.
#[test]
fn automatic_colors_are_those_the_dialogs_show() {
    for (kind, table) in kinds() {
        let (p, data, _) = project(table);
        let mut g = spec_of(kind, table, data);
        for d in &mut g.datasets {
            d.format.color = Some(INK);
            d.format.line.show = true;
        }
        let automatic = draw(&p, &g);
        let with = |change: &Change| {
            let mut g = g.clone();
            change(&mut g);
            draw(&p, &g)
        };
        if g.uses(Setting::ErrorBars) {
            let black = kind.has_black_error_bars();
            for (color, same) in [(Color::BLACK, black), (INK, !black)] {
                let drawn = with(&sets(move |f| f.error_bars.color = Some(color)));
                assert_eq!(drawn == automatic, same, "{kind:?}: error bars in {color:?}");
            }
        }
        if g.uses(Setting::Line) {
            assert!(with(&sets(|f| f.line.color = Some(INK))) == automatic, "{kind:?}: line");
        }
    }
}

#[test]
fn error_bands_are_drawn_on_xy_graphs() {
    let band = |g: &mut GraphSpec| {
        for d in &mut g.datasets {
            d.format.error_bars.style = ErrorBarStyle::Band;
        }
    };
    for (kind, table) in kinds() {
        let (p, data, _) = project(table);
        let mut g = spec_of(kind, table, data);
        band(&mut g);
        let polygons = |g: &GraphSpec| {
            let list = draw(&p, g);
            list.items.iter().filter(|i| matches!(i.prim, crate::Prim::Polygon { .. })).count()
        };
        let with = polygons(&g);
        g.error_kind = ErrorKind::None;
        assert_eq!(with > polygons(&g), g.uses(Setting::ErrorBand), "{kind:?}");
    }
}

/// The settings that belong to one kind of graph, shown by the dialog for that kind only.
#[test]
fn heat_maps_pies_and_bubbles_draw_their_own_settings() {
    let changes = |kind: GraphKind| -> Vec<Change> {
        match kind {
            k if k.is_heat_map() => {
                let mut v = vec![
                    graph(|g| g.heatmap.choose_colormap(ColorMap::ALL[2])),
                    graph(|g| g.heatmap.show_values = true),
                    graph(|g| g.heatmap.cell_borders = false),
                ];
                if kind == GraphKind::MvHeatmap {
                    v.push(graph(|g| g.heatmap.dendrograms = true));
                }
                v
            }
            k if k.is_parts() => {
                let mut v = vec![graph(|g| g.datasets.swap(0, 1))];
                if matches!(k, GraphKind::Pie | GraphKind::Donut) {
                    v.push(graph(|g| g.pie.start_angle = 40.0));
                    v.push(graph(|g| g.pie.show_percent = false));
                }
                if k == GraphKind::Donut {
                    v.push(graph(|g| g.pie.hole = 0.2));
                }
                v
            }
            GraphKind::Bubble => vec![
                graph(|g| g.bubble.x = 2),
                graph(|g| g.bubble.y = 2),
                graph(|g| g.bubble.color = Some(3)),
                graph(|g| g.bubble.size = Some(3)),
                graph(|g| g.bubble.label = Some(4)),
                graph(|g| g.bubble.ellipses = true),
                graph(|g| g.bubble.hulls = true),
                graph(|g| g.bubble.color_legend = false),
                graph(|g| g.bubble.size_legend = false),
                graph(|g| g.bubble.reverse_size_legend = true),
            ],
            _ => Vec::new(),
        }
    };
    for (kind, table) in kinds() {
        let (p, data, _) = project(table);
        let mut g = spec_of(kind, table, data);
        g.legend.show = true;
        (g.bubble.color, g.bubble.size) = (Some(4), Some(2));
        let before = draw(&p, &g);
        for (k, change) in changes(kind).iter().enumerate() {
            let mut g = g.clone();
            change(&mut g);
            assert!(draw(&p, &g) != before, "{kind:?}: change {k} draws nothing");
        }
    }
    // The scale of a numeric color variable, and its order.
    let (p, data, _) = project(TableKind::MultipleVariables);
    let mut g = spec_of(GraphKind::Bubble, TableKind::MultipleVariables, data);
    g.legend.show = true;
    g.bubble.color = Some(2);
    let before = draw(&p, &g);
    for change in [
        graph(|g| g.bubble.color_legend = false),
        graph(|g| g.bubble.reverse_color_legend = true),
        // Hiding the legend hides the scale and the sizes as well.
        graph(|g| g.legend.show = false),
    ] {
        let mut g = g.clone();
        change(&mut g);
        assert!(draw(&p, &g) != before);
    }
    g.bubble.size = Some(3);
    g.legend.show = false;
    let legend = |i: &&crate::display::Item| i.tag == crate::Tag::Legend;
    assert_eq!(draw(&p, &g).items.iter().filter(legend).count(), 0);
}

/// Size, colors and texts belong to every graph; axes, frame and grid only to those that have
/// axes: Format Axes offers the others nothing about them.
#[test]
fn graphs_without_axes_ignore_the_settings_of_axes() {
    let axes = |f: fn(&mut Axis)| {
        graph(move |g| [&mut g.x_axis, &mut g.y_axis, &mut g.y2_axis].into_iter().for_each(f))
    };
    let of_axes = [
        axes(|a| a.title = "Another title".into()),
        axes(|a| a.visible = false),
        axes(|a| a.grid = true),
        axes(|a| a.font_size = 20.0),
        axes(|a| a.title_size = 25.0),
        axes(|a| a.label_angle = 45.0),
        axes(|a| a.label_font.italic = true),
        axes(|a| a.tick_length = 12.0),
        axes(|a| a.reverse = true),
        graph(|g| g.frame = FrameStyle::Frame),
        graph(|g| g.axis_width = 4.0),
        graph(|g| g.x_axis_at = Some(30.0)),
    ];
    let of_all = [
        graph(|g| g.foreground = INK),
        graph(|g| g.background = INK),
        graph(|g| g.plot_background = Some(INK)),
        graph(|g| g.width += 40.0),
        graph(|g| g.height += 40.0),
        graph(|g| g.font_family = "Times New Roman".into()),
        graph(|g| g.title_size = 30.0),
    ];
    for (kind, table) in kinds() {
        let (p, data, _) = project(table);
        let mut g = spec_of(kind, table, data);
        g.title = "Title".into();
        g.show_title = true;
        let before = draw(&p, &g);
        let drawn = |change: &Change| {
            let mut g = g.clone();
            change(&mut g);
            draw(&p, &g) != before
        };
        let seen = of_axes.iter().filter(|c| drawn(c)).count();
        if kind.has_axes() {
            assert!(seen >= of_axes.len() - 3, "{kind:?}: {seen} settings of the axes");
        } else {
            assert_eq!(seen, 0, "{kind:?}");
        }
        for (k, change) in of_all.iter().enumerate() {
            assert!(drawn(change), "{kind:?}: change {k} draws nothing");
        }
    }
}
