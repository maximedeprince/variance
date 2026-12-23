//! Sheet creation, graph/layout annotations, analysis overlays, info-sheet edits, and arrange commands.

use super::Cmd;
use crate::app::App;
use crate::dialogs::{self, Dialog, SeriesState};
use eframe::egui;
use variance_engine::core::graph::{
    Annotation, Arrows, LetterCase, LettersSpec, PairwiseLabel, PairwiseSpec, RiskTableSpec,
};
use variance_engine::core::style::{Color, LineDash};
use variance_engine::core::{SheetId, SheetKind};
use variance_engine::render::Tag;

impl App {
    /// Handles Insert, Arrange, and Info-sheet commands; returns `Some(cmd)` if unhandled.
    pub(super) fn exec_insert(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        let cmd = self.exec_create_sheets(cmd)?;
        let cmd = self.exec_graph_annotations(ctx, cmd)?;
        self.exec_objects_and_info(ctx, cmd)
    }

    /// Handles creating new info/graph/layout sheets, repeating analyses, and generating series.
    fn exec_create_sheets(&mut self, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::NewInfo => {
                let r = self.session.new_info();
                self.report(r);
            }
            Cmd::NewGraph => {
                let source = self.current().and_then(|(id, k)| match k {
                    SheetKind::Data => Some((id, None)),
                    SheetKind::Results => Some((id, Some(0))),
                    SheetKind::Graph => self
                        .session
                        .project
                        .sheet(id)
                        .and_then(|s| s.as_graph())
                        .map(|g| (g.source, g.source_output)),
                    _ => None,
                });
                // The dialog shows the graph types of the table as pictures.
                let source = source
                    .or_else(|| self.session.sheets(SheetKind::Data).first().map(|t| (*t, None)));
                match source {
                    Some(src) => {
                        self.ui.dialog = Dialog::NewGraph(Box::new(dialogs::NewGraphState::new(
                            self,
                            Some(src),
                        )));
                    }
                    None => self.status("Create a data table first"),
                }
            }
            Cmd::BatchGraphsDialog => {
                if self.session.sheets(SheetKind::Data).is_empty() {
                    self.status("Create a data table first");
                } else {
                    self.ui.dialog = Dialog::BatchGraphs(Box::new(
                        dialogs::BatchGraphsState::all_tables(&self.session),
                    ));
                }
            }
            Cmd::NewLayoutDialog => {
                self.ui.dialog = Dialog::Layout(dialogs::LayoutState::new(&self.session));
            }
            Cmd::ArrangeLayoutDialog => match self.current() {
                Some((id, SheetKind::Layout)) => {
                    self.ui.dialog =
                        Dialog::Layout(dialogs::LayoutState::rearrange(&self.session, id));
                }
                _ => self.ui.dialog = Dialog::Layout(dialogs::LayoutState::new(&self.session)),
            },
            Cmd::RepeatOnTable => {
                let target = self.current().and_then(|(id, _)| self.session.root_table(id));
                match target {
                    Some(t) => {
                        self.ui.dialog = Dialog::RepeatOnTable(dialogs::RepeatState::new(t));
                    }
                    None => self.status("Choose the data table to analyze and graph"),
                }
            }
            Cmd::CreateSeries => {
                if self.current_table().is_some() {
                    self.ui.dialog = Dialog::Series(SeriesState::default());
                }
            }
            Cmd::PlaceGraphDialog => self.open_place_graph_dialog(),
            other => return Some(other),
        }
        None
    }

    /// Opens the Place Graphs dialog for the active layout sheet.
    fn open_place_graph_dialog(&mut self) {
        let Some((layout, SheetKind::Layout)) = self.current() else {
            self.status("Select a layout first");
            return;
        };
        self.ui.dialog =
            Dialog::PlaceGraph(Box::new(dialogs::PlaceGraphState::new(&self.session, layout)));
    }

    /// Handles analysis overlays (pairwise brackets, letters, risk table) and drawing tools.
    fn exec_graph_annotations(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::Pairwise | Cmd::Letters | Cmd::RiskTable => {
                self.insert_analysis_overlay(ctx, &cmd);
            }
            Cmd::AddText
            | Cmd::AddLine
            | Cmd::AddArrow
            | Cmd::AddLineText
            | Cmd::AddRect
            | Cmd::AddEllipse
            | Cmd::AddArc => self.activate_or_place_shape(&cmd),
            Cmd::AddTextBox => self.activate_or_place_textbox(),
            Cmd::EmbeddedTableDialog | Cmd::InsertConstantDialog | Cmd::ImportPicture => {
                self.insert_embedded_or_picture(&cmd);
            }
            other => return Some(other),
        }
        None
    }

    /// Adds or opens settings for pairwise brackets, compact letters, or a number-at-risk table.
    fn insert_analysis_overlay(&mut self, ctx: &egui::Context, cmd: &Cmd) {
        let Some(g) = self.current_graph() else {
            self.status("Select a graph first");
            return;
        };
        let source = self.session.project.sheet(g).and_then(|s| s.as_graph()).map(|s| s.source);
        let results: Option<SheetId> =
            self.session.sheets(SheetKind::Results).into_iter().find(|r| {
                self.session.project.sheet(*r).and_then(|s| s.as_results()).is_some_and(|rs| {
                    Some(rs.input) == source
                        && rs.book.as_ref().is_some_and(|b| {
                            if *cmd == Cmd::Letters {
                                !b.letters.is_empty()
                            } else {
                                !b.comparisons.is_empty()
                            }
                        })
                })
            });
        // Inserting what the graph already shows opens its settings (they hold the
        // Remove button) instead of silently removing it.
        let present =
            self.session.project.sheet(g).and_then(|s| s.as_graph()).is_some_and(|s| match cmd {
                Cmd::Pairwise => s.pairwise.is_some(),
                Cmd::Letters => s.letters.is_some(),
                _ => s.risk_table.is_some(),
            });
        if present && *cmd == Cmd::Pairwise {
            let spec = self
                .session
                .project
                .sheet(g)
                .and_then(|s| s.as_graph())
                .and_then(|s| s.pairwise.clone());
            if let Some(spec) = spec {
                self.ui.dialog =
                    Dialog::Pairwise(Box::new(dialogs::PairwiseState { graph: g, spec }));
            }
            return;
        }
        if !present && *cmd != Cmd::RiskTable && !self.acts_on_graph(cmd) {
            self.status("Brackets and letters go above column graphs whose bars are vertical");
            return;
        }
        if present {
            self.exec(ctx, Cmd::FormatGraphAt(crate::views::graph::FormatFocus::Annotations));
            self.status(
                "Already on the graph: change or remove it under \u{201c}Annotations from analyses\u{201d}",
            );
            return;
        }
        if *cmd == Cmd::RiskTable {
            self.insert_risk_table(g);
            return;
        }
        match results {
            // The comparisons to plot are chosen in their dialog.
            Some(res) if *cmd == Cmd::Pairwise => {
                let spec = PairwiseSpec {
                    results: res,
                    label: PairwiseLabel::Asterisks,
                    threshold: None,
                    font_size: 10.0,
                    line_width: 1.0,
                    hidden: Vec::new(),
                    prefix: "P = ".into(),
                    color: None,
                    offsets: Vec::new(),
                };
                self.ui.dialog =
                    Dialog::Pairwise(Box::new(dialogs::PairwiseState { graph: g, spec }));
            }
            Some(res) => {
                let r = self.session.edit_graph(g, "Compact letter display", |spec| {
                    spec.letters = Some(LettersSpec {
                        results: res,
                        font_size: 11.0,
                        outside: false,
                        style: LetterCase::default(),
                    });
                });
                self.report(r);
            }
            None => {
                self.status("No analysis of these data provides comparisons: run a t test or an ANOVA with multiple comparisons first");
            }
        }
    }

    /// Attaches a number-at-risk table below a survival graph.
    fn insert_risk_table(&mut self, g: SheetId) {
        let survival = self.session.project.sheet(g).and_then(|s| s.as_graph()).is_some_and(|s| {
            s.kind.is_survival()
                && self
                    .session
                    .project
                    .table(s.source, s.source_output)
                    .is_some_and(|t| t.kind == variance_engine::core::TableKind::Survival)
        });
        if !survival {
            self.status("The number-at-risk table goes below survival curves of a survival table");
            return;
        }
        let r = self.session.edit_graph(g, "Number-at-risk table", |spec| {
            spec.risk_table = Some(RiskTableSpec {
                font_size: 9.0,
                show_title: true,
                color_rows: false,
                separators: false,
                border: false,
            });
        });
        self.report(r);
    }

    /// Selects a drawing tool for mouse placement or directly inserts a default shape annotation.
    fn activate_or_place_shape(&mut self, cmd: &Cmd) {
        let Some((id, kind)) =
            self.current().filter(|(_, k)| matches!(k, SheetKind::Graph | SheetKind::Layout))
        else {
            self.status("Select a graph or layout first");
            return;
        };
        // On screen, the object is drawn with the mouse: the command picks the tool
        // (a second click on the same tool puts it back).
        if !self.ui.place_objects_directly {
            let tool = crate::views::graph::DrawTool::of(cmd);
            if self.ui.graph.tool == tool {
                self.ui.graph.tool = None;
                self.status("Ready");
            } else if let Some(t) = tool {
                self.ui.graph.tool = Some(t);
                self.ui.graph.clear();
                self.status(t.hint());
            }
            return;
        }
        let a = match cmd {
            Cmd::AddText => Annotation::text(20.0, 20.0, "Text", 11.0),
            Cmd::AddLine | Cmd::AddArrow | Cmd::AddLineText => Annotation::Line {
                x1: 20.0,
                y1: 40.0,
                x2: 100.0,
                y2: 40.0,
                color: Color::BLACK,
                width: 1.0,
                dash: LineDash::Solid,
                arrows: if *cmd == Cmd::AddArrow { Arrows::End } else { Arrows::None },
                label: if *cmd == Cmd::AddLineText { "Text".into() } else { String::new() },
            },
            Cmd::AddRect => Annotation::Rect {
                x: 20.0,
                y: 20.0,
                w: 80.0,
                h: 40.0,
                stroke: Color::BLACK,
                fill: None,
                radius: 0.0,
            },
            _ => Annotation::Ellipse {
                x: 20.0,
                y: 20.0,
                w: 80.0,
                h: 40.0,
                stroke: Color::BLACK,
                fill: None,
                arc: (*cmd == Cmd::AddArc).then_some((0.0, 180.0)),
            },
        };
        let r = if kind == SheetKind::Graph {
            self.session.edit_graph(id, "Add object", |g| g.annotations.push(a))
        } else {
            self.session.edit_layout(id, "Add object", |l| l.annotations.push(a))
        };
        self.report(r);
        self.status("Object added: drag it with the mouse, edit it in the inspector");
    }

    /// Selects the framed text box tool or places a default boxed text annotation.
    fn activate_or_place_textbox(&mut self) {
        let Some((id, kind)) =
            self.current().filter(|(_, k)| matches!(k, SheetKind::Graph | SheetKind::Layout))
        else {
            self.status("Select a graph or layout first");
            return;
        };
        if !self.ui.place_objects_directly {
            let tool = Some(crate::views::graph::DrawTool::TextBox);
            if self.ui.graph.tool == tool {
                self.ui.graph.tool = None;
                self.status("Ready");
            } else {
                self.ui.graph.tool = tool;
                self.ui.graph.clear();
                self.status(crate::views::graph::DrawTool::TextBox.hint());
            }
            return;
        }
        let mut a = Annotation::text(20.0, 20.0, "Text", 11.0);
        if let Annotation::Text { boxed, fill, .. } = &mut a {
            *boxed = true;
            *fill = Some(Color::WHITE);
        }
        self.push_annotation(id, kind, a, "Add text box");
    }

    /// Inserts an embedded table, info constant, or raster picture onto the active graph/layout.
    fn insert_embedded_or_picture(&mut self, cmd: &Cmd) {
        let Some((id, _)) =
            self.current().filter(|(_, k)| matches!(k, SheetKind::Graph | SheetKind::Layout))
        else {
            self.status("Select a graph or layout first");
            return;
        };
        match cmd {
            Cmd::EmbeddedTableDialog => {
                self.ui.dialog = Dialog::EmbeddedTable(dialogs::EmbeddedTable::new(id));
            }
            Cmd::InsertConstantDialog => {
                self.ui.dialog = Dialog::InsertConstant(dialogs::InsertConstant::new(id));
            }
            _ => {
                if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
                    .add_filter(
                        crate::i18n::tr("Pictures"),
                        &[
                            "svg", "emf", "wmf", "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff",
                            "tga", "ico", "pcx",
                        ],
                    )
                    .pick_file()
                {
                    let r = self.session.insert_picture(id, &p);
                    self.done(r, |()| "Picture placed: drag it, resize it in the Inspector".into());
                }
            }
        }
    }

    /// Handles Arrange object operations, position/format object dialogs, and info-sheet commands.
    fn exec_objects_and_info(&mut self, ctx: &egui::Context, cmd: Cmd) -> Option<Cmd> {
        match cmd {
            Cmd::Object(op) => crate::objects::apply(self, op),
            Cmd::FormatObject => {
                if let (
                    Some((id, SheetKind::Graph | SheetKind::Layout)),
                    Some(Tag::Annotation(i)),
                ) = (self.current(), self.ui.graph.selected)
                {
                    self.ui.dialog = Dialog::FormatObject(id, i);
                }
            }
            Cmd::PositionDialog => self.open_position_dialog(),
            Cmd::ImportNotes
            | Cmd::NotesFontDialog
            | Cmd::NotesFormatDialog
            | Cmd::LinkInfoDialog
            | Cmd::NotesMark(_) => self.exec_info_command(ctx, cmd),
            other => return Some(other),
        }
        None
    }

    /// Opens the Position and Size dialog for the currently selected annotation or layout item.
    fn open_position_dialog(&mut self) {
        let Some((id, _)) = self.current() else { return };
        let first = crate::objects::selection(self).into_iter().next();
        let v = match (first, self.session.project.sheet(id).map(|s| &s.content)) {
            (Some(Tag::Annotation(i)), Some(variance_engine::core::SheetContent::Graph(g))) => {
                g.annotations.get(i).map(|a| crate::objects::bounds(&self.session.project, a))
            }
            (Some(Tag::Annotation(i)), Some(variance_engine::core::SheetContent::Layout(l))) => {
                l.annotations.get(i).map(|a| crate::objects::bounds(&self.session.project, a))
            }
            (Some(Tag::LayoutItem(i)), Some(variance_engine::core::SheetContent::Layout(l))) => {
                l.items.get(i).map(|it| (it.x, it.y, it.x + it.w, it.y + it.h))
            }
            _ => None,
        };
        match v {
            Some((x0, y0, x1, y1)) => {
                self.ui.dialog = Dialog::Position([x0, y0, x1 - x0, y1 - y0]);
            }
            None => self.status("Select an object first"),
        }
    }

    /// Handles import, formatting, table linking, and markup commands on info sheets.
    fn exec_info_command(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let Some((id, SheetKind::Info)) = self.current() else {
            self.status("Select a notes sheet first");
            return;
        };
        match cmd {
            Cmd::ImportNotes => {
                if let Some(p) = crate::app::file_dialog(&self.session.prefs.project_folder)
                    .add_filter(crate::i18n::tr("Text files"), &["txt", "csv", "dat", "prn", "tsv"])
                    .add_filter(crate::i18n::tr("All files"), &["*"])
                    .pick_file()
                {
                    let r = self.session.import_info(id, &p);
                    self.done(r, |(n, notes)| {
                        let tpl = if notes {
                            "{} constant(s) and notes imported"
                        } else {
                            "{} constant(s) imported"
                        };
                        crate::i18n::tr_args(tpl, &[&n])
                    });
                }
            }
            Cmd::NotesFontDialog | Cmd::NotesFormatDialog => {
                if let Some(st) =
                    crate::views::info::NotesFormatState::new(self, id, cmd == Cmd::NotesFontDialog)
                {
                    self.ui.dialog = Dialog::NotesFormat(st);
                }
            }
            Cmd::LinkInfoDialog => {
                let linked = self
                    .session
                    .project
                    .sheet(id)
                    .and_then(|s| s.as_info())
                    .and_then(|i| i.linked_table);
                self.ui.dialog = Dialog::LinkInfo((id, linked));
            }
            Cmd::NotesMark(m) => crate::views::info::apply_mark(self, ctx, id, &m),
            _ => {}
        }
    }
}
