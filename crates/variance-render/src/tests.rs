//! Rendering tests on small projects.

use crate::{
    ColorMode, ExportFormat, ExportSettings, RenderOptions, Tag, export, render_graph,
    render_layout,
};
use variance_core::graph::{Annotation, BarLabels, GraphKind, GraphSpec, LineFormat, TableSource};
use variance_core::layout::LayoutSpec;
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_core::{Project, SheetContent, SheetId};

mod settings;

fn project_with(kind: TableKind, rows: usize, sets: usize, reps: usize) -> (Project, SheetId) {
    let mut p = Project::new();
    let mut t = DataTable::new(kind, YFormat::Replicates, reps, sets, rows);
    for r in 0..rows {
        if kind.has_x() {
            t.set_number(GridCol::X, r, r as f64 + 1.0);
        }
        t.row_titles[r] = format!("Row {}", r + 1);
        for d in 0..sets {
            for s in 0..t.subcolumns() {
                let v = if kind == TableKind::Survival {
                    if r % 4 == 3 { 0.0 } else { 1.0 }
                } else {
                    2.0 + r as f64 * (d as f64 + 1.0) + s as f64 * 0.3
                };
                t.set_number(GridCol::Y(d, s), r, v);
            }
        }
    }
    let id = p.add_sheet("Data 1", SheetContent::Data(t)).unwrap();
    (p, id)
}

#[test]
fn every_graph_kind_renders() {
    for &kind in &TableKind::ALL {
        let (mut p, data) = project_with(kind, 6, 3, 2);
        for &gk in GraphKind::for_table(kind) {
            let mut spec = GraphSpec::new(data, kind, &[0, 1, 2]);
            spec.set_kind(gk);
            spec.title = format!("{gk:?}");
            spec.bubble.x = 0;
            spec.bubble.y = 1;
            spec.bubble.size = Some(2);
            let g = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
            let dl = render_graph(&p, g, RenderOptions::default());
            assert!(dl.width > 100.0 && dl.height > 100.0, "{gk:?}");
            assert!(dl.items.len() > 5, "{gk:?} drew only {} items", dl.items.len());
            let svg = export(&dl, ExportFormat::Svg, ExportSettings::default()).unwrap();
            assert!(String::from_utf8(svg).unwrap().contains("</svg>"));
        }
    }
}

#[test]
fn vector_exports_and_layout() {
    let (mut p, data) = project_with(TableKind::XY, 8, 2, 3);
    let g = p
        .add_sheet("Graph", SheetContent::Graph(GraphSpec::new(data, TableKind::XY, &[0, 1])))
        .unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    // A data point can be hit-tested.
    assert!(dl.items.iter().any(|i| i.tag == Tag::DataSet(0)));
    let pdf = export(&dl, ExportFormat::Pdf, ExportSettings::default()).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let eps = export(&dl, ExportFormat::Eps, ExportSettings::default()).unwrap();
    assert!(eps.starts_with(b"%!PS-Adobe"));
    let mut layout = LayoutSpec::default();
    layout.arrange_grid(&[g, g], 1, 2);
    let l = p.add_sheet("Layout", SheetContent::Layout(layout)).unwrap();
    let ld = render_layout(&p, l, RenderOptions::default());
    assert!(ld.items.iter().any(|i| i.tag == Tag::LayoutItem(1)));
}

#[cfg(feature = "raster")]
#[test]
fn raster_exports() {
    let (mut p, data) = project_with(TableKind::Column, 5, 2, 1);
    let g = p
        .add_sheet("Graph", SheetContent::Graph(GraphSpec::new(data, TableKind::Column, &[0, 1])))
        .unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    let png = export(
        &dl,
        ExportFormat::Png,
        ExportSettings { dpi: 72.0, transparent: false, ..Default::default() },
    )
    .unwrap();
    assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
    let jpg = export(
        &dl,
        ExportFormat::Jpeg,
        ExportSettings { dpi: 72.0, transparent: true, ..Default::default() },
    )
    .unwrap();
    assert!(jpg.starts_with(&[0xFF, 0xD8]));
    let tif = export(
        &dl,
        ExportFormat::Tiff,
        ExportSettings { dpi: 72.0, transparent: false, ..Default::default() },
    )
    .unwrap();
    assert!(tif.starts_with(b"II") || tif.starts_with(b"MM"));
}

/// A tiny 2 × 2 PNG (red, green / blue, white).
#[cfg(feature = "raster")]
fn tiny_png() -> Vec<u8> {
    let img = image::RgbaImage::from_fn(2, 2, |x, y| match (x, y) {
        (0, 0) => image::Rgba([255, 0, 0, 255]),
        (1, 0) => image::Rgba([0, 255, 0, 255]),
        (0, 1) => image::Rgba([0, 0, 255, 255]),
        _ => image::Rgba([255, 255, 255, 128]),
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[cfg(feature = "raster")]
#[test]
fn objects_options_and_every_export_format() {
    let (mut p, data) = project_with(TableKind::Grouped, 4, 3, 2);
    let mut spec = GraphSpec::new(data, TableKind::Grouped, &[0, 1, 2]);
    spec.set_kind(GraphKind::GroupedInterleaved);
    spec.bar_labels = Some(BarLabels { count: true, ..Default::default() });
    spec.legend.reverse = true;
    spec.reverse_rows = true;
    spec.annotations.push(Annotation::text(10.0, 10.0, "β-agonist: α = 0.05, n ≥ 3", 10.0));
    spec.annotations.push(Annotation::Image {
        x: 20.0,
        y: 30.0,
        w: 40.0,
        h: 40.0,
        data: tiny_png(),
        border: true,
        crop: [0.0; 4],
        quarter_turns: 0,
    });
    spec.annotations.push(Annotation::Table {
        x: 80.0,
        y: 30.0,
        source: data,
        output: None,
        part: TableSource::Data,
        size: 8.0,
        grid: true,
        bold_header: true,
        max_rows: 3,
    });
    let g = p.add_sheet("Graph", SheetContent::Graph(spec.clone())).unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    assert!(dl.items.iter().any(|i| matches!(i.prim, crate::Prim::Image { .. })));
    // The embedded table shows the header and three rows of the data table.
    assert!(
        dl.items
            .iter()
            .any(|i| matches!(&i.prim, crate::Prim::Text { text, .. } if text == "Series A 1"))
    );
    for format in ExportFormat::ALL {
        for color in ColorMode::ALL {
            let bytes =
                export(&dl, format, ExportSettings { dpi: 72.0, color, ..Default::default() })
                    .unwrap_or_else(|e| panic!("{format:?} {color:?}: {e}"));
            let ok = match format {
                ExportFormat::Pdf => bytes.starts_with(b"%PDF"),
                ExportFormat::Svg => String::from_utf8_lossy(&bytes).contains("<image"),
                ExportFormat::Eps => bytes.starts_with(b"%!PS"),
                ExportFormat::Emf => bytes[40..44] == [0x20, 0x45, 0x4D, 0x46],
                ExportFormat::Wmf => bytes.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]),
                ExportFormat::Png => bytes.starts_with(&[0x89, b'P', b'N', b'G']),
                ExportFormat::Jpeg => bytes.starts_with(&[0xFF, 0xD8]),
                ExportFormat::Tiff => bytes.starts_with(b"II") || bytes.starts_with(b"MM"),
                ExportFormat::Bmp => bytes.starts_with(b"BM"),
                ExportFormat::Pcx => bytes[0] == 10,
            };
            assert!(ok, "{format:?} {color:?}");
        }
    }
    // Greek letters use the Symbol font in PDF.
    let pdf = export(&dl, ExportFormat::Pdf, ExportSettings::default()).unwrap();
    assert!(pdf.windows(6).any(|w| w == b"Symbol"));
    // Transposed graphs keep one legend entry per row.
    spec.transpose = true;
    let t = p.add_sheet("Transposed", SheetContent::Graph(spec)).unwrap();
    let tl = render_graph(&p, t, RenderOptions::default());
    assert!(
        tl.items
            .iter()
            .any(|i| matches!(&i.prim, crate::Prim::Text { text, .. } if text == "Row 4"))
    );
}

#[test]
fn forest_plot_and_dendrogram() {
    // Forest plot: rows = terms, data sets = estimate, lower, upper.
    let mut p = Project::new();
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 1, 3, 3);
    for (r, (e, lo, hi)) in [(1.8, 1.2, 2.7), (0.6, 0.4, 0.9), (1.05, 0.8, 1.4)].iter().enumerate()
    {
        t.row_titles[r] = format!("Term {}", r + 1);
        t.set_number(GridCol::Y(0, 0), r, *e);
        t.set_number(GridCol::Y(1, 0), r, *lo);
        t.set_number(GridCol::Y(2, 0), r, *hi);
    }
    let data = p.add_sheet("Ratios", SheetContent::Data(t)).unwrap();
    let mut spec = GraphSpec::new(data, TableKind::Grouped, &[0, 1, 2]);
    spec.set_kind(GraphKind::Forest);
    spec.y_axis.scale = variance_core::graph::AxisScale::Log10;
    let g = p.add_sheet("Forest", SheetContent::Graph(spec)).unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    assert!(
        dl.items
            .iter()
            .any(|i| matches!(&i.prim, crate::Prim::Text { text, .. } if text == "Term 2"))
    );
    assert!(dl.items.iter().filter(|i| i.tag == Tag::DataSet(0)).count() >= 9);
    // Dendrogram of a multiple-variables table.
    let (mut p2, mv) = project_with(TableKind::MultipleVariables, 8, 3, 1);
    let mut spec = GraphSpec::new(mv, TableKind::MultipleVariables, &[0, 1, 2]);
    spec.set_kind(GraphKind::Dendrogram);
    let d = p2.add_sheet("Dendrogram", SheetContent::Graph(spec)).unwrap();
    let dl = render_graph(&p2, d, RenderOptions::default());
    assert!(
        dl.items.iter().filter(|i| matches!(i.prim, crate::Prim::Line { .. })).count() >= 3 * 7
    );
}

#[test]
fn individually_formatted_points_and_bars() {
    use crate::display::Prim;
    use variance_core::style::{Color, SymbolShape};
    use variance_core::table::PointFormat;
    let red = Color::rgb(250, 10, 10);
    let count_red = |p: &Project, g: SheetId| {
        render_graph(p, g, RenderOptions::default())
            .items
            .iter()
            .filter(|it| match &it.prim {
                Prim::Circle { stroke, .. }
                | Prim::Polygon { stroke, .. }
                | Prim::Rect { stroke, .. } => stroke.as_ref().is_some_and(|s| s.color == red),
                _ => false,
            })
            .count()
    };
    let look = PointFormat {
        color: Some(red),
        symbol: Some(SymbolShape::Diamond),
        size: Some(12.0),
        ..Default::default()
    };
    // XY: one point of data set 1, row 2.
    let (mut p, data) = project_with(TableKind::XY, 5, 2, 1);
    let g = p
        .add_sheet("XY", SheetContent::Graph(GraphSpec::new(data, TableKind::XY, &[0, 1])))
        .unwrap();
    assert_eq!(count_red(&p, g), 0);
    let t = p.sheet_mut(data).unwrap().as_table_mut().unwrap();
    variance_core::table::set_point_formats(&mut t.point_formats, &[(1, 2)], &look);
    assert_eq!(count_red(&p, g), 1);
    // Column scatter: the value of row 3 of the first column.
    let (mut p, data) = project_with(TableKind::Column, 6, 2, 1);
    let mut spec = GraphSpec::new(data, TableKind::Column, &[0, 1]);
    spec.set_kind(GraphKind::ColumnScatter);
    let g = p.add_sheet("Scatter", SheetContent::Graph(spec)).unwrap();
    let t = p.sheet_mut(data).unwrap().as_table_mut().unwrap();
    variance_core::table::set_point_formats(&mut t.point_formats, &[(0, 3)], &look);
    assert_eq!(count_red(&p, g), 1);
    // Grouped bars: the bar of data set 0, row 1.
    let (mut p, data) = project_with(TableKind::Grouped, 3, 2, 2);
    let mut spec = GraphSpec::new(data, TableKind::Grouped, &[0, 1]);
    spec.set_kind(GraphKind::GroupedInterleaved);
    let g = p.add_sheet("Bars", SheetContent::Graph(spec)).unwrap();
    let t = p.sheet_mut(data).unwrap().as_table_mut().unwrap();
    variance_core::table::set_point_formats(&mut t.point_formats, &[(0, 1)], &look);
    assert!(count_red(&p, g) >= 1);
    // Reverting removes the format.
    let t = p.sheet_mut(data).unwrap().as_table_mut().unwrap();
    variance_core::table::set_point_formats(
        &mut t.point_formats,
        &[(0, 1)],
        &PointFormat::default(),
    );
    assert!(t.point_formats.is_empty());
}

#[test]
fn arcs_and_lines_with_text() {
    use crate::display::Prim;
    use variance_core::graph::Arrows;
    use variance_core::style::{Color, LineDash};
    let (mut p, data) = project_with(TableKind::XY, 4, 1, 1);
    let mut spec = GraphSpec::new(data, TableKind::XY, &[0]);
    spec.annotations.push(Annotation::Line {
        x1: 10.0,
        y1: 10.0,
        x2: 110.0,
        y2: 60.0,
        color: Color::BLACK,
        width: 1.0,
        dash: LineDash::Solid,
        arrows: Arrows::None,
        label: "P = 0.01".into(),
    });
    spec.annotations.push(Annotation::Ellipse {
        x: 10.0,
        y: 10.0,
        w: 80.0,
        h: 40.0,
        stroke: Color::BLACK,
        fill: None,
        arc: Some((0.0, 90.0)),
    });
    let g = p.add_sheet("G", SheetContent::Graph(spec)).unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    // The text follows the line (going down to the right: negative angle).
    let angle = dl
        .items
        .iter()
        .find_map(|it| match &it.prim {
            Prim::Text { text, angle, .. } if text == "P = 0.01" => Some(*angle),
            _ => None,
        })
        .expect("line text");
    assert!((angle + 26.565).abs() < 0.01, "{angle}");
    // The arc is an open polyline from the right end of the ellipse up to its top.
    let arc = dl
        .items
        .iter()
        .find_map(|it| match &it.prim {
            Prim::Line { points, .. } if matches!(it.tag, Tag::Annotation(1)) => {
                Some(points.clone())
            }
            _ => None,
        })
        .expect("arc");
    let (first, last) = (arc[0], arc[arc.len() - 1]);
    assert!((first.0 - last.0 - 40.0).abs() < 0.01 && (first.1 - last.1 - 20.0).abs() < 0.01);
}

#[test]
fn long_titles_widen_the_page() {
    use crate::display::Prim;
    let (mut p, data) = project_with(TableKind::Column, 5, 3, 1);
    let mut spec = GraphSpec::new(data, TableKind::Column, &[0, 1, 2]);
    spec.width = 120.0;
    spec.title = "A very long title for a narrow graph, wider than its plot area".into();
    let g = p.add_sheet("G", SheetContent::Graph(spec)).unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    let (x, w) = dl
        .items
        .iter()
        .find_map(|it| match &it.prim {
            Prim::Text { x, text, font, .. } if text.starts_with("A very long") => {
                Some((*x, crate::metrics::text_width(text, font)))
            }
            _ => None,
        })
        .expect("title");
    assert!(
        x - w / 2.0 >= 0.0 && x + w / 2.0 <= dl.width,
        "title from {} to {} on a page {} wide",
        x - w / 2.0,
        x + w / 2.0,
        dl.width
    );
}

#[test]
fn every_table_renders_with_every_graph_type() {
    use variance_core::graph::GraphKind;
    use variance_core::table::{DataTable, GridCol, YFormat};
    use variance_core::{GraphSpec, Project, SheetContent, TableKind};
    for table in TableKind::ALL {
        // A small table with values of every kind (numbers, a few rows, row titles).
        let mut t = DataTable::new(table, YFormat::Replicates, 2, 3, 6);
        for (d, ds) in t.grid_columns().into_iter().enumerate() {
            for r in 0..6 {
                let v = match ds {
                    GridCol::RowTitle => {
                        t.row_titles[r] = format!("Row {r}");
                        continue;
                    }
                    GridCol::X | GridCol::XError => r as f64 + 1.0,
                    GridCol::Y(..) if table == TableKind::Survival => (r % 2) as f64,
                    GridCol::Y(..) => 1.0 + ((r * 7 + d * 3) % 11) as f64,
                };
                t.set_number(ds, r, v);
            }
        }
        let n = t.datasets.len();
        let mut p = Project::new();
        let id = p.add_sheet("T", SheetContent::Data(t)).unwrap();
        // Every family, as Change Graph Type offers them (rows as X, columns as groups…).
        for family in TableKind::ALL {
            for &kind in GraphKind::for_table(family) {
                let mut spec = GraphSpec::new(id, table, &(0..n).collect::<Vec<_>>());
                spec.set_kind(kind);
                let dl = crate::graph::render_spec(&p, &spec, RenderOptions::default());
                assert!(dl.width > 0.0 && dl.height > 0.0, "{table:?} as {kind:?}");
                let data =
                    dl.items.iter().filter(|it| !matches!(it.tag, Tag::None | Tag::Title)).count();
                assert!(data > 3, "{table:?} as {kind:?}: only {data} items drawn");
            }
        }
    }
}

/// Options of Format Graph: area fill, droplines, a line stopping at the symbols or starting
/// at the origin, symbol borders, and fitted curves that can be hidden.
#[test]
fn data_set_options_change_the_drawing() {
    use crate::display::Prim;
    use variance_core::graph::PlottedCurve;
    use variance_core::results::{Curve, ResultBook, ResultsSheet};
    use variance_core::style::Color;
    let (mut p, data) = project_with(TableKind::XY, 4, 1, 1);
    let mut spec = GraphSpec::new(data, TableKind::XY, &[0]);
    spec.set_kind(GraphKind::XyPointsLines);
    let g = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
    let draw = |p: &Project| render_graph(p, g, RenderOptions::default());
    let mine = |dl: &crate::DisplayList| -> Vec<Prim> {
        dl.items.iter().filter(|it| it.tag == Tag::DataSet(0)).map(|it| it.prim.clone()).collect()
    };
    let lines = |v: &[Prim]| v.iter().filter(|p| matches!(p, Prim::Line { .. })).count();
    let polygons = |v: &[Prim]| v.iter().filter(|p| matches!(p, Prim::Polygon { .. })).count();
    let edit = |p: &mut Project, f: &dyn Fn(&mut GraphSpec)| {
        f(p.sheet_mut(g).unwrap().as_graph_mut().unwrap());
    };
    let plain = mine(&draw(&p));
    assert_eq!(lines(&plain), 1, "one connecting line");
    // Area fill: one more polygon.
    edit(&mut p, &|s| s.datasets[0].format.area.show = true);
    assert_eq!(polygons(&mine(&draw(&p))), polygons(&plain) + 1);
    edit(&mut p, &|s| s.datasets[0].format.area.show = false);
    // Droplines: one line per point.
    edit(&mut p, &|s| s.datasets[0].format.droplines.show = true);
    assert_eq!(lines(&mine(&draw(&p))), 1 + 4);
    edit(&mut p, &|s| s.datasets[0].format.droplines.show = false);
    // Gap at the symbols: one piece of line between each pair of points.
    edit(&mut p, &|s| s.datasets[0].format.line.gap_at_symbols = true);
    assert_eq!(lines(&mine(&draw(&p))), 3);
    edit(&mut p, &|s| s.datasets[0].format.line.gap_at_symbols = false);
    // From the origin: the line gets one more point.
    let points = |v: &[Prim]| {
        v.iter()
            .find_map(|p| match p {
                Prim::Line { points, .. } => Some(points.len()),
                _ => None,
            })
            .unwrap()
    };
    edit(&mut p, &|s| s.datasets[0].format.line.start_at_origin = true);
    assert_eq!(points(&mine(&draw(&p))), points(&plain) + 1);
    // Border of the symbols.
    let red = Color::rgb(200, 0, 0);
    edit(&mut p, &|s| {
        s.datasets[0].format.symbol_border = Some(red);
        s.datasets[0].format.symbol_border_width = 2.0;
    });
    assert!(mine(&draw(&p)).iter().any(|p| matches!(
        p,
        Prim::Circle { stroke: Some(st), .. } if st.color == red && st.width == 2.0
    )));
    // A fitted curve is drawn until it is hidden.
    let book = ResultBook {
        curves: vec![Curve {
            name: "Fit".into(),
            dataset: Some(0),
            points: vec![(1.0, 2.0), (2.0, 3.0), (3.0, 4.0)],
            lower: vec![],
            upper: vec![],
            staircase: false,
            marks: vec![],
            on_output: None,
        }],
        ..Default::default()
    };
    let mut rs = ResultsSheet::new("nonlin", data, variance_core::ParamSet::new());
    rs.book = Some(book);
    let r = p.add_sheet("Fit", SheetContent::Results(rs)).unwrap();
    edit(&mut p, &|s| {
        s.curves.push(PlottedCurve {
            results: r,
            curve: 0,
            line: LineFormat::default(),
            show_band: false,
        });
    });
    let curve_lines = |dl: &crate::DisplayList| {
        dl.items
            .iter()
            .filter(|it| it.tag == Tag::Curve(0) && matches!(it.prim, Prim::Line { .. }))
            .count()
    };
    assert_eq!(curve_lines(&draw(&p)), 1);
    edit(&mut p, &|s| s.curves[0].line.show = false);
    assert_eq!(curve_lines(&draw(&p)), 0);
}

/// Data sets added to a graph get the lines and symbols of its type; the staircase is a
/// line shape that comes and goes with that type.
#[test]
fn data_sets_follow_the_type_of_graph() {
    use variance_core::graph::LineShape;
    let (_, data) = project_with(TableKind::XY, 4, 2, 3);
    let mut spec = GraphSpec::new(data, TableKind::XY, &[0, 1]);
    spec.set_kind(GraphKind::XyReplicates);
    spec.set_datasets(&[1]);
    let f = &spec.datasets[0].format;
    assert!(!f.line.show && f.show_symbols, "individual replicates: symbols only");
    spec.set_kind(GraphKind::XyStaircase);
    spec.set_datasets(&[0, 1]);
    assert!(spec.datasets.iter().all(|d| d.format.line.show
        && !d.format.show_symbols
        && d.format.line.shape == LineShape::Stepped));
    spec.set_kind(GraphKind::XyLines);
    assert!(spec.datasets.iter().all(|d| d.format.line.shape == LineShape::Straight));
}

/// Frame and Origin: the X axis crosses the Y axis at the value asked; grid lines take their
/// style; a legend entry can be hidden or renamed.
#[test]
fn axes_cross_where_asked_grids_and_legend_entries() {
    use crate::display::Prim;
    let (mut p, data) = project_with(TableKind::XY, 5, 2, 1);
    let mut spec = GraphSpec::new(data, TableKind::XY, &[0, 1]);
    spec.y_axis.auto_range = false;
    spec.y_axis.min = -10.0;
    spec.y_axis.max = 20.0;
    let g = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
    let edit = |p: &mut Project, f: &dyn Fn(&mut GraphSpec)| {
        f(p.sheet_mut(g).unwrap().as_graph_mut().unwrap());
    };
    let axis_y = |p: &Project| {
        let dl = render_graph(p, g, RenderOptions::default());
        dl.items
            .iter()
            .find_map(|it| match (&it.prim, it.tag) {
                (Prim::Line { points, .. }, Tag::XAxis)
                    if points.len() == 2 && points[0].1 == points[1].1 =>
                {
                    Some(points[0].1)
                }
                _ => None,
            })
            .unwrap()
    };
    let bottom = axis_y(&p);
    edit(&mut p, &|s| s.x_axis_at = Some(0.0));
    let crossing = axis_y(&p);
    // Y = 0 is a third of the way up from -10 to 20.
    assert!(crossing < bottom - 20.0, "{bottom} → {crossing}");
    // Grid lines in their style.
    edit(&mut p, &|s| {
        s.y_axis.grid = true;
        s.grid_style.width = 2.0;
    });
    let dl = render_graph(&p, g, RenderOptions::default());
    assert!(dl.items.iter().any(|it| matches!(&it.prim,
        Prim::Line { stroke, .. } if it.tag == Tag::None && stroke.width == 2.0)));
    // Legend: one entry hidden, the other renamed.
    edit(&mut p, &|s| {
        s.datasets[0].in_legend = false;
        s.datasets[1].legend_text = "Treated".into();
    });
    let dl = render_graph(&p, g, RenderOptions::default());
    let texts: Vec<String> = dl
        .items
        .iter()
        .filter_map(|it| match (&it.prim, it.tag) {
            (Prim::Text { text, .. }, Tag::Legend | Tag::LegendEntry(_)) => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["Treated".to_string()], "{texts:?}");
}

/// Labels on bars: thousands separated, written vertically.
#[test]
fn bar_labels_take_their_options() {
    use crate::display::Prim;
    use variance_core::graph::BarLabels;
    let (mut p, data) = project_with(TableKind::Column, 4, 2, 1);
    if let Some(t) = p.sheet_mut(data).and_then(|s| s.as_table_mut()) {
        for r in 0..4 {
            t.set_number(GridCol::Y(0, 0), r, 1500.0);
            t.set_number(GridCol::Y(1, 0), r, 2500.0);
        }
    }
    let mut spec = GraphSpec::new(data, TableKind::Column, &[0, 1]);
    spec.set_kind(GraphKind::ColumnBar);
    spec.bar_labels = Some(BarLabels {
        thousands: true,
        decimals: Some(0),
        vertical: true,
        ..Default::default()
    });
    let g = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
    let dl = render_graph(&p, g, RenderOptions::default());
    let angle = dl.items.iter().find_map(|it| match &it.prim {
        Prim::Text { text, angle, .. } if text == "1,500" => Some(*angle),
        _ => None,
    });
    assert_eq!(angle, Some(90.0));
}

/// An X axis of dates is numbered with dates, or as asked.
#[test]
fn date_axes_are_numbered_with_dates() {
    use crate::display::Prim;
    use variance_core::graph::TimeLabels;
    use variance_core::table::XFormat;
    let (mut p, data) = project_with(TableKind::XY, 5, 1, 1);
    if let Some(t) = p.sheet_mut(data).and_then(|s| s.as_table_mut()) {
        t.set_x_format(XFormat::Dates);
        for r in 0..5 {
            // 2026-01-01 is day 20454 since 1970-01-01.
            t.set_number(GridCol::X, r, 20454.0 + r as f64 * 7.0);
        }
    }
    let spec = GraphSpec::new(data, TableKind::XY, &[0]);
    let g = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
    let labels = |p: &Project| -> Vec<String> {
        render_graph(p, g, RenderOptions::default())
            .items
            .iter()
            .filter_map(|it| match (&it.prim, it.tag) {
                (Prim::Text { text, .. }, Tag::XAxis) => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    assert!(labels(&p).iter().any(|l| l.starts_with("2026-01")), "{:?}", labels(&p));
    p.sheet_mut(g).unwrap().as_graph_mut().unwrap().x_axis.time_labels = TimeLabels::DayMonth;
    assert!(labels(&p).iter().any(|l| l.ends_with(" Jan")), "{:?}", labels(&p));
}

#[test]
fn error_bars_of_means_entered_with_sd_and_n() {
    // Mean 10, SD 2, N 4: SEM = 1, 95% CI = t(3) × 1; no range from a mean and an SD.
    let mut t = DataTable::new(TableKind::Column, YFormat::MeanSdN, 1, 1, 1);
    t.set_number(GridCol::Y(0, 0), 0, 10.0);
    t.set_number(GridCol::Y(0, 1), 0, 2.0);
    t.set_number(GridCol::Y(0, 2), 0, 4.0);
    let mut spec = GraphSpec::new(SheetId(1), TableKind::Column, &[0]);
    let half = |spec: &GraphSpec| {
        let d = &crate::series::column_dists(&t, spec)[0].2;
        d.hi - d.center
    };
    spec.error_kind = variance_core::graph::ErrorKind::Sd;
    assert!((half(&spec) - 2.0).abs() < 1e-12);
    spec.error_kind = variance_core::graph::ErrorKind::Sem;
    assert!((half(&spec) - 1.0).abs() < 1e-12);
    spec.error_kind = variance_core::graph::ErrorKind::Ci95;
    assert!((half(&spec) - 3.182_446_305_284_263).abs() < 1e-9);
    spec.error_kind = variance_core::graph::ErrorKind::Range;
    assert_eq!(half(&spec), 0.0);
}

#[test]
fn layout_items_turn_by_quarter_turns() {
    use crate::display::{DisplayList, Prim};
    use variance_core::style::Color;
    // A 10 × 5 graph: a line along its top edge and a horizontal text.
    let mut g = DisplayList::new(10.0, 5.0, None);
    g.line((0.0, 0.0), (10.0, 0.0), crate::Stroke::solid(Color::BLACK, 1.0), Tag::None);
    g.text(
        5.0,
        2.5,
        "Y".to_string(),
        crate::Font::new("Arial", 10.0),
        Color::BLACK,
        crate::HAlign::Center,
        crate::VAlign::Middle,
        0.0,
        Tag::None,
    );
    // A quarter turn counter-clockwise: the top edge becomes the left edge, the text reads
    // upwards.
    let mut page = DisplayList::new(100.0, 100.0, None);
    page.append_rotated(&g, 20.0, 30.0, 2.0, 1, None);
    let line = page.items.iter().find_map(|i| match &i.prim {
        Prim::Line { points, .. } => Some(points.clone()),
        _ => None,
    });
    assert_eq!(line, Some(vec![(20.0, 50.0), (20.0, 30.0)]));
    let angle = page.items.iter().find_map(|i| match &i.prim {
        Prim::Text { angle, x, y, .. } => Some((*angle, *x, *y)),
        _ => None,
    });
    assert_eq!(angle, Some((90.0, 25.0, 40.0)));
    // In a layout, the box of a turned graph is filled with its width and height swapped.
    let mut item = variance_core::layout::LayoutItem::linked(SheetId(1), 0.0, 0.0, 10.0, 10.0);
    item.rotation = -90.0;
    assert_eq!(item.quarter_turns(), 3);
}

#[test]
fn layout_placeholders_snapshots_crop_and_free_rotation() {
    use crate::Prim;
    use variance_core::layout::{LayoutItem, LayoutSpec};
    use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

    let mut p = Project::new();
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
    for r in 0..3 {
        t.set_number(GridCol::X, r, r as f64 + 1.0);
        t.set_number(GridCol::Y(0, 0), r, (r + 1) as f64 * 10.0);
    }
    let tid = p.add_sheet("XY", SheetContent::Data(t)).unwrap();
    let gid = p
        .add_sheet("Graph", SheetContent::Graph(GraphSpec::new(tid, TableKind::XY, &[0])))
        .unwrap();
    let gdl = render_graph(&p, gid, RenderOptions::default());
    let snap = export(&gdl, ExportFormat::Png, ExportSettings::default()).unwrap();

    let mut l = LayoutSpec::default();
    let mut free_rot = LayoutItem::linked(gid, 20.0, 20.0, 220.0, 180.0);
    free_rot.rotation = 30.0;
    free_rot.crop = [0.05, 0.05, 0.05, 0.05];
    free_rot.scale_pct = Some(80.0);
    let mut snap_item = LayoutItem::linked(gid, 260.0, 20.0, 220.0, 180.0);
    snap_item.snapshot = Some(snap);
    snap_item.rotation = 15.0;
    let ph = LayoutItem::empty_placeholder(20.0, 220.0, 220.0, 180.0);
    l.items = vec![free_rot, snap_item, ph];
    let lid = p.add_sheet("Layout", SheetContent::Layout(l)).unwrap();

    let dl = render_layout(&p, lid, RenderOptions::default());
    assert!(dl.items.iter().any(|it| it.tag == Tag::LayoutItem(0)));
    assert!(
        dl.items
            .iter()
            .any(|it| matches!(it.prim, Prim::Image { .. }) && it.tag == Tag::LayoutItem(1))
    );
    assert!(dl.items.iter().any(|it| {
        matches!(&it.prim, Prim::Text { text, .. } if text.contains("Graph placeholder"))
            && it.tag == Tag::LayoutItem(2)
    }));

    // Removing the original graph removes linked item 0, but keeps snapshot (1) and placeholder (2).
    p.remove_sheet(gid);
    let kept = &p.sheet(lid).unwrap().as_layout().unwrap().items;
    assert_eq!(kept.len(), 2);
    assert!(kept[0].snapshot.is_some());
    assert!(kept[1].placeholder);
}

#[test]
fn multi_table_graphs_and_per_series_placement() {
    use variance_core::graph::{GraphKind, GraphSpec, SeriesPlacement};
    use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

    let mut p = Project::new();
    let mut t1 = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
    t1.datasets[0].title = "Primary XY".into();
    for r in 0..3 {
        t1.set_number(GridCol::X, r, r as f64 + 1.0);
        t1.set_number(GridCol::Y(0, 0), r, 10.0 + r as f64 * 5.0);
    }
    let mut t2 = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 3);
    t2.datasets[0].title = "Second Table".into();
    for r in 0..3 {
        t2.set_number(GridCol::X, r, r as f64 + 1.0);
        t2.set_number(GridCol::Y(0, 0), r, 40.0 + r as f64 * 10.0);
    }
    let s1 = p.add_sheet("Table 1", SheetContent::Data(t1)).unwrap();
    let s2 = p.add_sheet("Table 2", SheetContent::Data(t2)).unwrap();
    let mut spec = GraphSpec::new(s1, TableKind::XY, &[0]);
    spec.datasets.push(spec.plotted_from(s2, None, 0, 1));
    assert!(spec.references().contains(&s1) && spec.references().contains(&s2));
    let gid = p.add_sheet("Combined XY", SheetContent::Graph(spec)).unwrap();
    let svg = crate::svg::to_svg(&render_graph(&p, gid, RenderOptions::default()));
    assert!(svg.contains("Primary XY") && svg.contains("Second Table"));

    // Per-series stacking and superimposition on a grouped graph combining two tables.
    let mut g1 = DataTable::new(TableKind::Grouped, YFormat::Replicates, 1, 2, 2);
    g1.datasets[0].title = "Base".into();
    g1.datasets[1].title = "Stacked".into();
    for r in 0..2 {
        g1.set_number(GridCol::Y(0, 0), r, 10.0);
        g1.set_number(GridCol::Y(1, 0), r, 15.0);
    }
    let gs = p.add_sheet("Grouped", SheetContent::Data(g1)).unwrap();
    let mut gspec = GraphSpec::new(gs, TableKind::Grouped, &[0, 1]);
    gspec.kind = GraphKind::GroupedInterleaved;
    gspec.datasets[0].placement = SeriesPlacement::Stacked;
    gspec.datasets[1].placement = SeriesPlacement::Stacked;
    let mut extra = gspec.plotted_from(s2, None, 0, 2);
    extra.placement = SeriesPlacement::Superimposed;
    gspec.datasets.push(extra);
    let ggid = p.add_sheet("Mixed Placement", SheetContent::Graph(gspec)).unwrap();
    let dl = render_graph(&p, ggid, RenderOptions::default());
    assert!(dl.items.iter().any(|it| it.tag == Tag::DataSet(2)));
}

/// Two tables of the type, and a graph of the first data set of each.
fn graph_of_two_tables(kind: TableKind, graph: GraphKind) -> (Project, GraphSpec, SheetId) {
    let (mut p, first) = project_with(kind, 8, 1, 1);
    let mut t = p.sheet(first).unwrap().as_table().unwrap().clone();
    for r in 0..8 {
        let v = if kind == TableKind::Survival { f64::from(r % 3 != 0) } else { 40.0 - r as f64 };
        t.set_number(GridCol::Y(0, 0), r, v);
    }
    t.datasets[0].title = "From the second table".into();
    let second = p.add_sheet("Data 2", SheetContent::Data(t)).unwrap();
    let mut spec = GraphSpec::new(first, kind, &[0]);
    spec.set_kind(graph);
    let foreign = spec.plotted_from(second, None, 0, 1);
    spec.datasets.push(foreign);
    (p, spec, second)
}

#[test]
fn survival_curves_of_another_table_have_its_error_bars_and_censored_subjects() {
    let (p, spec, second) = graph_of_two_tables(TableKind::Survival, GraphKind::SurvivalErrors);
    let mut alone = GraphSpec::new(second, TableKind::Survival, &[0]);
    alone.set_kind(GraphKind::SurvivalErrors);
    // The same curve on the same axes, plotted from its own table: the same lines.
    let lines = |spec: &GraphSpec, i: usize| -> Vec<Vec<(f32, f32)>> {
        let list = crate::graph::render_spec(&p, spec, RenderOptions::default());
        let area = list.items.iter().find(|it| it.tag == Tag::PlotArea).unwrap();
        let crate::Prim::Rect { x: x0, y: y0, .. } = area.prim else { panic!("plot area") };
        list.items
            .iter()
            .filter(|it| it.tag == Tag::DataSet(i))
            .filter_map(|it| match &it.prim {
                crate::Prim::Line { points, .. } => {
                    Some(points.iter().map(|&(x, y)| (x - x0, y - y0)).collect())
                }
                _ => None,
            })
            .collect()
    };
    let (foreign, own) = (lines(&spec, 1), lines(&alone, 0));
    assert!(own.len() > 6, "a curve, its error bars and its ticks");
    assert_eq!(foreign.len(), own.len());
    for (a, b) in foreign.iter().flatten().zip(own.iter().flatten()) {
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "{a:?} {b:?}");
    }
}

#[test]
fn heat_maps_show_the_visible_data_sets_and_those_of_other_tables() {
    let (p, mut spec, _) = graph_of_two_tables(TableKind::Grouped, GraphKind::GroupedHeatmap);
    spec.heatmap.show_values = true;
    let texts = |spec: &GraphSpec| -> Vec<String> {
        crate::graph::render_spec(&p, spec, RenderOptions::default())
            .items
            .iter()
            .filter_map(|it| match &it.prim {
                crate::Prim::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let has = |t: &[String], s: &str| t.iter().any(|x| x == s);
    let both = texts(&spec);
    // The values 40 to 33 are those of the second table.
    assert!(has(&both, "40") && has(&both, "33") && has(&both, "From the second table"));
    spec.datasets[1].visible = false;
    let first = texts(&spec);
    assert!(!has(&first, "40") && !has(&first, "From the second table"));
}

#[test]
fn parts_have_the_color_of_their_legend_entry() {
    let mut p = Project::new();
    let mut t = DataTable::new(TableKind::PartsOfWhole, YFormat::Replicates, 1, 1, 4);
    // The second category has no part: the next ones keep their own colors.
    for (r, v) in [30.0, 0.0, 20.0, 50.0].into_iter().enumerate() {
        t.row_titles[r] = format!("Category {}", r + 1);
        t.set_number(GridCol::Y(0, 0), r, v);
    }
    let data = p.add_sheet("Parts", SheetContent::Data(t)).unwrap();
    for &kind in GraphKind::for_table(TableKind::PartsOfWhole) {
        let mut spec = GraphSpec::new(data, TableKind::PartsOfWhole, &[0]);
        spec.set_kind(kind);
        let list = crate::graph::render_spec(&p, &spec, RenderOptions::default());
        let mut colors = Vec::new();
        for it in list.items.iter().filter(|it| matches!(it.tag, Tag::DataSet(_))) {
            if let crate::Prim::Polygon { fill: Some(c), .. }
            | crate::Prim::Rect { fill: Some(c), .. }
            | crate::Prim::Circle { fill: Some(c), .. } = &it.prim
                && !colors.contains(c)
            {
                colors.push(*c);
            }
        }
        let scheme = variance_core::style::scheme_by_name(&spec.color_scheme);
        assert_eq!(colors, [0, 2, 3].map(|r| scheme.color(r)), "{kind:?}");
    }
}

#[test]
fn pairwise_brackets_are_tagged_and_vertically_offsettable() {
    use crate::Prim;
    use variance_core::ParamSet;
    use variance_core::graph::{GraphKind, GraphSpec, PairwiseLabel, PairwiseSpec};
    use variance_core::results::{PlotComparison, ResultBook, ResultsSheet};
    use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

    let mut p = Project::new();
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 3);
    t.datasets[0].title = "Ctrl".into();
    t.datasets[1].title = "Drug".into();
    for r in 0..3 {
        t.set_number(GridCol::Y(0, 0), r, 10.0 + r as f64);
        t.set_number(GridCol::Y(1, 0), r, 20.0 + r as f64);
    }
    let tid = p.add_sheet("Data", SheetContent::Data(t)).unwrap();
    let mut book = ResultBook::default();
    book.comparisons.push(PlotComparison { a: 0, b: 1, row: None, p: 0.002 });
    let mut rs = ResultsSheet::new("anova1", tid, ParamSet::default());
    rs.book = Some(book);
    let rid = p.add_sheet("ANOVA", SheetContent::Results(rs)).unwrap();
    let mut spec = GraphSpec::new(tid, TableKind::Column, &[0, 1]);
    spec.kind = GraphKind::ColumnBar;
    spec.pairwise = Some(PairwiseSpec {
        results: rid,
        label: PairwiseLabel::Asterisks,
        threshold: None,
        font_size: 10.0,
        line_width: 1.0,
        hidden: Vec::new(),
        prefix: "P = ".into(),
        color: None,
        offsets: Vec::new(),
    });
    let gid = p.add_sheet("Graph", SheetContent::Graph(spec)).unwrap();
    let dl0 = render_graph(&p, gid, RenderOptions::default());
    let y0 = dl0
        .items
        .iter()
        .find_map(|it| match (&it.prim, it.tag) {
            (Prim::Line { points, .. }, Tag::PairwiseBracket(0, 1)) if points.len() == 2 => {
                Some(points[0].1.min(points[1].1))
            }
            _ => None,
        })
        .expect("pairwise bracket tagged");
    // Apply a vertical drag offset of -18 pt (upwards) and verify the bracket moves by -18 pt.
    p.sheet_mut(gid)
        .unwrap()
        .as_graph_mut()
        .unwrap()
        .pairwise
        .as_mut()
        .unwrap()
        .add_offset(0, 1, -18.0);
    let dl1 = render_graph(&p, gid, RenderOptions::default());
    let y1 = dl1
        .items
        .iter()
        .find_map(|it| match (&it.prim, it.tag) {
            (Prim::Line { points, .. }, Tag::PairwiseBracket(0, 1)) if points.len() == 2 => {
                Some(points[0].1.min(points[1].1))
            }
            _ => None,
        })
        .expect("shifted pairwise bracket tagged");
    assert!((y1 - (y0 - 18.0)).abs() < 1e-3, "expected y1={} ≈ {}", y1, y0 - 18.0);
}

#[test]
fn raincloud_and_superplot_render_cleanly_with_legend() {
    use variance_core::table::{DataTable, GridCol, YFormat};
    // 1. Raincloud plot on a One-factor table draws half-violin polygon, box, and raw points.
    let (mut p_col, tid_col) = project_with(TableKind::Column, 12, 2, 1);
    let mut rc = GraphSpec::new(tid_col, TableKind::Column, &[0, 1]);
    rc.set_kind(GraphKind::ColumnRaincloud);
    let dl_rc = crate::graph::render_spec(&p_col, &rc, RenderOptions::default());
    let svg_rc =
        String::from_utf8(export(&dl_rc, ExportFormat::Svg, ExportSettings::default()).unwrap())
            .unwrap();
    assert!(svg_rc.contains("<polygon"), "raincloud should draw half-violin density polygons");
    assert!(svg_rc.contains("<rect"), "raincloud should draw slender box plots");
    assert!(svg_rc.contains("<circle"), "raincloud should draw jittered raw values");

    // 2. SuperPlot on a Nested table draws replicate-colored technical points, biological means,
    //    and a replicate legend using subcolumn titles.
    let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, 3, 2, 5);
    t.datasets[0].title = "Control".into();
    t.datasets[1].title = "Treated".into();
    t.datasets[0].subcolumn_titles = vec!["Mouse 1".into(), "Mouse 2".into(), "Mouse 3".into()];
    t.datasets[1].subcolumn_titles = vec!["Mouse 1".into(), "Mouse 2".into(), "Mouse 3".into()];
    for d in 0..2 {
        for sub in 0..3 {
            for r in 0..5 {
                let val = 10.0 + d as f64 * 6.0 + sub as f64 * 1.5 + r as f64 * 0.4;
                t.set_number(GridCol::Y(d, sub), r, val);
            }
        }
    }
    let tid_nest = p_col.add_sheet("Nested", SheetContent::Data(t)).unwrap();
    let sp = GraphSpec::new(tid_nest, TableKind::Nested, &[0, 1]);
    assert_eq!(sp.kind, GraphKind::NestedSuperPlot);
    let dl_sp = crate::graph::render_spec(&p_col, &sp, RenderOptions::default());
    let svg_sp =
        String::from_utf8(export(&dl_sp, ExportFormat::Svg, ExportSettings::default()).unwrap())
            .unwrap();
    assert!(svg_sp.contains("Mouse 1") && svg_sp.contains("Mouse 3"), "legend lists replicates");
    assert!(dl_sp.items.iter().filter(|i| i.tag == Tag::DataSet(0)).count() >= 18);
}

#[test]
fn content_bounds_ignores_transparent_placeholders() {
    use crate::display::DisplayList;
    use variance_core::style::Color;

    let mut dl = DisplayList::new(200.0, 150.0, Some(Color::WHITE));
    // Invisible hit-test rect covering a large canvas area must not expand content_bounds.
    dl.rect(0.0, 0.0, 200.0, 150.0, Some(Color::TRANSPARENT), None, Tag::PlotArea);
    assert_eq!(dl.content_bounds(), None);
    dl.line((40.0, 20.0), (120.0, 80.0), crate::Stroke::solid(Color::BLACK, 2.0), Tag::XAxis);
    let (x0, y0, x1, y1) = dl.content_bounds().expect("visible line has bounds");
    assert!((x0 - 39.0).abs() < 1e-4);
    assert!((y0 - 19.0).abs() < 1e-4);
    assert!((x1 - 121.0).abs() < 1e-4);
    assert!((y1 - 81.0).abs() < 1e-4);
}
