//! Inspector (right panel): contextual properties of the active sheet and selection.

mod annotation;
mod graph;

pub use annotation::annotation_editor;
pub use graph::graph_editor;

use crate::app::App;
use crate::commands::Cmd;
use crate::paint::{c32, from_c32};
use eframe::egui;
use variance_engine::core::layout::PageSize;
use variance_engine::core::style::Color;
use variance_engine::core::table::{DataTable, TableKind, VariableType, XFormat, YFormat};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::Tag;

/// Draws the inspector.
pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let p = crate::theme::ui_palette(ui);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(crate::i18n::tr("Inspector").as_ref())
                .font(crate::theme::semibold(14.0))
                .color(p.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new("✕").frame(false))
                .on_hover_text("Hide the Inspector (double-click the elements to edit them; View › Inspector shows it again)")
                .clicked()
            {
                app.cmd(Cmd::ToggleInspector);
            }
            if let Some((_, kind)) = app.current() {
                ui.label(
                    egui::RichText::new(crate::i18n::section_name(kind))
                        .size(11.5)
                        .color(p.text_weak),
                );
            }
        });
    });
    ui.add_space(2.0);
    ui.separator();
    let Some((id, kind)) = app.current() else {
        ui.label(
            egui::RichText::new(crate::i18n::tr("No sheet selected.").as_ref()).color(p.text_weak),
        );
        return;
    };
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match kind {
        SheetKind::Data => table_editor(ui, app, id),
        SheetKind::Graph => {
            let focus = app.ui.graph.focus.take();
            graph_editor(ui, app, id, false, focus);
        }
        SheetKind::Results => results_panel(ui, app, id),
        SheetKind::Layout => layout_editor(ui, app, id),
        SheetKind::Info => info_panel(ui, app, id),
    });
}

/// Fixed label column width used throughout the right-hand Inspector for aligned rows.
pub(super) const LABEL_W: f32 = 82.0;

/// Labeled combo box choosing among fixed `(value, label)` options.
pub(super) fn combo<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) {
    let clean = label.trim_end_matches(':');
    crate::theme::form_row(ui, LABEL_W, clean, |ui| {
        let text = options.iter().find(|(v, _)| v == value).map_or("", |(_, l)| *l);
        let w = (ui.available_width() - 4.0).clamp(110.0, 310.0);
        crate::theme::combo_box(id).selected_text(text).width(w).show_ui(ui, |ui| {
            for (v, l) in options {
                ui.selectable_value(value, *v, *l);
            }
        });
    });
}

/// Labeled sRGBA color button editing a model [`Color`].
pub(super) fn color_button(ui: &mut egui::Ui, label: &str, c: &mut Color) {
    let clean = label.trim_end_matches(':');
    crate::theme::form_row(ui, LABEL_W, clean, |ui| {
        let mut c2 = c32(*c);
        if crate::theme::color_swatch(ui, &mut c2).changed() {
            *c = from_c32(c2);
        }
    });
}

/// Labeled optional color editor with an `"auto"` toggle falling back to `auto`.
pub(super) fn opt_color(ui: &mut egui::Ui, label: &str, c: &mut Option<Color>, auto: Color) {
    let clean = label.trim_end_matches(':');
    crate::theme::form_row(ui, LABEL_W, clean, |ui| {
        let mut is_auto = c.is_none();
        if ui.checkbox(&mut is_auto, "Auto").changed() {
            *c = if is_auto { None } else { Some(auto) };
        }
        if let Some(col) = c.as_mut() {
            let mut c2 = c32(*col);
            if crate::theme::color_swatch(ui, &mut c2).changed() {
                *col = from_c32(c2);
            }
        }
    });
}

// ================================================================ data tables

/// Table format editor (also used by the "Table Type and Format" dialog).
pub fn table_editor(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(t) = app.session.project.sheet(id).and_then(|s| s.as_table()).cloned() else { return };
    if table_kind_selector(ui, app, id, t.kind) {
        return;
    }
    ui.separator();
    let mut e = t.clone();
    table_format_fields(ui, &t, &mut e);
    ui.separator();
    if table_datasets_section(ui, app, id, t.kind, &mut e) {
        return;
    }
    if e.y_format != t.y_format
        && t.y_format != YFormat::Replicates
        && e.y_format == YFormat::Replicates
    {
        app.status("Only the means are kept as replicate values (Undo restores the errors)");
    }
    // The format of this table for the new tables of its type (types with format choices).
    let format = variance_engine::core::prefs::TableDefault::of(&e);
    if e != t
        && let Err(err) = app.session.edit_table(id, "Format data table", |tb| *tb = e)
    {
        app.status(err.to_string());
    }
    table_default_section(ui, app, t.kind, format);
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if crate::icons::button(ui, crate::icons::Icon::Analyze, "Analyze…").clicked() {
            app.cmd(Cmd::AnalyzeDialog);
        }
        if crate::icons::button(ui, crate::icons::Icon::GraphSheet, "New Graph").clicked() {
            app.cmd(Cmd::NewGraph);
        }
    });
}

/// Table-kind combo box at the top of the table inspector; returns `true` when changed.
fn table_kind_selector(ui: &mut egui::Ui, app: &mut App, id: SheetId, current: TableKind) -> bool {
    // Type of the table: changed with its values (graphs and analyses follow).
    let mut kind = current;
    crate::theme::form_row(ui, LABEL_W, "Table type", |ui| {
        let w = (ui.available_width() - 4.0).clamp(110.0, 310.0);
        crate::theme::combo_box(("table_kind", id))
            .selected_text(current.label())
            .width(w)
            .show_ui(ui, |ui| {
                for k in TableKind::ALL {
                    ui.selectable_value(&mut kind, k, k.label());
                }
            });
    });
    ui.label(egui::RichText::new(kind.description()).size(12.0).weak());
    if kind == current {
        return false;
    }
    let mut merged = false;
    let r = app.session.edit_table(id, "Change table type", |tb| merged = tb.set_kind(kind));
    match r {
        Ok(()) if merged => app.status(
            "Table type changed: the replicates of each row became their mean (Undo restores them)",
        ),
        Ok(()) => app.status(format!("Table type changed to {}", kind.label())),
        Err(err) => app.status(err.to_string()),
    }
    true
}

/// X/Y format, replicate count, row count, and X title controls for a data table.
fn table_format_fields(ui: &mut egui::Ui, orig: &DataTable, e: &mut DataTable) {
    let row_h = ui.spacing().interact_size.y.max(24.0);
    if orig.kind == TableKind::XY {
        combo(
            ui,
            "xfmt",
            "X values",
            &mut e.x_format,
            &[
                (XFormat::Numbers, "Numbers"),
                (XFormat::NumbersWithError, "Numbers with an error"),
                (XFormat::Dates, "Dates"),
                (XFormat::ElapsedTime, "Elapsed times"),
            ],
        );
        if e.x_format != orig.x_format {
            let f = e.x_format;
            e.set_x_format(f);
        }
    }
    if orig.kind == TableKind::Survival {
        combo(
            ui,
            "xfmt_surv",
            "Times",
            &mut e.x_format,
            &[
                (XFormat::Numbers, "Elapsed times (numbers)"),
                (XFormat::StartEndDates, "Start and end dates"),
            ],
        );
        if e.x_format != orig.x_format {
            let f = e.x_format;
            e.set_x_format(f);
        }
        if e.x_format == XFormat::StartEndDates {
            use variance_engine::core::table::DateUnit;
            combo(
                ui,
                "date_unit",
                "Times in",
                &mut e.date_unit,
                &DateUnit::ALL.iter().map(|u| (*u, u.label())).collect::<Vec<_>>(),
            );
        }
    }
    if matches!(orig.kind, TableKind::XY | TableKind::Grouped | TableKind::Column) {
        let mut yf = e.y_format;
        let opts: Vec<(YFormat, &str)> = YFormat::ALL.iter().map(|f| (*f, f.label())).collect();
        combo(ui, "yfmt", "Y values", &mut yf, &opts);
        if yf != e.y_format {
            e.set_y_format(yf);
        }
    }
    if (orig.kind.supports_subcolumns() && e.y_format == YFormat::Replicates)
        || orig.kind == TableKind::Nested
    {
        let label = if orig.kind == TableKind::Nested { "Subcolumns" } else { "Replicates" };
        crate::theme::form_row(ui, LABEL_W, label, |ui| {
            let mut n = e.replicates;
            if crate::theme::int_stepper(ui, &mut n, 1..=100) {
                e.set_replicates(n);
            }
        });
    }
    crate::theme::form_row(ui, LABEL_W, "Rows", |ui| {
        let mut n = e.n_rows;
        if ui
            .add_sized(egui::vec2(88.0, row_h), egui::DragValue::new(&mut n).range(1..=1_000_000))
            .on_hover_text("Rows holding values are never removed")
            .changed()
        {
            e.set_row_count(n);
        }
    });
    if orig.kind.has_x() {
        crate::theme::form_row(ui, LABEL_W, "X title", |ui| {
            let w = (ui.available_width() - 4.0).clamp(110.0, 310.0);
            ui.add(egui::TextEdit::singleline(&mut e.x_title).desired_width(w));
        });
    }
}

/// Editable list of data sets (titles, variable types, add/remove); returns `true` if a set was deleted.
fn table_datasets_section(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    kind: TableKind,
    e: &mut DataTable,
) -> bool {
    let p = crate::theme::ui_palette(ui);
    crate::theme::section_label(ui, "Data sets");
    ui.add_space(2.0);
    let mut remove = None;
    let total_w = ui.available_width();
    let letter_w = 22.0;
    let del_w = 24.0;
    let gap = 6.0;
    let vt_w = if kind == TableKind::MultipleVariables { 96.0 + gap } else { 0.0 };
    let text_w = (total_w - letter_w - del_w - vt_w - gap * 2.0 - 2.0).max(72.0);
    for (d, ds) in e.datasets.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui_with_layout(
                egui::vec2(letter_w, 24.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_size(egui::vec2(letter_w, 24.0));
                    ui.label(
                        egui::RichText::new(variance_engine::core::table::letter(d))
                            .font(egui::FontId::monospace(12.0))
                            .color(p.text_weak),
                    );
                },
            );
            ui.add(egui::TextEdit::singleline(&mut ds.title).desired_width(text_w));
            if kind == TableKind::MultipleVariables {
                crate::theme::combo_box(("vt", d))
                    .selected_text(format!("{:?}", ds.var_type))
                    .width(96.0)
                    .show_ui(ui, |ui| {
                        for vt in [
                            VariableType::Auto,
                            VariableType::Continuous,
                            VariableType::Categorical,
                            VariableType::Label,
                        ] {
                            ui.selectable_value(&mut ds.var_type, vt, format!("{vt:?}"));
                        }
                    });
            }
            if ui
                .add_sized(egui::vec2(del_w, 24.0), egui::Button::new("×").corner_radius(2))
                .on_hover_text("Delete data set")
                .clicked()
            {
                remove = Some(d);
            }
        });
    }
    if let Some(d) = remove {
        // Graphs and analyses follow the data sets they use.
        if let Err(err) = app.session.delete_datasets(id, d, 1) {
            app.status(err.to_string());
        }
        return true;
    }
    if ui.button("+ Add data set").clicked() {
        let title = variance_engine::core::table::default_title(e.kind, e.datasets.len());
        e.push_dataset(&title);
    }
    false
}

/// Save/restore default table format controls for table kinds with configurable subcolumns.
fn table_default_section(
    ui: &mut egui::Ui,
    app: &mut App,
    kind: TableKind,
    format: variance_engine::core::prefs::TableDefault,
) {
    if !matches!(
        kind,
        TableKind::XY
            | TableKind::Column
            | TableKind::Grouped
            | TableKind::Survival
            | TableKind::Nested
    ) {
        return;
    }
    ui.separator();
    let current = app.session.prefs.table_default(kind);
    ui.horizontal_wrapped(|ui| {
        if current == Some(format) {
            ui.label(
                egui::RichText::new(format!("✔ New {} tables use this format", kind.label()))
                    .weak(),
            );
        } else if ui
            .button("Save as Default")
            .on_hover_text(format!(
                "New {} tables will start with this format (X and Y values, replicates)",
                kind.label()
            ))
            .clicked()
        {
            app.session.prefs.set_table_default(kind, Some(format));
            crate::prefs_store::save(&app.session.prefs);
            app.status(format!("New {} tables will use this format", kind.label()));
        }
        if current.is_some()
            && ui
                .small_button("Restore the original format")
                .on_hover_text(
                    "New tables of this type start again with the format Variance proposes",
                )
                .clicked()
        {
            app.session.prefs.set_table_default(kind, None);
            crate::prefs_store::save(&app.session.prefs);
            app.status(format!(
                "New {} tables will use the format Variance proposes",
                kind.label()
            ));
        }
    });
}

// ================================================================ results

/// Results sheet summary panel (analysis identity, inputs, lock, output tables).
fn results_panel(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(rs) = app.session.project.sheet(id).and_then(|s| s.as_results()).cloned() else {
        return;
    };
    let def = variance_engine::analysis::find(&rs.analysis);
    ui.strong(def.map_or(rs.analysis.as_str(), |d| d.name));
    ui.label(format!("Family: {}", def.map_or("", |d| d.family.label())));
    let input =
        app.session.project.sheet(rs.input).map_or_else(|| "(deleted)".into(), |s| s.name.clone());
    if ui.link(format!("Input table: {input}")).clicked() {
        app.cmd(Cmd::Goto(rs.input));
    }
    ui.label(format!(
        "Data sets: {}",
        if rs.datasets.is_empty() {
            "all".to_string()
        } else {
            rs.datasets
                .iter()
                .map(|d| variance_engine::core::table::letter(*d))
                .collect::<Vec<_>>()
                .join(", ")
        }
    ));
    ui.separator();
    if ui.button("⚙ Analysis settings… (Ctrl+Shift+A)").clicked() {
        app.cmd(Cmd::ChangeParams);
    }
    let mut frozen = rs.frozen;
    if ui.checkbox(&mut frozen, "Lock the results (no recalculation)").changed() {
        app.cmd(Cmd::FreezeSheet);
    }
    if let Some(book) = &rs.book {
        if !book.outputs.is_empty() {
            ui.separator();
            ui.strong("Output tables");
            for (i, o) in book.outputs.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(&o.name);
                    if crate::icons::show(ui, crate::icons::Icon::GraphSheet, 16.0)
                        .interact(egui::Sense::click())
                        .on_hover_text("Graph this table")
                        .clicked()
                        && let Err(e) = app.session.new_graph(id, Some(i), None)
                    {
                        app.status(e.to_string());
                    }
                });
            }
        }
        if !book.comparisons.is_empty() {
            ui.separator();
            ui.label(format!(
                "{} comparison(s) available for pairwise annotations on graphs.",
                book.comparisons.len()
            ));
        }
    }
}

// ================================================================ info

/// Info/notes sheet inspector panel (linked data table selector).
fn info_panel(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(info) = app.session.project.sheet(id).and_then(|s| s.as_info()).cloned() else {
        return;
    };
    ui.strong("Notes sheet");
    let tables = app.session.sheets(SheetKind::Data);
    let mut linked = info.linked_table;
    let name = |x: Option<SheetId>| {
        x.and_then(|i| app.session.project.sheet(i))
            .map_or_else(|| "Whole project".to_string(), |s| s.name.clone())
    };
    ui.horizontal(|ui| {
        ui.label("Linked to:");
        crate::theme::combo_box("info_link").selected_text(name(linked)).show_ui(ui, |ui| {
            ui.selectable_value(&mut linked, None, "Whole project");
            for t in &tables {
                ui.selectable_value(&mut linked, Some(*t), name(Some(*t)));
            }
        });
    });
    if linked != info.linked_table {
        let _ = app.session.edit_info(id, "Attach the notes", |i| i.linked_table = linked);
    }
}

// ================================================================ layouts

/// Page layout inspector panel (paper size, orientation, background, placed graphs).
fn layout_editor(ui: &mut egui::Ui, app: &mut App, id: SheetId) {
    let Some(l) = app.session.project.sheet(id).and_then(|s| s.as_layout()).cloned() else {
        return;
    };
    let mut e = l.clone();
    if let Some(Tag::Annotation(i)) = app.ui.graph.selected
        && let Some(a) = e.annotations.get_mut(i)
    {
        egui::CollapsingHeader::new("Selected object")
            .default_open(true)
            .show(ui, |ui| annotation_editor(ui, a));
    }
    ui.strong("Page");
    ui.horizontal(|ui| {
        crate::theme::combo_box("paper").selected_text(format!("{:?}", e.page.name)).show_ui(
            ui,
            |ui| {
                for p in [PageSize::A4, PageSize::LETTER, PageSize::LEGAL, PageSize::A3] {
                    if ui.selectable_label(e.page.name == p.name, format!("{:?}", p.name)).clicked()
                    {
                        e.page = p;
                    }
                }
            },
        );
        ui.checkbox(&mut e.landscape, "Landscape");
    });
    crate::theme::form_row(ui, LABEL_W, "Journal preset", |ui| {
        let w = (ui.available_width() - 4.0).clamp(110.0, 310.0);
        crate::theme::combo_box("layout_journal").width(w).selected_text("Apply preset…").show_ui(
            ui,
            |ui| {
                for preset in variance_engine::core::layout::JournalPreset::ALL {
                    if ui.selectable_label(false, preset.label).clicked() {
                        e.page = preset.page_size();
                        e.landscape = false;
                    }
                }
            },
        );
    });
    ui.horizontal(|ui| {
        ui.label("Title:");
        ui.text_edit_singleline(&mut e.title);
    });
    color_button(ui, "Background", &mut e.background);
    ui.separator();
    ui.strong("Graphs on the page");
    let mut action = None;
    for (i, it) in e.items.iter_mut().enumerate() {
        if let Some(a) = layout_item_editor(ui, app, i, it) {
            action = Some((i, a));
        }
    }
    match action {
        Some((i, LayoutItemAction::Snapshot)) => {
            if let Some(it) = e.items.get_mut(i)
                && let Some(dl) = app.session.render(it.graph)
            {
                let settings =
                    variance_engine::render::ExportSettings { dpi: 300.0, ..Default::default() };
                if let Ok(png) = variance_engine::render::export(
                    &dl,
                    variance_engine::render::ExportFormat::Png,
                    settings,
                ) {
                    it.snapshot = Some(png);
                }
            }
        }
        Some((i, LayoutItemAction::Remove)) => {
            e.items.remove(i);
        }
        Some((i, LayoutItemAction::Assign)) => {
            app.ui.dialog = crate::dialogs::Dialog::PlaceGraph(Box::new(
                crate::dialogs::PlaceGraphState::for_placeholder(&app.session, id, i),
            ));
        }
        None => {}
    }
    ui.horizontal_wrapped(|ui| {
        if ui.button("Add placeholder").clicked() {
            let (pw, _) = e.dimensions();
            let y = e.items.iter().map(|it| it.y + it.h).fold(36.0, f32::max) + 12.0;
            let w = (pw - 72.0).min(260.0);
            e.items.push(variance_engine::core::layout::LayoutItem::empty_placeholder(
                36.0, y, w, 190.0,
            ));
        }
        if ui.button("Same size").clicked() {
            e.equalize_sizes();
        }
        if ui.button("Arrange graphs…").clicked() {
            app.cmd(Cmd::ArrangeLayoutDialog);
        }
    });
    if e != l
        && let Err(err) = app.session.edit_layout_live(id, "Format layout", |x| *x = e)
    {
        app.status(err.to_string());
    }
}

/// Action requested from an individual layout item inspector card.
enum LayoutItemAction {
    /// Remove the item from the layout.
    Remove,
    /// Assign a graph sheet to an empty placeholder.
    Assign,
    /// Freeze the live linked graph as a 300 dpi PNG snapshot.
    Snapshot,
}

/// Inspector controls for one layout item: geometry, scale, free rotation, crop, and link mode.
fn layout_item_editor(
    ui: &mut egui::Ui,
    app: &App,
    i: usize,
    it: &mut variance_engine::core::layout::LayoutItem,
) -> Option<LayoutItemAction> {
    let mut action = None;
    let name = if it.placeholder {
        "(Placeholder)".to_string()
    } else {
        let base = app
            .session
            .project
            .sheet(it.graph)
            .map_or_else(|| "(deleted)".into(), |s| s.name.clone());
        if it.snapshot.is_some() { format!("{base} [Snapshot]") } else { base }
    };
    egui::CollapsingHeader::new(format!(
        "{} {}",
        if app.ui.graph.selected == Some(Tag::LayoutItem(i)) { "▶" } else { "" },
        name
    ))
    .id_salt(("li", i))
    .show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut it.x).prefix("x "));
            ui.add(egui::DragValue::new(&mut it.y).prefix("y "));
        });
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut it.w).prefix("w ").range(20.0..=3000.0));
            ui.add(egui::DragValue::new(&mut it.h).prefix("h ").range(20.0..=3000.0));
        });
        ui.checkbox(&mut it.border, "Border");
        if it.placeholder {
            if ui.button("Assign graph…").clicked() {
                action = Some(LayoutItemAction::Assign);
            }
        } else if layout_item_transform_controls(ui, app, it) {
            action = Some(LayoutItemAction::Snapshot);
        }
        if ui.small_button("Remove").clicked() {
            action = Some(LayoutItemAction::Remove);
        }
    });
    action
}

/// Scale, free rotation, crop margins, and linked/snapshot controls; returns `true` to snapshot.
fn layout_item_transform_controls(
    ui: &mut egui::Ui,
    app: &App,
    it: &mut variance_engine::core::layout::LayoutItem,
) -> bool {
    let mut snapshot = false;
    let mut custom_scale = it.scale_pct.is_some();
    ui.horizontal(|ui| {
        if ui.checkbox(&mut custom_scale, "Scale:").changed() {
            it.scale_pct = custom_scale.then_some(100.0);
        }
        if let Some(pct) = it.scale_pct.as_mut() {
            ui.add(egui::DragValue::new(pct).range(10.0..=300.0).suffix("%"));
        } else {
            ui.label(egui::RichText::new("Fit frame").weak());
        }
    });
    ui.horizontal(|ui| {
        ui.label("Rotation:");
        ui.add(egui::DragValue::new(&mut it.rotation).range(-180.0..=180.0).suffix("°"));
        for deg in [0.0, 90.0, 180.0, 270.0] {
            if ui.small_button(format!("{deg:.0}°")).clicked() {
                it.rotation = deg;
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Crop:");
        for (k, lbl) in ["L ", "T ", "R ", "B "].iter().enumerate() {
            let mut pct = it.crop[k] * 100.0;
            if ui
                .add(
                    egui::DragValue::new(&mut pct)
                        .prefix(*lbl)
                        .range(0.0..=45.0)
                        .speed(0.5)
                        .suffix("%"),
                )
                .changed()
            {
                it.crop[k] = pct / 100.0;
            }
        }
    });
    if it.snapshot.is_some() {
        let can_relink = app.session.project.sheet(it.graph).and_then(|s| s.as_graph()).is_some();
        if ui.add_enabled(can_relink, egui::Button::new("Relink to live graph")).clicked() {
            it.snapshot = None;
        }
    } else if ui.small_button("Freeze as snapshot").clicked() {
        snapshot = true;
    }
    snapshot
}
