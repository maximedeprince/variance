//! Graph, axis, table, font-size, color-scheme, and layout formatting commands.

use super::Cmd;
use crate::app::App;
use crate::dialogs::{self, Dialog};
use eframe::egui;
use variance_engine::core::SheetKind;
use variance_engine::core::graph::{BarLabels, Orientation, Setting};
use variance_engine::core::style::builtin_schemes;
use variance_engine::render::Tag;

impl App {
    /// Whether a command about the graph on screen would change its drawing: a pie has no bars
    /// to turn, a bubble plot no data sets to reorder. The menus gray out the others.
    pub(crate) fn acts_on_graph(&self, cmd: &Cmd) -> bool {
        use crate::format::axes::AxesTab;
        let sheet = self.current_graph().and_then(|id| self.session.project.sheet(id));
        let Some(g) = sheet.and_then(|s| s.as_graph()) else { return false };
        g.uses(match cmd {
            Cmd::DataSetsDialog | Cmd::ReverseDataSets => Setting::DataSets,
            Cmd::ReverseLegend => Setting::LegendLayout,
            Cmd::ReverseGraphRows | Cmd::TransposeGraph => Setting::Rows,
            Cmd::RotateBars => Setting::Orientation,
            Cmd::ToggleBarLabels => Setting::BarLabels,
            Cmd::ToggleIdentityLine => Setting::IdentityLine,
            Cmd::Pairwise | Cmd::Letters => Setting::Comparisons,
            Cmd::RiskTable => return g.kind.is_survival(),
            Cmd::FormatAxes(Some(AxesTab::Y2)) => Setting::SecondYAxis,
            Cmd::FormatAxes(Some(AxesTab::X | AxesTab::Y | AxesTab::Titles)) => {
                return g.kind.has_axes();
            }
            _ => return true,
        })
    }

    /// Handles Change/Format commands for graphs, axes, tables, and layouts.
    pub(super) fn exec_format(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        // The menus gray these out; the command palette lists every command.
        let of_drawing = matches!(
            cmd,
            Cmd::DataSetsDialog
                | Cmd::ReverseDataSets
                | Cmd::ReverseLegend
                | Cmd::ReverseGraphRows
                | Cmd::TransposeGraph
                | Cmd::RotateBars
                | Cmd::ToggleBarLabels
                | Cmd::ToggleIdentityLine
        );
        if of_drawing && self.current_graph().is_some() && !self.acts_on_graph(&cmd) {
            self.status("This command changes nothing on this type of graph");
            return None;
        }
        let cmd = self.exec_format_dialogs(ctx, cmd)?;
        let cmd = self.exec_table_format(cmd)?;
        self.exec_graph_transforms(ctx, cmd)
    }

    /// Opens Format Graph, Format Axes, Graph Type, Format Table, Format Points, and Match Graphs.
    fn exec_format_dialogs(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::FormatGraph => {
                if let Some(g) = self.current_graph() {
                    // The data set selected on the graph is shown first.
                    let current = match self.ui.graph.selected {
                        Some(Tag::DataSet(i)) => i,
                        _ => 0,
                    };
                    if let Some(st) = crate::format::graph::FormatGraphState::new(
                        self,
                        g,
                        crate::format::graph::GraphTab::Appearance,
                        current,
                    ) {
                        self.ui.dialog = Dialog::FormatGraph(Box::new(st));
                    }
                }
            }
            Cmd::FormatAxes(tab) => {
                if let Some(g) = self.current_graph() {
                    let tab = tab.unwrap_or(crate::format::axes::AxesTab::Frame);
                    if let Some(st) = crate::format::axes::FormatAxesState::new(self, g, tab) {
                        self.ui.dialog = Dialog::FormatAxes(Box::new(st));
                    }
                }
            }
            Cmd::ChangeGraphTypeDialog => {
                if let Some(g) = self.current_graph() {
                    self.ui.dialog =
                        Dialog::NewGraph(Box::new(dialogs::NewGraphState::change(self, g)));
                }
            }
            Cmd::FormatGraphAt(focus) => self.open_format_graph_at(ctx, focus),
            Cmd::FormatTable => {
                if let Some(id) = self.current_table() {
                    self.ui.dialog = Dialog::TableFormat(id);
                }
            }
            Cmd::FormatPointsDialog => match dialogs::FormatPoints::new(self) {
                Some(st) => self.ui.dialog = Dialog::FormatPoints(st),
                None => {
                    self.status("Select values in a data table or in the output table of results");
                }
            },
            Cmd::MatchGraphs => {
                if self.current_graph().is_some() {
                    self.ui.dialog = Dialog::MatchGraphs(dialogs::MatchGraphsState::new(self));
                }
            }
            Cmd::DataSetsDialog => {
                if let Some((g, SheetKind::Graph)) = self.current()
                    && let Some(st) = dialogs::DataSetsState::new(self, g)
                {
                    self.ui.dialog = Dialog::DataSets(st);
                }
            }
            Cmd::DefineColorScheme => {
                self.ui.dialog =
                    Dialog::ColorScheme(Box::new(dialogs::ColorSchemeState::new(self)));
            }
            Cmd::ResizeDialog => {
                if let Some((g, SheetKind::Graph)) = self.current() {
                    let size = self
                        .session
                        .project
                        .sheet(g)
                        .and_then(|s| s.as_graph())
                        .map_or([260.0, 200.0], |s| [s.width, s.height]);
                    self.ui.dialog = Dialog::Resize(size);
                }
            }
            Cmd::PageSizeDialog => {
                if let Some((l, SheetKind::Layout)) = self.current()
                    && let Some(st) = dialogs::PageSizeState::new(self, l)
                {
                    self.ui.dialog = Dialog::PageSize(st);
                }
            }
            other => return Some(other),
        }
        None
    }

    /// Opens Format Graph or Format Axes directly on the clicked graph element's tab.
    fn open_format_graph_at(
        &mut self,
        ctx: &egui::Context,
        focus: crate::views::graph::FormatFocus,
    ) {
        use crate::format::axes::AxesTab as A;
        use crate::format::graph::GraphTab as G;
        use crate::views::graph::FormatFocus as F;
        let Some(g) = self.current_graph() else { return };
        let has_axes = (self.session.project.sheet(g).and_then(|s| s.as_graph()))
            .is_some_and(|g| g.kind.has_axes());
        let graph_tab = match focus {
            F::DataSet(i) => Some((G::Appearance, i)),
            F::Curve(_) => Some((G::Appearance, 0)),
            // The labels of a heat map are no axes, and the empty part of a pie is the pie.
            F::Graph | F::XAxis | F::YAxis | F::Y2Axis if !has_axes => Some((G::Appearance, 0)),
            F::Legend | F::Graph => Some((G::Settings, 0)),
            F::Annotations => Some((G::Annotations, 0)),
            _ => None,
        };
        if let Some((tab, i)) = graph_tab {
            if let Some(mut st) = crate::format::graph::FormatGraphState::new(self, g, tab, i) {
                if let F::Curve(c) = focus {
                    st = st.with_curve(c);
                }
                self.ui.dialog = Dialog::FormatGraph(Box::new(st));
            }
        } else {
            let tab = match focus {
                F::XAxis => A::X,
                F::YAxis => A::Y,
                F::Y2Axis => A::Y2,
                _ => A::Titles,
            };
            self.exec(ctx, Cmd::FormatAxes(Some(tab)));
        }
    }

    /// Handles table formatting dialogs, subcolumn insertion, and context-sensitive font sizing.
    fn exec_table_format(&mut self, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::NumberFormatDialog => match self.current() {
                Some((t, SheetKind::Data)) => {
                    let d = self.session.project.table(t, None).and_then(|x| x.decimals);
                    self.ui.dialog = Dialog::NumberFormat(t, d);
                }
                Some((r, SheetKind::Results)) => {
                    if let Some(st) = dialogs::DecimalFormat::new(self, r) {
                        self.ui.dialog = Dialog::DecimalFormat(st);
                    }
                }
                _ => {}
            },
            Cmd::ColumnWidthDialog => {
                let w = self.ui.table.col_width;
                self.ui.dialog = Dialog::ColumnWidth(w);
            }
            Cmd::ColumnTitlesDialog => {
                if let Some((t, SheetKind::Data)) = self.current()
                    && let Some(st) = dialogs::ColumnTitles::new(self, t)
                {
                    self.ui.dialog = Dialog::ColumnTitles(st);
                }
            }
            Cmd::OneMoreSubcolumn => {
                if let Some((t, SheetKind::Data)) = self.current() {
                    let r = self.session.edit_table(t, "Add a subcolumn", |tb| {
                        if tb.kind.supports_subcolumns() {
                            let n = tb.replicates + 1;
                            tb.set_replicates(n);
                        }
                    });
                    if let Err(e) = r {
                        self.status(e.to_string());
                    }
                }
            }
            Cmd::FontSize(delta) => self.adjust_font_size(delta),
            other => return Some(other),
        }
        None
    }

    /// Increments or decrements font size on info notes, selected objects, graph text, or tables.
    fn adjust_font_size(&mut self, delta: f32) {
        if let Some((id, SheetKind::Info)) = self.current() {
            let r = self.session.edit_info_once(id, "Notes font size", |i| {
                i.format.size = (i.format.size + delta).clamp(4.0, 96.0);
            });
            self.done(r, |()| "Notes font size changed".into());
            return;
        }
        let on_objects = matches!(self.current(), Some((_, SheetKind::Graph | SheetKind::Layout)))
            && crate::objects::selection(self).iter().any(|t| matches!(t, Tag::Annotation(_)));
        if on_objects {
            crate::objects::apply(self, crate::objects::ObjectOp::FontSize(delta));
        } else if let Some((g, SheetKind::Graph)) = self.current() {
            // The selected element of the graph, or every text of the graph.
            let sel = self.ui.graph.selected;
            let grow = |v: &mut f32| *v = (*v + delta).clamp(4.0, 72.0);
            let r = self.session.edit_graph(g, "Font size", |spec| match sel {
                Some(Tag::Title) => grow(&mut spec.title_size),
                Some(Tag::Legend | Tag::LegendEntry(_)) => grow(&mut spec.legend.font_size),
                Some(Tag::XAxis) => grow(&mut spec.x_axis.font_size),
                Some(Tag::YAxis) => grow(&mut spec.y_axis.font_size),
                Some(Tag::Y2Axis) => grow(&mut spec.y2_axis.font_size),
                Some(Tag::AxisTitle(0)) => grow(&mut spec.x_axis.title_size),
                Some(Tag::AxisTitle(1)) => grow(&mut spec.y_axis.title_size),
                Some(Tag::AxisTitle(_)) => grow(&mut spec.y2_axis.title_size),
                _ => {
                    grow(&mut spec.title_size);
                    grow(&mut spec.legend.font_size);
                    for a in [&mut spec.x_axis, &mut spec.y_axis, &mut spec.y2_axis] {
                        grow(&mut a.font_size);
                        grow(&mut a.title_size);
                    }
                }
            });
            self.report(r);
        } else if matches!(self.current(), Some((_, SheetKind::Data))) {
            self.session.prefs.table_font_size =
                (self.session.prefs.table_font_size + delta).clamp(8.0, 28.0);
            crate::prefs_store::save(&self.session.prefs);
        } else {
            self.status("Select the text objects to enlarge or reduce");
        }
    }

    /// Handles direct graph/layout transformations: kind, palette, orientation, size, and colors.
    fn exec_graph_transforms(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::GraphType(k) => {
                if let Some(g) = self.current_graph() {
                    let r = self.session.edit_graph(g, "Graph type", |s| s.set_kind(k));
                    self.report(r);
                }
            }
            Cmd::ColorScheme(name) => {
                if let Some(g) = self.current_graph() {
                    let scheme = variance_engine::core::style::find_scheme(
                        &self.session.project.color_schemes,
                        &name,
                    );
                    let r =
                        self.session.edit_graph(g, "Palette", |s| s.apply_color_scheme(&scheme));
                    self.report(r);
                }
            }
            Cmd::CycleScheme(delta) => {
                if let Some(g) = self.current_graph() {
                    let schemes = builtin_schemes();
                    let cur = self
                        .session
                        .project
                        .sheet(g)
                        .and_then(|s| s.as_graph())
                        .map(|s| s.color_scheme.clone())
                        .unwrap_or_default();
                    let i = schemes.iter().position(|s| s.name == cur).unwrap_or(0) as i32;
                    let n = schemes.len() as i32;
                    let next = schemes[((i + delta) % n + n) as usize % n as usize].name.clone();
                    self.status(crate::i18n::tr_args("Palette: {}", &[&next]));
                    self.exec(ctx, Cmd::ColorScheme(next));
                }
            }
            Cmd::ResizeGraph(f) => {
                if let Some(g) = self.current_graph() {
                    let r = self.session.edit_graph(g, "Resize graph", |s| s.resize(f));
                    self.report(r);
                }
            }
            Cmd::Landscape => {
                if let Some((id, SheetKind::Layout)) = self.current() {
                    let r = self
                        .session
                        .edit_layout(id, "Page orientation", |l| l.landscape = !l.landscape);
                    self.report(r);
                }
            }
            Cmd::ReverseDataSets => {
                self.edit_current_graph("Reverse data sets", |g| g.datasets.reverse());
            }
            Cmd::ReverseLegend => {
                self.edit_current_graph("Reverse legend", |g| g.legend.reverse = !g.legend.reverse);
            }
            Cmd::ReverseGraphRows => {
                self.edit_current_graph("Reverse rows", |g| g.reverse_rows = !g.reverse_rows);
            }
            Cmd::TransposeGraph => {
                self.edit_current_graph("Swap rows and columns", |g| g.transpose = !g.transpose);
            }
            Cmd::RotateBars => self.edit_current_graph("Rotate bars", |g| {
                g.orientation = if g.orientation == Orientation::Vertical {
                    Orientation::Horizontal
                } else {
                    Orientation::Vertical
                };
            }),
            Cmd::ToggleBarLabels => self.edit_current_graph("Bar labels", |g| {
                g.bar_labels =
                    if g.bar_labels.is_some() { None } else { Some(BarLabels::default()) };
            }),
            Cmd::ToggleIdentityLine => {
                self.edit_current_graph("Y = X line", |g| g.identity_line = !g.identity_line);
            }
            Cmd::BackgroundColor | Cmd::PlotAreaColor => match self.current() {
                Some((id, k @ (SheetKind::Graph | SheetKind::Layout))) => {
                    let plot = cmd == Cmd::PlotAreaColor && k == SheetKind::Graph;
                    self.ui.dialog = Dialog::SheetColor(dialogs::SheetColor::new(self, id, plot));
                }
                _ => self.status("Select a graph or layout first"),
            },
            other => return Some(other),
        }
        None
    }
}
