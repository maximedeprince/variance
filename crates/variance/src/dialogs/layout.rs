//! Layout and annotation placement dialogs: Arrange Graphs on a Layout, Add Graph to Layout,
//! Page Size, Format Object, Position Object, Embedded Table, and Insert Constant/Result.

use super::{buttons, window};
use crate::app::App;
use crate::commands::Cmd;
use crate::i18n::tr;
use crate::objects::ObjectOp;
use eframe::egui;
use variance_engine::Session;
use variance_engine::core::graph::{Annotation, TableSource};
use variance_engine::core::layout::{LayoutItem, PageSize, PaperName};
use variance_engine::core::{SheetId, SheetKind};

/// Layout arrangement dialog state.
pub struct LayoutState {
    /// Available graphs as `(sheet_id, name, included)`.
    graphs: Vec<(SheetId, String, bool)>,
    /// Grid row count for arranging the selected graphs.
    rows: usize,
    /// Grid column count for arranging the selected graphs.
    cols: usize,
    /// Page orientation (`true` for landscape, `false` for portrait).
    landscape: bool,
    /// Fill any leftover grid slots with empty graph placeholders.
    fill_placeholders: bool,
    /// Layout rearranged (`None`: a new layout is created).
    target: Option<SheetId>,
}

impl LayoutState {
    /// Dialog creating a new layout with every graph.
    pub fn new(s: &Session) -> Self {
        let graphs: Vec<(SheetId, String, bool)> = s
            .sheets(SheetKind::Graph)
            .into_iter()
            .map(|g| (g, s.project.sheet(g).map_or_else(String::new, |x| x.name.clone()), true))
            .collect();
        let n = graphs.len().max(1);
        let cols = (n as f64).sqrt().ceil() as usize;
        Self {
            rows: n.div_ceil(cols),
            cols,
            landscape: cols > 1,
            fill_placeholders: false,
            graphs,
            target: None,
        }
    }

    /// Dialog rearranging the graphs of an existing layout: its graphs come first and
    /// checked, in their order; the other graphs can be added.
    pub fn rearrange(s: &Session, layout: SheetId) -> Self {
        let mut st = Self::new(s);
        let Some(l) = s.project.sheet(layout).and_then(|x| x.as_layout()) else { return st };
        let placed: Vec<SheetId> =
            l.items.iter().filter(|i| !i.placeholder).map(|i| i.graph).collect();
        let name = |g: SheetId| s.project.sheet(g).map_or_else(String::new, |x| x.name.clone());
        let mut graphs: Vec<(SheetId, String, bool)> =
            placed.iter().map(|&g| (g, name(g), true)).collect();
        graphs.extend(
            st.graphs.iter().filter(|g| !placed.contains(&g.0)).map(|g| (g.0, g.1.clone(), false)),
        );
        let n = placed.len().max(1);
        let cols = (n as f64).sqrt().ceil() as usize;
        st.rows = n.div_ceil(cols);
        st.cols = cols;
        st.landscape = l.landscape;
        st.fill_placeholders = l.items.iter().any(|i| i.placeholder);
        st.graphs = graphs;
        st.target = Some(layout);
        st
    }
}

/// Shows the Arrange Graphs on a Layout dialog; returns `false` once closed.
pub(super) fn layout(ctx: &egui::Context, app: &mut App, st: &mut LayoutState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Arrange Graphs on a Layout").default_width(420.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Rows"));
            ui.add(egui::DragValue::new(&mut st.rows).range(1..=10));
            ui.label(tr("Columns"));
            ui.add(egui::DragValue::new(&mut st.cols).range(1..=10));
            ui.checkbox(&mut st.landscape, tr("Landscape"));
        });
        ui.checkbox(&mut st.fill_placeholders, tr("Fill empty cells with graph placeholders"));
        ui.strong(tr("Graphs:"));
        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
            for (_, n, on) in &mut st.graphs {
                ui.checkbox(on, n.as_str());
            }
        });
        ui.horizontal(|ui| {
            let current_layout = st.target;
            if ui
                .button(tr(if current_layout.is_some() {
                    "Rearrange this layout"
                } else {
                    "Create layout"
                }))
                .clicked()
            {
                let graphs: Vec<SheetId> = st.graphs.iter().filter(|g| g.2).map(|g| g.0).collect();
                let fill = st.fill_placeholders;
                let (rows, cols, land) = (st.rows, st.cols, st.landscape);
                let r = match current_layout {
                    Some(id) => app.session.edit_layout(id, "Arrange graphs", |l| {
                        l.landscape = land;
                        l.arrange_grid_with_placeholders(&graphs, rows, cols, fill);
                    }),
                    None => app.session.new_layout(&graphs, rows, cols, land).and_then(|id| {
                        if fill {
                            app.session.edit_layout(id, "Add placeholders", |l| {
                                l.arrange_grid_with_placeholders(&graphs, rows, cols, true);
                            })
                        } else {
                            Ok(())
                        }
                    }),
                };
                match r {
                    Ok(()) => close = true,
                    Err(e) => app.status(e.to_string()),
                }
            }
            if ui.button(tr("Cancel")).clicked() {
                close = true;
            }
        });
    });
    open && !close
}

/// State of the "Add a Graph to the Layout" (or assign placeholder) dialog.
pub struct PlaceGraphState {
    /// Target layout sheet.
    pub layout: SheetId,
    /// When `Some(idx)`, replaces placeholder `idx` with the first chosen graph.
    pub replace_item: Option<usize>,
    /// Candidate graphs as `(sheet_id, name, checked)`.
    pub graphs: Vec<(SheetId, String, bool)>,
    /// Keep the placed graph live-linked (`true`) or freeze as a 300 dpi snapshot (`false`).
    pub linked: bool,
    /// Fit to frame (`false`) or use [`PlaceGraphState::scale_pct`] (`true`).
    pub custom_scale: bool,
    /// Explicit scale percentage when [`PlaceGraphState::custom_scale`] is `true`.
    pub scale_pct: f32,
    /// Free rotation angle in degrees counter-clockwise.
    pub rotation: f32,
    /// Fractional crop percentages `[left, top, right, bottom]` in `0.0..=45.0`.
    pub crop_pct: [f32; 4],
    /// Draw a thin black border around the frame.
    pub border: bool,
}

impl PlaceGraphState {
    /// Dialog for adding one or more graphs (or an empty placeholder) onto `layout`.
    pub fn new(s: &Session, layout: SheetId) -> Self {
        let graphs = s
            .sheets(SheetKind::Graph)
            .into_iter()
            .map(|g| (g, s.project.sheet(g).map_or_else(String::new, |x| x.name.clone()), false))
            .collect();
        Self {
            layout,
            replace_item: None,
            graphs,
            linked: true,
            custom_scale: false,
            scale_pct: 100.0,
            rotation: 0.0,
            crop_pct: [0.0; 4],
            border: false,
        }
    }

    /// Dialog for assigning a graph into placeholder `index` of `layout`.
    pub fn for_placeholder(s: &Session, layout: SheetId, index: usize) -> Self {
        let mut st = Self::new(s, layout);
        st.replace_item = Some(index);
        if let Some(first) = st.graphs.first_mut() {
            first.2 = true;
        }
        st
    }
}

/// Shows the Add a Graph to the Layout dialog; returns `false` once closed.
pub(super) fn place_graph(ctx: &egui::Context, app: &mut App, st: &mut PlaceGraphState) -> bool {
    let mut open = true;
    let mut close = false;
    let title = if st.replace_item.is_some() {
        "Assign Graph to Placeholder"
    } else {
        "Add a Graph to the Layout"
    };
    window(title).default_width(440.0).open(&mut open).show(ctx, |ui| {
        place_graph_list(ui, st);
        place_graph_options(ui, st);
        ui.separator();
        ui.horizontal(|ui| {
            if st.replace_item.is_none() && ui.button(tr("Add empty placeholder")).clicked() {
                add_empty_placeholder(app, st.layout);
                close = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::primary_button(ui, "OK").clicked() {
                    commit_place_graph(app, st);
                    close = true;
                }
                if crate::theme::secondary_button(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Graph selection list (single-select for placeholders, multi-select for adding).
fn place_graph_list(ui: &mut egui::Ui, st: &mut PlaceGraphState) {
    ui.strong(tr(if st.replace_item.is_some() { "Choose a graph:" } else { "Graphs to add:" }));
    let single = st.replace_item.is_some();
    let mut picked: Option<usize> = None;
    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
        for (idx, (_, name, on)) in st.graphs.iter_mut().enumerate() {
            if single {
                if ui.radio(*on, name.as_str()).clicked() {
                    picked = Some(idx);
                }
            } else {
                ui.checkbox(on, name.as_str());
            }
        }
    });
    if let Some(p) = picked {
        for (idx, (_, _, on)) in st.graphs.iter_mut().enumerate() {
            *on = idx == p;
        }
    }
}

/// Link/snapshot, scale, free rotation, crop, and border options in Add a Graph to the Layout.
fn place_graph_options(ui: &mut egui::Ui, st: &mut PlaceGraphState) {
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(tr("Link mode:"));
        ui.radio_value(&mut st.linked, true, tr("Linked (updates automatically)"));
        ui.radio_value(&mut st.linked, false, tr("Snapshot (frozen copy)"));
    });
    ui.horizontal(|ui| {
        ui.label(tr("Scale:"));
        ui.radio_value(&mut st.custom_scale, false, tr("Fit frame"));
        ui.radio_value(&mut st.custom_scale, true, tr("Custom"));
        if st.custom_scale {
            ui.add(egui::DragValue::new(&mut st.scale_pct).range(10.0..=300.0).suffix("%"));
        }
    });
    ui.horizontal(|ui| {
        ui.label(tr("Rotation:"));
        ui.add(egui::DragValue::new(&mut st.rotation).range(-180.0..=180.0).suffix("°"));
        for deg in [0.0, 90.0, 180.0, 270.0] {
            if ui.small_button(format!("{deg:.0}°")).clicked() {
                st.rotation = deg;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(tr("Crop (%):"));
        for (k, lbl) in ["L ", "T ", "R ", "B "].iter().enumerate() {
            ui.add(
                egui::DragValue::new(&mut st.crop_pct[k]).prefix(*lbl).range(0.0..=45.0).speed(0.5),
            );
        }
    });
    ui.checkbox(&mut st.border, tr("Draw frame border"));
}

/// Inserts a blank placeholder frame below the lowest existing item on `layout`.
fn add_empty_placeholder(app: &mut App, layout: SheetId) {
    let r = app.session.edit_layout(layout, "Add placeholder", |l| {
        let (pw, _) = l.dimensions();
        let y = l.items.iter().map(|it| it.y + it.h).fold(36.0, f32::max) + 12.0;
        let w = (pw - 72.0).min(260.0);
        l.items.push(LayoutItem::empty_placeholder(36.0, y, w, 190.0));
    });
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Captures a 300 dpi PNG snapshot of graph `g` when detached mode is requested.
fn capture_graph_snapshot(app: &App, g: SheetId) -> Option<Vec<u8>> {
    let dl = app.session.render(g)?;
    let settings = variance_engine::render::ExportSettings { dpi: 300.0, ..Default::default() };
    variance_engine::render::export(&dl, variance_engine::render::ExportFormat::Png, settings).ok()
}

/// Commits the configured graph placement or placeholder assignment to the layout.
fn commit_place_graph(app: &mut App, st: &PlaceGraphState) {
    let chosen: Vec<SheetId> = st.graphs.iter().filter(|g| g.2).map(|g| g.0).collect();
    if chosen.is_empty() {
        return;
    }
    let crop = [
        st.crop_pct[0] / 100.0,
        st.crop_pct[1] / 100.0,
        st.crop_pct[2] / 100.0,
        st.crop_pct[3] / 100.0,
    ];
    let scale_pct = st.custom_scale.then_some(st.scale_pct);
    let prepared: Vec<(SheetId, f32, f32, Option<Vec<u8>>)> = chosen
        .iter()
        .filter_map(|&g| {
            let dl = app.session.render(g)?;
            let snap = (!st.linked).then(|| capture_graph_snapshot(app, g)).flatten();
            Some((g, dl.width, dl.height, snap))
        })
        .collect();
    let (rotation, border, replace_item) = (st.rotation, st.border, st.replace_item);
    let r = app.session.edit_layout(st.layout, "Place graph", |l| {
        if let Some(idx) = replace_item {
            if let (Some(slot), Some((g, _, _, snap))) =
                (l.items.get_mut(idx), prepared.into_iter().next())
            {
                slot.graph = g;
                slot.placeholder = false;
                slot.snapshot = snap;
                slot.rotation = rotation;
                slot.crop = crop;
                slot.scale_pct = scale_pct;
                slot.border = border;
            }
            return;
        }
        let (pw, _) = l.dimensions();
        let mut y = l.items.iter().map(|it| it.y + it.h).fold(36.0, f32::max) + 12.0;
        for (g, w, h, snap) in prepared {
            let s = ((pw - 72.0) / w.max(1.0)).min(1.0);
            let mut item = LayoutItem::linked(g, 36.0, y, w * s, h * s);
            item.border = border;
            item.rotation = rotation;
            item.scale_pct = scale_pct;
            item.crop = crop;
            item.snapshot = snap;
            l.items.push(item);
            y += h * s + 12.0;
        }
    });
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Paper and orientation of a layout.
pub struct PageSizeState {
    /// Target layout sheet being edited.
    layout: SheetId,
    /// Working paper dimensions.
    page: PageSize,
    /// Whether the page is oriented horizontally.
    landscape: bool,
}

impl PageSizeState {
    /// Dialog for a layout.
    pub fn new(app: &App, layout: SheetId) -> Option<Self> {
        let l = app.session.project.sheet(layout)?.as_layout()?;
        Some(Self { layout, page: l.page, landscape: l.landscape })
    }
}

/// Shows the Page Size dialog for a layout; returns `false` once closed.
pub(super) fn page_size(ctx: &egui::Context, app: &mut App, st: &mut PageSizeState) -> bool {
    let mut open = true;
    let mut close = false;
    window("Page Size").open(&mut open).show(ctx, |ui| {
        ui.horizontal_wrapped(|ui| {
            for p in PageSize::STANDARD {
                if ui.selectable_label(st.page.name == p.name, tr(p.name.label())).clicked() {
                    st.page = p;
                }
            }
            if ui
                .selectable_label(st.page.name == PaperName::Custom, tr(PaperName::Custom.label()))
                .clicked()
            {
                st.page.name = PaperName::Custom;
            }
        });
        if st.page.name == PaperName::Custom {
            ui.horizontal(|ui| {
                ui.label(tr("Width (pt)"));
                ui.add(egui::DragValue::new(&mut st.page.width).range(100.0..=3000.0));
                ui.label(tr("Height (pt)"));
                ui.add(egui::DragValue::new(&mut st.page.height).range(100.0..=3000.0));
            });
        }
        ui.horizontal(|ui| {
            ui.label(tr("Journal preset:"));
            crate::theme::combo_box("ps_journal")
                .width(230.0)
                .selected_text(tr("Apply preset…"))
                .show_ui(ui, |ui| {
                    for preset in variance_engine::core::layout::JournalPreset::ALL {
                        if ui.selectable_label(false, tr(preset.label)).clicked() {
                            st.page = preset.page_size();
                            st.landscape = false;
                        }
                    }
                });
        });
        ui.checkbox(&mut st.landscape, tr("Landscape"));
        let (ok, cancel) = buttons(ui);
        if ok {
            let (page, landscape) = (st.page, st.landscape);
            if let Err(e) = app.session.edit_layout(st.layout, "Page size", |l| {
                l.page = page;
                l.landscape = landscape;
            }) {
                app.status(e.to_string());
            }
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Format Object: the settings of a drawing, picture, text or embedded table, applied as
/// they are changed (the changes made in a row are one undo step).
pub(super) fn format_object(ctx: &egui::Context, app: &mut App, id: SheetId, index: usize) -> bool {
    let annotations = match app.session.project.sheet(id).map(|s| &s.content) {
        Some(variance_engine::core::SheetContent::Graph(g)) => g.annotations.clone(),
        Some(variance_engine::core::SheetContent::Layout(l)) => l.annotations.clone(),
        _ => return false,
    };
    let Some(mut a) = annotations.get(index).cloned() else { return false };
    let before = a.clone();
    let mut open = true;
    let mut close = false;
    let mut delete = false;
    window("Format Object").default_width(380.0).open(&mut open).show(ctx, |ui| {
        crate::inspector::annotation_editor(ui, &mut a);
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button(tr("Delete object")).clicked() {
                delete = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(tr("Close")).min_size(egui::vec2(80.0, 24.0))).clicked()
                {
                    close = true;
                }
            });
        });
    });
    let is_graph = app.session.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Graph);
    if delete {
        app.cmd(Cmd::Object(ObjectOp::Delete));
        return false;
    }
    if a != before {
        let r = if is_graph {
            app.session.edit_graph_live(id, "Format object", |g| {
                if let Some(x) = g.annotations.get_mut(index) {
                    *x = a;
                }
            })
        } else {
            app.session.edit_layout_live(id, "Format object", |l| {
                if let Some(x) = l.annotations.get_mut(index) {
                    *x = a;
                }
            })
        };
        if let Err(e) = r {
            app.status(e.to_string());
        }
    }
    open && !close
}

/// Shows the Position Object dialog for exact left/top/width/height placement.
pub(super) fn position(ctx: &egui::Context, app: &mut App, v: &mut [f32; 4]) -> bool {
    let mut open = true;
    let mut close = false;
    window("Position Object").open(&mut open).show(ctx, |ui| {
        egui::Grid::new("pos").num_columns(2).show(ui, |ui| {
            for (k, label) in
                ["Left (pt)", "Top (pt)", "Width (pt)", "Height (pt)"].iter().enumerate()
            {
                ui.label(tr(label));
                ui.add(egui::DragValue::new(&mut v[k]).speed(0.5));
                ui.end_row();
            }
        });
        let (ok, cancel) = buttons(ui);
        if ok {
            crate::objects::apply(app, ObjectOp::Position(v[0], v[1], v[2], v[3]));
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Embedded table placed on a graph or layout.
pub struct EmbeddedTable {
    /// Target graph or layout sheet receiving the embedded table.
    sheet: SheetId,
    /// Selected source data or results sheet.
    source: Option<SheetId>,
    /// Table slice or results tab selected for display.
    part: TableSource,
    /// Font size of embedded table text in points.
    size: f32,
    /// Draw cell grid lines around values.
    grid: bool,
    /// Render the header row in bold.
    bold_header: bool,
    /// Maximum number of rows shown in the embedded table.
    max_rows: usize,
}

impl EmbeddedTable {
    /// Dialog for the current graph or layout.
    pub fn new(sheet: SheetId) -> Self {
        Self {
            sheet,
            source: None,
            part: TableSource::Data,
            size: 9.0,
            grid: true,
            bold_header: true,
            max_rows: 20,
        }
    }
}

/// Shows the Embedded Table placement dialog; returns `false` once closed.
pub(super) fn embedded_table(ctx: &egui::Context, app: &mut App, st: &mut EmbeddedTable) -> bool {
    let mut open = true;
    let mut close = false;
    window("Embedded Table").default_width(420.0).open(&mut open).show(ctx, |ui| {
        embedded_table_form(ui, app, st);
        let (ok, cancel) = buttons(ui);
        if ok {
            commit_embedded_table(app, st);
            close = true;
        }
        close |= cancel;
    });
    open && !close
}

/// Source sheet, results tab/output, font size, row limit, and grid checkboxes.
fn embedded_table_form(ui: &mut egui::Ui, app: &App, st: &mut EmbeddedTable) {
    let candidates: Vec<(SheetId, String, SheetKind)> = app
        .session
        .project
        .sheets
        .iter()
        .filter(|s| matches!(s.kind(), SheetKind::Data | SheetKind::Results))
        .map(|s| (s.id, s.name.clone(), s.kind()))
        .collect();
    let name = st
        .source
        .and_then(|id| candidates.iter().find(|c| c.0 == id))
        .map_or_else(|| tr("Choose a sheet").into_owned(), |c| c.1.clone());
    crate::theme::combo_box_label(tr("Sheet")).selected_text(name).width(260.0).show_ui(ui, |ui| {
        for (id, n, k) in &candidates {
            if ui
                .selectable_label(
                    st.source == Some(*id),
                    format!("{n} ({})", crate::i18n::section_name(*k)),
                )
                .clicked()
            {
                st.source = Some(*id);
                st.part = if *k == SheetKind::Results {
                    TableSource::ResultsTab(0)
                } else {
                    TableSource::Data
                };
            }
        }
    });
    if let Some(book) = st
        .source
        .and_then(|id| app.session.project.sheet(id))
        .and_then(|s| s.as_results())
        .and_then(|r| r.book.as_ref())
    {
        let mut tab = match st.part {
            TableSource::ResultsTab(i) => i,
            TableSource::Data => usize::MAX,
        };
        crate::theme::combo_box_label(tr("Part"))
            .selected_text(
                book.tabs.get(tab).map_or_else(|| tr("Output table"), |t| t.name.as_str().into()),
            )
            .show_ui(ui, |ui| {
                for (i, t) in book.tabs.iter().enumerate() {
                    ui.selectable_value(&mut tab, i, &t.name);
                }
                if !book.outputs.is_empty() {
                    ui.selectable_value(&mut tab, usize::MAX, tr("Output table"));
                }
            });
        st.part = if tab == usize::MAX { TableSource::Data } else { TableSource::ResultsTab(tab) };
    }
    ui.horizontal(|ui| {
        ui.label(tr("Font size"));
        ui.add(egui::DragValue::new(&mut st.size).range(5.0..=24.0));
        ui.label(tr("Rows shown"));
        ui.add(egui::DragValue::new(&mut st.max_rows).range(1..=500));
    });
    ui.checkbox(&mut st.grid, tr("Grid lines"));
    ui.checkbox(&mut st.bold_header, tr("Bold header"));
}

/// Appends the configured embedded table annotation onto the target graph or layout.
fn commit_embedded_table(app: &mut App, st: &EmbeddedTable) {
    let Some(source) = st.source else { return };
    let output = matches!(st.part, TableSource::Data).then_some(0).filter(|_| {
        app.session.project.sheet(source).is_some_and(|s| s.kind() == SheetKind::Results)
    });
    let a = Annotation::Table {
        x: 20.0,
        y: 20.0,
        source,
        output,
        part: st.part,
        size: st.size,
        grid: st.grid,
        bold_header: st.bold_header,
        max_rows: st.max_rows,
    };
    let r = match app.session.project.sheet(st.sheet).map(variance_engine::core::Sheet::kind) {
        Some(SheetKind::Graph) => {
            app.session.edit_graph(st.sheet, "Embedded table", |g| g.annotations.push(a))
        }
        Some(SheetKind::Layout) => {
            app.session.edit_layout(st.sheet, "Embedded table", |l| l.annotations.push(a))
        }
        _ => Ok(()),
    };
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Info or analysis constant inserted as a live text.
pub struct InsertConstant {
    /// Target graph or layout sheet receiving the inserted text annotation.
    sheet: SheetId,
    /// Live placeholder token selected by the user.
    choice: Option<String>,
    /// Selected results sheet when inserting an analysis value.
    results: Option<SheetId>,
    /// Selected tab index within `results`.
    tab: usize,
}

impl InsertConstant {
    /// Dialog for the current graph or layout.
    pub fn new(sheet: SheetId) -> Self {
        Self { sheet, choice: None, results: None, tab: 0 }
    }
}

/// Shows the Insert a Value from Notes or Results dialog; returns `false` once closed.
pub(super) fn insert_constant(ctx: &egui::Context, app: &mut App, st: &mut InsertConstant) -> bool {
    let mut open = true;
    let mut close = false;
    window("Insert a Value from Notes or Results")
        .default_width(520.0)
        .default_height(440.0)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(tr(
                "The text stays linked: it is updated whenever the constant or the results change.",
            ));
            ui.columns(2, |cols| {
                insert_constant_info_column(&mut cols[0], app, st);
                insert_constant_results_column(&mut cols[1], app, st);
            });
            let (ok, cancel) = buttons(ui);
            if ok {
                if let Some(text) = st.choice.clone() {
                    let a = Annotation::text(20.0, 20.0, text, 10.0);
                    let r = match app
                        .session
                        .project
                        .sheet(st.sheet)
                        .map(variance_engine::core::Sheet::kind)
                    {
                        Some(SheetKind::Graph) => {
                            app.session
                                .edit_graph(st.sheet, "Insert constant", |g| g.annotations.push(a))
                        }
                        Some(SheetKind::Layout) => {
                            app.session
                                .edit_layout(st.sheet, "Insert constant", |l| l.annotations.push(a))
                        }
                        _ => Ok(()),
                    };
                    if let Err(e) = r {
                        app.status(e.to_string());
                    }
                }
                close = true;
            }
            close |= cancel;
        });
    open && !close
}

/// Left column listing live info-sheet constants.
fn insert_constant_info_column(ui: &mut egui::Ui, app: &App, st: &mut InsertConstant) {
    ui.strong(tr("Constants"));
    egui::ScrollArea::vertical().id_salt("ic_info").max_height(300.0).show(ui, |ui| {
        for s in app.session.project.sheets.iter().filter_map(|s| s.as_info()) {
            for c in &s.constants {
                let hook = format!("{}: {{info:{}}}", c.name, c.name);
                if ui
                    .selectable_label(
                        st.choice.as_deref() == Some(hook.as_str()),
                        format!("{} = {}", c.name, c.value),
                    )
                    .clicked()
                {
                    st.choice = Some(hook);
                }
            }
        }
    });
}

/// Right column listing live result-cell hooks from any results sheet tab.
fn insert_constant_results_column(ui: &mut egui::Ui, app: &App, st: &mut InsertConstant) {
    ui.strong(tr("Analysis results"));
    let results: Vec<(SheetId, String)> = app
        .session
        .sheets(SheetKind::Results)
        .into_iter()
        .filter_map(|id| Some((id, app.session.project.sheet(id)?.name.clone())))
        .collect();
    let name = st
        .results
        .and_then(|id| results.iter().find(|r| r.0 == id))
        .map_or_else(|| tr("Choose").into_owned(), |r| r.1.clone());
    crate::theme::combo_box("ic_res").selected_text(name).show_ui(ui, |ui| {
        for (id, n) in &results {
            ui.selectable_value(&mut st.results, Some(*id), n);
        }
    });
    if let Some((sheet_name, book)) = st.results.and_then(|id| {
        let s = app.session.project.sheet(id)?;
        Some((s.name.clone(), s.as_results()?.book.clone()?))
    }) {
        crate::theme::combo_box("ic_tab")
            .selected_text(book.tabs.get(st.tab).map_or("", |t| t.name.as_str()))
            .show_ui(ui, |ui| {
                for (i, t) in book.tabs.iter().enumerate() {
                    ui.selectable_value(&mut st.tab, i, &t.name);
                }
            });
        egui::ScrollArea::vertical().id_salt("ic_rows").max_height(240.0).show(ui, |ui| {
            if let Some(tab) = book.tabs.get(st.tab) {
                for row in tab.rows.iter().filter(|r| !r.cells.is_empty()) {
                    for (c, cell) in row.cells.iter().enumerate() {
                        let shown = cell.display(book.digits.max(1), book.p_style);
                        if shown.is_empty() {
                            continue;
                        }
                        let hook = format!(
                            "{}: {{result:{}|{}|{}|{}}}",
                            row.label, sheet_name, st.tab, row.label, c
                        );
                        let col = tab.columns.get(c).cloned().unwrap_or_default();
                        let label = if col.is_empty() {
                            format!("{} = {shown}", row.label)
                        } else {
                            format!("{} ({col}) = {shown}", row.label)
                        };
                        if ui
                            .selectable_label(st.choice.as_deref() == Some(hook.as_str()), label)
                            .clicked()
                        {
                            st.choice = Some(hook);
                        }
                    }
                }
            }
        });
    }
}
