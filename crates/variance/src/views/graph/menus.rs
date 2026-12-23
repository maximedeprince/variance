//! Context menus for graph/layout pages, selected objects, and plotted graph elements.

use super::{EditTarget, FormatFocus, axis_mut, edit_graph, start_edit_title};
use crate::app::App;
use crate::commands::Cmd;
use crate::format::axes::AxesTab;
use crate::format::graph::own::has_own_settings;
use crate::format::quick::{TextTarget, axis_menu, dataset_menu, text_menu};
use crate::icons::Icon;
use crate::menus::GRAPH_ORDER;
use crate::menus::widgets::{
    Leading, action_row, check, graph_item, item as icon_item, plain, sep, style_menu, submenu,
};
use crate::objects::{AlignKind, ObjectOp};
use eframe::egui;
use variance_engine::core::graph::{GraphSpec, Setting, YAxisSide};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::Tag;

/// Context menu of a selected object.
pub(super) fn object_menu(ui: &mut egui::Ui, app: &mut App) {
    style_menu(ui);
    icon_item(ui, app, Icon::Cut, "Cut", "Ctrl+X", Cmd::Cut);
    icon_item(ui, app, Icon::Copy, "Copy", "Ctrl+C", Cmd::Copy);
    icon_item(ui, app, Icon::Paste, "Paste", "Ctrl+V", Cmd::Paste);
    icon_item(ui, app, Icon::Duplicate, "Duplicate", "Ctrl+D", Cmd::Object(ObjectOp::Duplicate));
    icon_item(ui, app, Icon::Delete, "Delete", "Del", Cmd::Object(ObjectOp::Delete));
    sep(ui);
    icon_item(ui, app, Icon::BringFront, "Bring to Front", "", Cmd::Object(ObjectOp::ToFront));
    icon_item(ui, app, Icon::SendBack, "Send to Back", "", Cmd::Object(ObjectOp::ToBack));
    submenu(ui, true, Leading::Icon(Icon::Align), "Align", |ui| {
        for (k, a) in AlignKind::ALL.into_iter().enumerate() {
            if k == 3 {
                sep(ui);
            }
            plain(ui, app, a.label(), "", Cmd::Object(ObjectOp::Align(a)));
        }
    });
    submenu(ui, true, Leading::Icon(Icon::Grid), "Distribute", |ui| {
        plain(ui, app, "Horizontally", "", Cmd::Object(ObjectOp::Distribute(true)));
        plain(ui, app, "Vertically", "", Cmd::Object(ObjectOp::Distribute(false)));
    });
    sep(ui);
    icon_item(ui, app, Icon::Group, "Group", "Ctrl+G", Cmd::Object(ObjectOp::Group));
    icon_item(ui, app, Icon::Group, "Ungroup", "Ctrl+Shift+G", Cmd::Object(ObjectOp::Ungroup));
    icon_item(ui, app, Icon::Freeze, "Lock / Unlock", "", Cmd::Object(ObjectOp::Lock));
    icon_item(ui, app, Icon::Rulers, "Position and Size…", "", Cmd::PositionDialog);
    submenu(ui, true, Leading::Icon(Icon::Line), "Line Width", |ui| {
        for (label, w) in [
            ("None", 0.0),
            ("0.25 pt", 0.25),
            ("0.5 pt", 0.5),
            ("1 pt", 1.0),
            ("2 pt", 2.0),
            ("3 pt", 3.0),
            ("4 pt", 4.0),
            ("5 pt", 5.0),
        ] {
            plain(ui, app, label, "", Cmd::Object(ObjectOp::LineWidth(w)));
        }
    });
    submenu(ui, true, Leading::Icon(Icon::FontLarger), "Font Size", |ui| {
        icon_item(
            ui,
            app,
            Icon::FontLarger,
            "Larger",
            "Ctrl+Shift+.",
            Cmd::Object(ObjectOp::FontSize(1.0)),
        );
        icon_item(
            ui,
            app,
            Icon::FontSmaller,
            "Smaller",
            "Ctrl+Shift+,",
            Cmd::Object(ObjectOp::FontSize(-1.0)),
        );
    });
    sep(ui);
    icon_item(ui, app, Icon::FormatGraph, "Format Object…", "", Cmd::FormatObject);
}

/// Context menu of an element of the graph itself (data set, axis, legend, title).
pub(super) fn element_menu(ui: &mut egui::Ui, app: &mut App, id: SheetId, tag: Tag) {
    style_menu(ui);
    let Some(g) = app.session.project.sheet(id).and_then(|s| s.as_graph()).cloned() else {
        return;
    };
    // A slice of a pie, a bubble, a label of a heat map: formatted with the whole graph.
    let whole = match tag {
        Tag::DataSet(_) | Tag::LegendEntry(_) => {
            has_own_settings(g.kind) && !g.uses(Setting::DataSets)
        }
        Tag::XAxis | Tag::YAxis | Tag::Y2Axis => !g.kind.has_axes(),
        _ => false,
    };
    if whole {
        icon_item(ui, app, Icon::FormatGraph, "Format Graph…", "", Cmd::FormatGraph);
        return;
    }
    match tag {
        Tag::Curve(i) => curve_element_menu(ui, app, id, i),
        Tag::DataSet(i) | Tag::LegendEntry(i) => {
            dataset_element_menu(ui, app, id, &g, i, matches!(tag, Tag::LegendEntry(_)));
        }
        Tag::Legend => {
            icon_item(
                ui,
                app,
                Icon::FormatGraph,
                "Format Legend…",
                "",
                Cmd::FormatGraphAt(FormatFocus::Legend),
            );
            // The color scale of a heat map has its place and its font.
            if g.uses(Setting::LegendLayout) {
                text_menu(ui, app, id, &g, TextTarget::Legend);
                graph_item(ui, app, Some(Icon::Sort), "Reverse Legend", Cmd::ReverseLegend);
                if action_row(ui, true, Leading::None, "Restore Legend Position", "") {
                    edit_graph(app, id, "Legend position", |g| g.legend.offset = (0.0, 0.0));
                }
            }
            if action_row(ui, true, Leading::Icon(Icon::Close), "Hide Legend", "") {
                edit_graph(app, id, "Hide legend", |g| g.legend.show = false);
                app.ui.graph.clear();
            }
        }
        Tag::Title => {
            if action_row(ui, true, Leading::Icon(Icon::Text), "Edit Title", "") {
                start_edit_title(app, id, EditTarget::Title);
            }
            icon_item(
                ui,
                app,
                Icon::FormatGraph,
                "Format Title…",
                "",
                Cmd::FormatGraphAt(FormatFocus::Title),
            );
            text_menu(ui, app, id, &g, TextTarget::Title);
            if action_row(ui, true, Leading::None, "Restore Title Position", "") {
                edit_graph(app, id, "Title position", |g| g.title_offset = (0.0, 0.0));
            }
            if action_row(ui, true, Leading::Icon(Icon::Close), "Hide Title", "") {
                edit_graph(app, id, "Hide title", |g| g.show_title = false);
                app.ui.graph.clear();
            }
        }
        Tag::XAxis | Tag::YAxis | Tag::Y2Axis | Tag::AxisTitle(_) => {
            axis_element_menu(ui, app, id, &g, tag);
        }
        Tag::PairwiseBracket(a, b) => {
            icon_item(ui, app, Icon::FormatGraph, "Significance Brackets…", "", Cmd::Pairwise);
            if action_row(ui, true, Leading::None, "Reset Bracket Position", "") {
                edit_graph(app, id, "Reset bracket position", |g| {
                    if let Some(pw) = g.pairwise.as_mut() {
                        pw.reset_offset(a, b);
                    }
                });
            }
            if action_row(ui, true, Leading::None, "Reset All Bracket Positions", "") {
                edit_graph(app, id, "Reset all bracket positions", |g| {
                    if let Some(pw) = g.pairwise.as_mut() {
                        pw.offsets.clear();
                    }
                });
            }
            if action_row(ui, true, Leading::Icon(Icon::Close), "Hide This Comparison", "") {
                edit_graph(app, id, "Hide comparison", |g| {
                    if let Some(pw) = g.pairwise.as_mut()
                        && !pw.hidden.contains(&(a, b))
                    {
                        pw.hidden.push((a, b));
                    }
                });
                app.ui.graph.clear();
            }
        }
        _ => {}
    }
    sep(ui);
    icon_item(ui, app, Icon::FormatGraph, "Format Graph…", "", Cmd::FormatGraph);
}

/// Context menu items for a fitted curve on a graph.
fn curve_element_menu(ui: &mut egui::Ui, app: &mut App, id: SheetId, i: usize) {
    icon_item(
        ui,
        app,
        Icon::FitCurve,
        "Format This Curve…",
        "",
        Cmd::FormatGraphAt(FormatFocus::Curve(i)),
    );
    sep(ui);
    if action_row(ui, true, Leading::Icon(Icon::Close), "Hide This Curve", "") {
        edit_graph(app, id, "Hide curve", |g| {
            // On a survival graph, the curve of an analysis is the band of a data set.
            let survival = g.kind.is_survival();
            if let Some(c) = g.curves.get_mut(i) {
                if survival {
                    c.show_band = false;
                } else {
                    c.line.show = false;
                }
            }
        });
        app.ui.graph.clear();
    }
    if action_row(ui, true, Leading::Icon(Icon::Delete), "Remove This Curve", "") {
        edit_graph(app, id, "Remove curve", |g| {
            if i < g.curves.len() {
                g.curves.remove(i);
            }
        });
        app.ui.graph.clear();
    }
}

/// Context menu items for a plotted data set or legend entry.
fn dataset_element_menu(
    ui: &mut egui::Ui,
    app: &mut App,
    id: SheetId,
    g: &GraphSpec,
    i: usize,
    from_legend: bool,
) {
    // The data sets of a heat map have a place, but its colors are those of the values.
    let formatted = !has_own_settings(g.kind);
    if formatted {
        icon_item(
            ui,
            app,
            Icon::FormatGraph,
            "Format This Data Set…",
            "",
            Cmd::FormatGraphAt(FormatFocus::DataSet(i)),
        );
        icon_item(
            ui,
            app,
            Icon::Palette,
            "Style of All Data Sets…",
            "",
            Cmd::FormatGraphAt(FormatFocus::DataSet(0)),
        );
    }
    let entry = from_legend && g.uses(Setting::LegendEntry);
    if entry && action_row(ui, true, Leading::Icon(Icon::Close), "Hide This Legend Entry", "") {
        edit_graph(app, id, "Hide legend entry", |g| {
            if let Some(d) = g.datasets.get_mut(i) {
                d.in_legend = false;
            }
        });
        app.ui.graph.clear();
    }
    if formatted {
        sep(ui);
    }
    dataset_menu(ui, app, id, i, g);
    sep(ui);
    if action_row(ui, true, Leading::Icon(Icon::Delete), "Remove This Data Set", "") {
        edit_graph(app, id, "Remove data set", |g| {
            if i < g.datasets.len() {
                g.datasets.remove(i);
            }
        });
        app.ui.graph.clear();
    }
    if action_row(ui, true, Leading::None, "Show Only This Data Set", "") {
        edit_graph(app, id, "Show only this data set", |g| {
            if i < g.datasets.len() {
                let keep = g.datasets.remove(i);
                g.datasets = vec![keep];
            }
        });
        app.ui.graph.clear();
    }
    if g.uses(Setting::SecondYAxis) {
        let right = g.datasets.get(i).is_some_and(|d| d.format.axis == YAxisSide::Right);
        let label = if right { "Plot on Y Axis" } else { "Plot on Second Y Axis" };
        if action_row(ui, true, Leading::Icon(Icon::Rulers), label, "") {
            edit_graph(app, id, "Y axis of the data set", |g| {
                if let Some(d) = g.datasets.get_mut(i) {
                    d.format.axis = if right { YAxisSide::Left } else { YAxisSide::Right };
                }
                if !right {
                    g.y2_axis.visible = true;
                }
            });
        }
    }
    icon_item(ui, app, Icon::Sort, "Reverse Data Sets", "", Cmd::ReverseDataSets);
}

/// Context menu items for an axis line or axis title.
fn axis_element_menu(ui: &mut egui::Ui, app: &mut App, id: SheetId, g: &GraphSpec, tag: Tag) {
    let k = match tag {
        Tag::XAxis | Tag::AxisTitle(0) => 0,
        Tag::YAxis | Tag::AxisTitle(1) => 1,
        _ => 2,
    };
    let tab = [AxesTab::X, AxesTab::Y, AxesTab::Y2][k as usize];
    icon_item(ui, app, Icon::Rulers, "Format Axis…", "", Cmd::FormatAxes(Some(tab)));
    if action_row(ui, true, Leading::Icon(Icon::Text), "Edit Axis Title", "") {
        start_edit_title(app, id, EditTarget::AxisTitle(k));
    }
    if matches!(tag, Tag::AxisTitle(_))
        && action_row(ui, true, Leading::None, "Restore Title Position", "")
    {
        edit_graph(app, id, "Axis title position", |g| {
            axis_mut(g, k).title_offset = (0.0, 0.0);
        });
    }
    sep(ui);
    if matches!(tag, Tag::AxisTitle(_)) {
        text_menu(ui, app, id, g, TextTarget::AxisTitle(k));
    } else {
        let numeric = !(k == 0 && g.kind.is_categorical());
        axis_menu(ui, app, id, k, g, numeric);
    }
    submenu(ui, true, Leading::Icon(Icon::Line), "Axis Thickness", |ui| {
        for (label, w) in
            [("0.25 pt", 0.25), ("0.5 pt", 0.5), ("1 pt", 1.0), ("2 pt", 2.0), ("3 pt", 3.0)]
        {
            if action_row(ui, true, Leading::None, label, "") {
                edit_graph(app, id, "Axis thickness", |g| g.axis_width = w);
            }
        }
    });
}

/// Context menu of the page (no object under the pointer).
pub(super) fn sheet_menu(ui: &mut egui::Ui, app: &mut App, kind: SheetKind) {
    style_menu(ui);
    let copy_label = if kind == SheetKind::Graph { "Copy Graph" } else { "Copy Layout" };
    icon_item(ui, app, Icon::Copy, copy_label, "Ctrl+C", Cmd::Copy);
    icon_item(ui, app, Icon::Paste, "Paste", "Ctrl+V", Cmd::Paste);
    plain(ui, app, "Select All", "Ctrl+A", Cmd::SelectAll);
    sep(ui);
    if kind == SheetKind::Graph {
        sheet_graph_section(ui, app);
    } else {
        icon_item(ui, app, Icon::Grid, "Graph Grid…", "", Cmd::ArrangeLayoutDialog);
        icon_item(ui, app, Icon::Highlight, "Background Color…", "", Cmd::BackgroundColor);
        icon_item(ui, app, Icon::LayoutSheet, "Portrait / Landscape", "", Cmd::Landscape);
        icon_item(ui, app, Icon::PageSetup, "Page Size…", "", Cmd::PageSizeDialog);
        sep(ui);
        icon_item(ui, app, Icon::GraphSheet, "Add a Graph…", "", Cmd::PlaceGraphDialog);
    }
    icon_item(
        ui,
        app,
        Icon::Info,
        "Insert a Value from Notes or Results…",
        "",
        Cmd::InsertConstantDialog,
    );
    icon_item(ui, app, Icon::Text, "Insert Text", "", Cmd::AddText);
    icon_item(ui, app, Icon::TextBox, "Add Text Box", "", Cmd::AddTextBox);
    icon_item(ui, app, Icon::Table, "Insert Embedded Table…", "", Cmd::EmbeddedTableDialog);
    icon_item(ui, app, Icon::Picture, "Picture…", "", Cmd::ImportPicture);
    icon_item(ui, app, Icon::Attach, "Voice Memo…", "", Cmd::AttachFile);
    sep(ui);
    icon_item(ui, app, Icon::Export, "Export…", "Ctrl+Shift+E", Cmd::Export);
    check(ui, app, app.ui.rulers, "Show Rulers", "", Cmd::ToggleRulers);
    check(ui, app, app.ui.grids, "Show Grid", "", Cmd::ToggleGrids);
    submenu(ui, true, Leading::Icon(Icon::ZoomIn), "Zoom", |ui| {
        for (label, z) in [("50%", 0.5), ("75%", 0.75), ("100%", 1.0), ("150%", 1.5), ("200%", 2.0)]
        {
            plain(ui, app, label, "", Cmd::Zoom(z));
        }
        sep(ui);
        icon_item(ui, app, Icon::ZoomFit, "Fit Page", "", Cmd::ZoomFit);
    });
}

/// Graph-specific formatting and statistical annotation items for the page context menu.
fn sheet_graph_section(ui: &mut egui::Ui, app: &mut App) {
    icon_item(ui, app, Icon::FormatGraph, "Format Graph…", "", Cmd::FormatGraph);
    let axes = (app.current().and_then(|(id, _)| app.session.project.sheet(id)))
        .and_then(|s| s.as_graph())
        .is_none_or(|g| g.kind.has_axes());
    let axes = if axes { "Format Axes…" } else { "Size and Text…" };
    icon_item(ui, app, Icon::Rulers, axes, "", Cmd::FormatAxes(None));
    icon_item(ui, app, Icon::GraphType, "Graph Type…", "", Cmd::ChangeGraphTypeDialog);
    icon_item(ui, app, Icon::Palette, "Edit Palettes…", "", Cmd::DefineColorScheme);
    icon_item(ui, app, Icon::Highlight, "Background Color…", "", Cmd::BackgroundColor);
    icon_item(ui, app, Icon::Highlight, "Plot Area Color…", "", Cmd::PlotAreaColor);
    let turned = GRAPH_ORDER.iter().any(|(_, cmd)| app.acts_on_graph(cmd));
    submenu(ui, turned, Leading::Icon(Icon::Sort), "Rotate Graph", |ui| {
        for (label, cmd) in GRAPH_ORDER {
            graph_item(ui, app, None, label, cmd);
        }
    });
    submenu(ui, true, Leading::Icon(Icon::ZoomFit), "Graph Size", |ui| {
        icon_item(ui, app, Icon::ZoomOut, "Smaller", "", Cmd::ResizeGraph(1.0 / 1.1));
        icon_item(ui, app, Icon::ZoomIn, "Larger", "", Cmd::ResizeGraph(1.1));
        icon_item(ui, app, Icon::Rulers, "Exact Size…", "", Cmd::ResizeDialog);
    });
    sep(ui);
    graph_item(ui, app, Some(Icon::Pairwise), "Add Significance Brackets", Cmd::Pairwise);
    graph_item(ui, app, Some(Icon::Text), "Add Compact Letter Display", Cmd::Letters);
    graph_item(ui, app, Some(Icon::Survival), "Add Number-at-Risk Table", Cmd::RiskTable);
}
