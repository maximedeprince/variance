//! Headless tests of the user interface: the application is driven frame by frame on
//! every kind of sheet and dialog to catch panics and layout errors without a window.

use crate::app::App;
use crate::commands::Cmd;
use crate::dialogs::{Dialog, FindState, SeriesState};
use eframe::egui;
use variance_engine::NewTable;
use variance_engine::core::prefs::Preferences;
use variance_engine::core::{ParamSet, SheetKind, TableKind};

fn run_frame(app: &mut App, ctx: &egui::Context, frame: &mut eframe::Frame) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))),
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| eframe::App::update(app, ctx, frame));
}

fn frames(app: &mut App, ctx: &egui::Context, frame: &mut eframe::Frame, n: usize) {
    for _ in 0..n {
        run_frame(app, ctx, frame);
    }
}

/// Constructor producing a dialog from the current application state.
type DialogBuilder = Box<dyn Fn(&App) -> Dialog>;

/// Populates one sample table per [`TableKind`], runs representative analyses, and returns `(xy, col, mv)`.
fn populate_tables_and_analyses(
    app: &mut App,
    ctx: &egui::Context,
    frame: &mut eframe::Frame,
) -> (variance_engine::core::SheetId, variance_engine::core::SheetId, variance_engine::core::SheetId)
{
    for kind in TableKind::ALL {
        let opts = NewTable { sample: Some(0), ..NewTable::of(kind) };
        app.session.new_table(&format!("{} data", kind.label()), &opts).expect("new table");
        frames(app, ctx, frame, 2);
    }
    let table_of = |app: &App, kind: TableKind| {
        app.session
            .sheets(SheetKind::Data)
            .into_iter()
            .find(|id| app.session.project.table(*id, None).is_some_and(|t| t.kind == kind))
            .expect("table")
    };
    let xy = table_of(app, TableKind::XY);
    let col = table_of(app, TableKind::Column);
    let surv = table_of(app, TableKind::Survival);
    let mv = table_of(app, TableKind::MultipleVariables);
    let grouped = table_of(app, TableKind::Grouped);
    for (analysis, input) in [
        ("nonlin", xy),
        ("linear", xy),
        ("anova1", col),
        ("ttest", col),
        ("descriptive", col),
        ("survival", surv),
        ("pca", mv),
        ("hclust", mv),
        ("anova2", grouped),
        ("frequency", col),
    ] {
        app.session
            .add_analysis(analysis, input, None, &[], &ParamSet::new())
            .unwrap_or_else(|e| panic!("{analysis}: {e}"));
        frames(app, ctx, frame, 1);
    }
    (xy, col, mv)
}

/// Drives every sheet view, results tab, graph format dialog, and table edit command.
fn visit_all_sheets_and_edit_table(
    app: &mut App,
    ctx: &egui::Context,
    frame: &mut eframe::Frame,
    xy: variance_engine::core::SheetId,
) {
    let all: Vec<_> = app.session.project.sheets.iter().map(|s| s.id).collect();
    for id in all {
        app.cmd(Cmd::Goto(id));
        frames(app, ctx, frame, 2);
        if app.session.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Results) {
            for tab in 0..8 {
                app.ui.results_tab = tab;
                frames(app, ctx, frame, 1);
            }
        }
        if app.session.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Graph) {
            app.cmd(Cmd::FormatGraph);
            frames(app, ctx, frame, 2);
            app.ui.dialog = Dialog::None;
        }
    }
    app.cmd(Cmd::Goto(xy));
    frames(app, ctx, frame, 1);
    for c in [
        Cmd::SelectAll,
        Cmd::ExcludeValues,
        Cmd::ExcludeValues,
        Cmd::SortByX,
        Cmd::ReverseRows,
        Cmd::InsertRows,
        Cmd::DeleteRows,
        Cmd::InsertDataSet,
        Cmd::Undo,
        Cmd::Redo,
        Cmd::FormatTable,
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 1);
    }
    app.ui.dialog = Dialog::None;
}

/// Opens every major dialog and every analysis parameter editor for a few headless frames.
fn drive_every_dialog(
    app: &mut App,
    ctx: &egui::Context,
    frame: &mut eframe::Frame,
    xy: variance_engine::core::SheetId,
    mv: variance_engine::core::SheetId,
) {
    let dialogs: Vec<DialogBuilder> = vec![
        Box::new(|_| Dialog::Welcome(Box::default())),
        Box::new(|a| Dialog::Analyze(Box::new(crate::dialogs::AnalyzeState::new(a)))),
        Box::new(|_| Dialog::WhichTest),
        Box::new(move |a| {
            Dialog::Params(Box::new(crate::dialogs::ParamsState::new_analysis(
                &a.session, "nonlin", xy, None,
            )))
        }),
        Box::new(move |a| {
            Dialog::Params(Box::new(crate::dialogs::ParamsState::new_analysis(
                &a.session,
                "multiple_linear",
                mv,
                None,
            )))
        }),
        Box::new(|a| Dialog::Preferences(Box::new(a.session.prefs.clone()))),
        Box::new(|_| Dialog::Script(Box::default())),
        Box::new(|_| Dialog::About),
        Box::new(|_| Dialog::Guide(crate::dialogs::Guide::CurveFitting)),
        Box::new(|_| Dialog::Shortcuts),
        Box::new(|_| Dialog::Find(FindState::default())),
        Box::new(|_| Dialog::Series(SeriesState::default())),
        Box::new(|a| Dialog::Layout(crate::dialogs::LayoutState::new(&a.session))),
        Box::new(|a| Dialog::MatchGraphs(crate::dialogs::MatchGraphsState::new(a))),
        Box::new(|_| Dialog::Message("Title".into(), "Message".into())),
        Box::new(|a| {
            Dialog::ImportSummary(crate::dialogs::ImportSummaryState {
                title: "Prism import".into(),
                message: "Imported 2 Prism data tables.".into(),
                tables: a.session.sheets(SheetKind::Data),
            })
        }),
        Box::new(|a| {
            Dialog::BatchGraphs(Box::new(crate::dialogs::BatchGraphsState::all_tables(&a.session)))
        }),
        Box::new(|a| {
            Dialog::ImportSheets(Box::new(crate::dialogs::ImportSheetsState::new(
                "study.prism".into(),
                variance_engine::io::project::OpenedProject {
                    project: a.session.project.clone(),
                    import_notice: Some("Imported 2 Prism data tables.".into()),
                },
            )))
        }),
        Box::new(|_| Dialog::confirm_quit()),
    ];
    for make in dialogs {
        app.ui.dialog = make(app);
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    for r in app.session.sheets(SheetKind::Results) {
        if let Some(st) = crate::dialogs::ParamsState::edit(&app.session, r) {
            app.ui.dialog = Dialog::Params(Box::new(st));
            frames(app, ctx, frame, 1);
        }
    }
    app.ui.dialog = Dialog::None;
}

#[test]
fn drive_every_view_and_dialog() {
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.place_objects_directly = true;
    frames(&mut app, &ctx, &mut frame, 2); // welcome dialog
    let (xy, col, mv) = populate_tables_and_analyses(&mut app, &ctx, &mut frame);
    // Annotations from analyses on a column graph.
    let col_graph = app
        .session
        .sheets(SheetKind::Graph)
        .into_iter()
        .find(|g| {
            app.session
                .project
                .sheet(*g)
                .and_then(|s| s.as_graph())
                .is_some_and(|g| g.source == col)
        })
        .expect("column graph");
    app.session.current = Some(col_graph);
    for c in [
        Cmd::Pairwise,
        Cmd::Letters,
        Cmd::AddText,
        Cmd::AddArrow,
        Cmd::ResizeGraph(1.2),
        Cmd::CycleScheme(1),
    ] {
        app.cmd(c);
        frames(&mut app, &ctx, &mut frame, 1);
    }
    // A layout with every graph.
    let graphs = app.session.sheets(SheetKind::Graph);
    app.session.new_layout(&graphs, 3, 3, true).expect("layout");
    visit_all_sheets_and_edit_table(&mut app, &ctx, &mut frame, xy);
    drive_every_dialog(&mut app, &ctx, &mut frame, xy, mv);
    // Undo everything that is undoable without panicking, then redo some.
    for _ in 0..200 {
        if !app.session.undo() {
            break;
        }
    }
    frames(&mut app, &ctx, &mut frame, 2);
    for _ in 0..20 {
        app.session.redo();
    }
    frames(&mut app, &ctx, &mut frame, 2);
}

#[test]
fn demo_project_opens_from_the_help_menu_command() {
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    // Unsaved changes: the command asks first.
    app.session.new_table("Scratch", &NewTable::of(TableKind::Column)).expect("new table");
    app.cmd(Cmd::DemoProject);
    frames(&mut app, &ctx, &mut frame, 1);
    assert!(matches!(app.ui.dialog, Dialog::Confirm(_)));
    app.session.dirty = false;
    app.ui.dialog = Dialog::None;
    app.cmd(Cmd::DemoProject);
    frames(&mut app, &ctx, &mut frame, 2);
    assert!(app.session.sheets(SheetKind::Data).len() >= 8, "one table of each type");
    assert!(!app.session.sheets(SheetKind::Layout).is_empty());
    let errors: Vec<String> = app
        .session
        .sheets(SheetKind::Results)
        .into_iter()
        .filter_map(|r| app.session.project.sheet(r)?.as_results()?.error.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    for id in app.session.project.sheets.iter().map(|s| s.id).collect::<Vec<_>>() {
        app.cmd(Cmd::Goto(id));
        frames(&mut app, &ctx, &mut frame, 2);
    }
}

#[test]
fn viewing_sheets_never_modifies_the_project() {
    // Save the demonstration project, reopen it and look at every sheet: merely
    // displaying a sheet (and its inspector) must not create undo steps.
    let dir = std::env::temp_dir().join(format!("var_ui_view_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("demo.var");
    let mut demo = variance_engine::Session::default();
    demo.load_demo().expect("demo");
    demo.save(Some(&path)).expect("save");

    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), Some(path.clone()));
    frames(&mut app, &ctx, &mut frame, 2);
    assert!(!app.session.dirty, "opening marked the project as modified");
    for id in app.session.project.sheets.iter().map(|s| s.id).collect::<Vec<_>>() {
        app.cmd(Cmd::Goto(id));
        frames(&mut app, &ctx, &mut frame, 3);
        let name = app.session.project.sheet(id).map(|s| s.name.clone()).unwrap_or_default();
        assert!(
            !app.session.dirty && !app.session.undo.can_undo(),
            "viewing '{name}' modified the project ({:?})",
            app.session.undo.undo_label()
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn opening_a_file_protects_unsaved_work_and_asks_before_running_scripts() {
    use variance_engine::core::project::ProjectScript;
    let dir = std::env::temp_dir().join(format!("var_ui_open_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("scripted.var");
    let mut other = variance_engine::Session::default();
    other
        .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .expect("table");
    other.project.scripts.push(ProjectScript {
        name: "Rename".into(),
        source: "GoTo D 1\nSetSheetTitle \"Renamed by script\"\n".into(),
        run_on_open: true,
        run_on_close: false,
    });
    other.save(Some(&path)).expect("save");

    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.dialog = Dialog::None;
    // Unsaved work: opening another file asks first and keeps the current project.
    app.session.new_table("Unsaved", &NewTable::of(TableKind::XY)).expect("table");
    app.cmd(Cmd::OpenPath(path.clone()));
    frames(&mut app, &ctx, &mut frame, 1);
    assert!(matches!(app.ui.dialog, Dialog::Confirm(_)));
    assert!(app.session.project.sheets.iter().any(|s| s.name == "Unsaved"));
    // Once discarded, the file opens; its automatic script waits for the user's consent.
    app.session.dirty = false;
    app.ui.dialog = Dialog::None;
    app.cmd(Cmd::OpenPath(path.clone()));
    frames(&mut app, &ctx, &mut frame, 1);
    assert!(
        matches!(&app.ui.dialog, Dialog::Confirm(c) if c.on_yes == vec![Cmd::AllowProjectScripts])
    );
    assert_eq!(app.session.project.sheets[0].name, "Data 1");
    app.ui.dialog = Dialog::None;
    app.cmd(Cmd::AllowProjectScripts);
    frames(&mut app, &ctx, &mut frame, 1);
    assert_eq!(app.session.project.sheets[0].name, "Renamed by script");
    let _ = std::fs::remove_dir_all(dir);
}

/// Exercises graph annotation, arrange, view-mode, dialog, and guide commands on the first graph.
fn exercise_graph_commands(app: &mut App, ctx: &egui::Context, frame: &mut eframe::Frame) {
    use crate::app::SplitMode;
    use crate::objects::{AlignKind, ObjectOp};
    use variance_engine::core::style::Highlight;
    let g = app.session.sheets(SheetKind::Graph)[0];
    app.cmd(Cmd::Goto(g));
    frames(app, ctx, frame, 1);
    for c in [
        Cmd::AddText,
        Cmd::AddTextBox,
        Cmd::AddRect,
        Cmd::AddArrow,
        Cmd::AddArc,
        Cmd::AddLineText,
        Cmd::FloatingNote(Highlight::Yellow),
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 1);
    }
    let objects_before =
        app.session.project.sheet(g).unwrap().as_graph().unwrap().annotations.len();
    app.cmd(Cmd::SelectAll);
    frames(app, ctx, frame, 1);
    assert!(crate::objects::selection(app).len() >= 4);
    for op in [
        ObjectOp::Align(AlignKind::Left),
        ObjectOp::Align(AlignKind::Middle),
        ObjectOp::Distribute(true),
        ObjectOp::Nudge(3.0, -2.0),
        ObjectOp::LineWidth(2.0),
        ObjectOp::FontSize(1.0),
        ObjectOp::Group,
        ObjectOp::Lock,
        ObjectOp::Lock,
        ObjectOp::Ungroup,
        ObjectOp::Duplicate,
        ObjectOp::ToBack,
        ObjectOp::ToFront,
    ] {
        app.cmd(Cmd::Object(op));
        frames(app, ctx, frame, 1);
    }
    app.cmd(Cmd::Copy);
    app.cmd(Cmd::Paste);
    frames(app, ctx, frame, 1);
    let objects_after = app.session.project.sheet(g).unwrap().as_graph().unwrap().annotations.len();
    assert!(objects_after > objects_before, "duplicate and paste add objects");
    app.cmd(Cmd::Object(ObjectOp::Delete));
    frames(app, ctx, frame, 1);
    for c in [
        Cmd::ToggleBarLabels,
        Cmd::ToggleIdentityLine,
        Cmd::ReverseDataSets,
        Cmd::ReverseLegend,
        Cmd::ReverseGraphRows,
        Cmd::TransposeGraph,
        Cmd::RotateBars,
        Cmd::RotateBars,
        Cmd::ToggleRulers,
        Cmd::ToggleGrids,
        Cmd::ZoomFit,
        Cmd::Gallery,
        Cmd::Gallery,
        Cmd::LinkedSheetsGallery,
        Cmd::Gallery,
        Cmd::Split(SplitMode::SideBySide),
        Cmd::Split(SplitMode::Stacked),
        Cmd::Split(SplitMode::Single),
        Cmd::TagLinkedSheets(Highlight::Green),
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 2);
    }
}

/// Opens graph, tool, guide, layout, table, and results dialogs sequentially.
fn exercise_dialogs_and_other_views(app: &mut App, ctx: &egui::Context, frame: &mut eframe::Frame) {
    use crate::dialogs::{self, CharSet, Guide};
    use crate::objects::ObjectOp;
    use variance_engine::core::style::Highlight;
    for c in [
        Cmd::DataSetsDialog,
        Cmd::BackgroundColor,
        Cmd::PlotAreaColor,
        Cmd::DefineColorScheme,
        Cmd::ResizeDialog,
        Cmd::EmbeddedTableDialog,
        Cmd::InsertConstantDialog,
        Cmd::PositionDialog,
        Cmd::AttachFile,
        Cmd::EquationsDialog,
        Cmd::RepeatOnTable,
        Cmd::CharMap(CharSet::Greek),
        Cmd::CharMap(CharSet::Unicode),
        Cmd::Calculators,
        Cmd::Links,
        Cmd::ReorderSheets,
        Cmd::CheckCompatibility,
    ] {
        app.ui.graph.clear();
        app.cmd(Cmd::Object(ObjectOp::Nudge(0.0, 0.0)));
        app.cmd(c);
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    for guide in [Guide::User, Guide::CurveFitting, Guide::Statistics, Guide::Tips, Guide::Cite] {
        app.cmd(Cmd::Guide(guide));
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    let l = app.session.sheets(SheetKind::Layout)[0];
    app.cmd(Cmd::Goto(l));
    frames(app, ctx, frame, 1);
    for c in [
        Cmd::Object(ObjectOp::AlignAxes(true)),
        Cmd::Object(ObjectOp::AlignAxes(false)),
        Cmd::Object(ObjectOp::EqualizeSizes),
        Cmd::Object(ObjectOp::CenterOnPage),
        Cmd::PageSizeDialog,
        Cmd::PlaceGraphDialog,
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    let t = app.session.sheets(SheetKind::Data)[0];
    app.cmd(Cmd::Goto(t));
    frames(app, ctx, frame, 1);
    app.ui.dialog = Dialog::PasteSpecial(Box::new(dialogs::PasteSpecial::new(
        t,
        (0, 1),
        "1\t2\n3\t4\n".into(),
    )));
    frames(app, ctx, frame, 2);
    app.ui.dialog = Dialog::None;
    for c in [
        Cmd::InsertDialog,
        Cmd::DeleteDialog,
        Cmd::ColumnTitlesDialog,
        Cmd::NumberFormatDialog,
        Cmd::ColumnWidthDialog,
        Cmd::FormatPointsDialog,
        Cmd::ExportTable,
        Cmd::SendToWord,
        Cmd::SendToPowerPoint,
        Cmd::OneMoreSubcolumn,
        Cmd::FontSize(1.0),
        Cmd::FontSize(-1.0),
        Cmd::ToggleRowTitles,
        Cmd::ToggleRowTitles,
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    let r = app.session.sheets(SheetKind::Results)[0];
    app.cmd(Cmd::Goto(r));
    frames(app, ctx, frame, 1);
    for c in [
        Cmd::DataAnalyzedDialog,
        Cmd::DecimalFormatDialog,
        Cmd::FormatPointsDialog,
        Cmd::ResultsCellColor(Highlight::Yellow),
        Cmd::NextResultsTab(1),
        Cmd::GotoResultsTab(0),
    ] {
        app.cmd(c);
        frames(app, ctx, frame, 2);
        app.ui.dialog = Dialog::None;
    }
    assert!(!app.session.project.sheet(r).unwrap().as_results().unwrap().highlights.is_empty());
}

#[test]
fn every_new_command_and_dialog_runs() {
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.place_objects_directly = true;
    app.ui.dialog = Dialog::None;
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    frames(&mut app, &ctx, &mut frame, 2);
    exercise_graph_commands(&mut app, &ctx, &mut frame);
    exercise_dialogs_and_other_views(&mut app, &ctx, &mut frame);
    // Both themes draw every view.
    for theme in
        [variance_engine::core::prefs::Theme::Dark, variance_engine::core::prefs::Theme::Light]
    {
        app.cmd(Cmd::SetTheme(theme));
        frames(&mut app, &ctx, &mut frame, 2);
        assert_eq!(
            ctx.style().visuals.dark_mode,
            theme == variance_engine::core::prefs::Theme::Dark
        );
    }
    // Undo everything without panicking.
    while app.session.undo() {}
    frames(&mut app, &ctx, &mut frame, 2);
}

#[test]
fn info_sheet_editor_formats_notes_and_edits_constants() {
    use crate::views::info::{NotesMark, RowOp};
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.dialog = Dialog::None;
    let id = app.session.new_info().expect("info");
    app.session
        .edit_info_once(id, "Notes", |i| {
            i.notes =
                "Assay of <b>day 2</b>, CO<sub>2</sub> 5%\nDose\t1\t2\nSee https://example.org"
                    .into();
            i.format.paragraph_indent = 0.25;
            i.format.line_spacing = 1.5;
        })
        .expect("notes");
    app.cmd(Cmd::Goto(id));
    frames(&mut app, &ctx, &mut frame, 3);
    // Dialogs of the Format menu.
    for c in [Cmd::NotesFontDialog, Cmd::NotesFormatDialog, Cmd::LinkInfoDialog] {
        app.cmd(c.clone());
        frames(&mut app, &ctx, &mut frame, 2);
        assert!(!app.ui.dialog.is_none(), "{c:?} opens a dialog");
        app.ui.dialog = Dialog::None;
    }
    // Rows: select all, move the last one to the top, insert, delete.
    let n = app.session.project.sheet(id).unwrap().as_info().unwrap().constants.len();
    app.cmd(Cmd::SelectAll);
    frames(&mut app, &ctx, &mut frame, 1);
    assert_eq!(app.ui.info.selected.len(), n);
    app.ui.info.selected = [n - 1].into();
    crate::views::info::row_op(&mut app, &ctx, id, RowOp::MoveTop, None);
    assert_eq!(
        app.session.project.sheet(id).unwrap().as_info().unwrap().constants[0].name,
        "Lab notebook"
    );
    crate::views::info::row_op(&mut app, &ctx, id, RowOp::Paste, Some("Lot\t42\nOperator\tAna"));
    let info = app.session.project.sheet(id).unwrap().as_info().unwrap().clone();
    assert_eq!(info.constants.len(), n + 2);
    assert_eq!(info.constant("Lot"), Some("42"));
    crate::views::info::row_op(&mut app, &ctx, id, RowOp::Delete, None);
    assert_eq!(app.session.project.sheet(id).unwrap().as_info().unwrap().constants.len(), n);
    // Format the selection of the notes: select "Assay" and make it italic.
    let mut state =
        egui::TextEdit::load_state(&ctx, crate::views::info::notes_id(id)).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(0),
        egui::text::CCursor::new(5),
    )));
    state.store(&ctx, crate::views::info::notes_id(id));
    app.cmd(Cmd::NotesMark(NotesMark::Italic));
    frames(&mut app, &ctx, &mut frame, 2);
    let notes = app.session.project.sheet(id).unwrap().as_info().unwrap().notes.clone();
    assert!(notes.starts_with("<i>Assay</i> of"), "{notes}");
    // The character map inserts into the notes, replacing the selection.
    crate::views::info::insert_text(&mut app, &ctx, id, "µ");
    let notes = app.session.project.sheet(id).unwrap().as_info().unwrap().notes.clone();
    assert!(notes.contains("<i>µ</i>"), "{notes}");
    // Larger font, wrap off, then undo everything.
    app.cmd(Cmd::FontSize(1.0));
    app.session.edit_info_once(id, "No wrap", |i| i.format.wrap = false).unwrap();
    frames(&mut app, &ctx, &mut frame, 2);
    assert_eq!(app.session.project.sheet(id).unwrap().as_info().unwrap().format.size, 12.0);
    while app.session.undo() {}
    frames(&mut app, &ctx, &mut frame, 2);
}

thread_local! {
    /// Screen rectangle of the Cancel button of the last Format dialog drawn.
    pub static LAST_CANCEL: std::cell::Cell<Option<egui::Rect>> = const { std::cell::Cell::new(None) };
    /// Screen rectangles of the tabs of the last Create New Graph / Change Graph Type drawn.
    pub static GRAPH_TABS: std::cell::RefCell<Vec<egui::Rect>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Drives the application with real input events (pointer, keys, text), one frame each.
struct Driver {
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    pointer: egui::Pos2,
    /// Texts put on the clipboard.
    copied: Vec<String>,
}

impl Driver {
    fn new() -> (Driver, App) {
        let ctx = egui::Context::default();
        let frame = eframe::Frame::_new_kittest();
        let mut app = App::new(&ctx, Preferences::default(), None);
        app.ui.dialog = Dialog::None;
        (Driver { ctx, frame, time: 0.0, pointer: egui::Pos2::ZERO, copied: Vec::new() }, app)
    }

    fn step(&mut self, app: &mut App, events: Vec<egui::Event>) {
        self.step_with(app, events, egui::Modifiers::NONE);
    }

    fn step_with(&mut self, app: &mut App, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
        self.draw(app, events, modifiers);
    }

    /// One frame; returns what it drew.
    fn draw(
        &mut self,
        app: &mut App,
        events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> Vec<egui::epaint::ClippedShape> {
        self.time += 1.0 / 60.0;
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            time: Some(self.time),
            modifiers,
            events,
            ..Default::default()
        };
        eframe::App::raw_input_hook(app, &self.ctx, &mut input);
        let out = self.ctx.run(input, |ctx| eframe::App::update(app, ctx, &mut self.frame));
        for c in out.platform_output.commands {
            if let egui::OutputCommand::CopyText(t) = c {
                self.copied.push(t);
            }
        }
        out.shapes
    }

    /// The texts on screen and their places, those on top last.
    fn texts(&mut self, app: &mut App) -> Vec<(String, egui::Rect)> {
        fn collect(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Vec(all) => all.iter().for_each(|s| collect(s, clip, out)),
                egui::Shape::Text(t) => {
                    let place = t.visual_bounding_rect();
                    if clip.intersects(place) {
                        out.push((t.galley.text().to_string(), place));
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in self.draw(app, Vec::new(), egui::Modifiers::NONE) {
            collect(&s.shape, s.clip_rect, &mut out);
        }
        out
    }

    /// Clicks on a text of the screen, the one on top if there are several.
    fn click_text(&mut self, app: &mut App, text: &str) {
        let at = self.texts(app).iter().rev().find(|(t, _)| t == text).map(|(_, r)| r.center());
        self.click(app, at.unwrap_or_else(|| panic!("no text \u{201c}{text}\u{201d} on screen")));
    }

    fn idle(&mut self, app: &mut App, n: usize) {
        for _ in 0..n {
            self.step(app, Vec::new());
        }
    }

    /// Draws frames until no keystroke waits any more and the last ones have had their effect.
    fn settle(&mut self, app: &mut App) {
        let waiting = (0..300).take_while(|_| {
            self.idle(app, 1);
            !app.ui.late_events.is_empty()
        });
        assert!(waiting.count() < 300, "keystrokes wait for ever");
        self.idle(app, 3);
    }

    /// Lets `seconds` pass (separate double-clicks are not taken for triple clicks).
    fn wait(&mut self, app: &mut App, seconds: f64) {
        self.time += seconds;
        self.idle(app, 1);
    }

    fn button(&mut self, app: &mut App, pressed: bool) {
        let pos = self.pointer;
        self.step(
            app,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }

    fn move_to(&mut self, app: &mut App, pos: egui::Pos2) {
        self.pointer = pos;
        self.step(app, vec![egui::Event::PointerMoved(pos)]);
    }

    fn click(&mut self, app: &mut App, at: egui::Pos2) {
        self.move_to(app, at);
        self.button(app, true);
        self.button(app, false);
        self.idle(app, 1);
    }

    fn double_click(&mut self, app: &mut App, at: egui::Pos2) {
        self.move_to(app, at);
        for _ in 0..2 {
            self.button(app, true);
            self.button(app, false);
        }
        self.idle(app, 2);
    }

    fn drag(&mut self, app: &mut App, from: egui::Pos2, to: egui::Pos2) {
        self.move_to(app, from);
        self.button(app, true);
        for k in 1..=6 {
            self.move_to(app, from + (to - from) * (k as f32 / 6.0));
        }
        self.button(app, false);
        self.idle(app, 2);
    }

    fn key(&mut self, app: &mut App, key: egui::Key, modifiers: egui::Modifiers) {
        let ev = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.step_with(app, vec![ev(true)], modifiers);
        self.step_with(app, vec![ev(false)], modifiers);
    }

    fn type_text(&mut self, app: &mut App, text: &str) {
        self.step(app, vec![egui::Event::Text(text.into())]);
    }

    /// Drag between two points of the page (points).
    fn drag_page(&mut self, app: &mut App, from: (f32, f32), to: (f32, f32)) {
        let (a, b) = (screen(app, from.0, from.1), screen(app, to.0, to.1));
        self.drag(app, a, b);
    }

    fn click_page(&mut self, app: &mut App, at: (f32, f32)) {
        let a = screen(app, at.0, at.1);
        self.click(app, a);
    }

    fn double_click_page(&mut self, app: &mut App, at: (f32, f32)) {
        let a = screen(app, at.0, at.1);
        self.double_click(app, a);
    }
}

/// Screen position of a point of the current graph or layout page (points).
fn screen(app: &App, x: f32, y: f32) -> egui::Pos2 {
    let (origin, zoom) = app.ui.graph.canvas.expect("canvas drawn");
    origin + egui::vec2(x, y) * zoom
}

/// Box of the items of a tag in the rendering of a sheet (points); the legend includes its
/// entries.
fn box_of(
    app: &App,
    id: variance_engine::core::SheetId,
    tag: variance_engine::render::Tag,
) -> egui::Rect {
    use variance_engine::render::{Prim, Tag};
    let dl = app.session.render(id).expect("rendered");
    let mut r: Option<egui::Rect> = None;
    for it in dl
        .items
        .iter()
        .filter(|i| i.tag == tag || (tag == Tag::Legend && matches!(i.tag, Tag::LegendEntry(_))))
    {
        let b = match &it.prim {
            Prim::Text { x, y, text, font, halign, valign, angle, .. } => {
                let (x0, y0, x1, y1) = variance_engine::render::metrics::text_bounds(
                    *x, *y, text, font, *halign, *valign, *angle,
                );
                egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
            }
            Prim::Rect { x, y, w, h, .. } | Prim::Image { x, y, w, h, .. } => {
                egui::Rect::from_min_size(egui::pos2(*x, *y), egui::vec2(*w, *h))
            }
            Prim::Circle { cx, cy, r, .. } => {
                egui::Rect::from_center_size(egui::pos2(*cx, *cy), egui::vec2(2.0 * r, 2.0 * r))
            }
            Prim::Line { points, .. } | Prim::Polygon { points, .. } => egui::Rect::from_points(
                &points.iter().map(|(x, y)| egui::pos2(*x, *y)).collect::<Vec<_>>(),
            ),
        };
        r = Some(r.map_or(b, |a| a.union(b)));
    }
    r.expect("tag drawn")
}

fn center_of(
    app: &App,
    id: variance_engine::core::SheetId,
    tag: variance_engine::render::Tag,
) -> (f32, f32) {
    let c = box_of(app, id, tag).center();
    (c.x, c.y)
}

/// Tests dragging legend/titles, in-place title editing, and resizing the plot area.
fn drag_graph_labels_and_resize_area(
    d: &mut Driver,
    app: &mut App,
    g: variance_engine::core::SheetId,
) {
    use variance_engine::render::Tag;
    let spec = |app: &App| app.session.project.sheet(g).unwrap().as_graph().unwrap().clone();
    let before = spec(app);
    assert!(before.legend.show && before.show_title);

    // Drag the legend 30 points right and 40 down (from the text of its first entry).
    let lb = box_of(app, g, Tag::Legend);
    let (lx, ly) = (lb.center().x, lb.top() + 4.0);
    d.drag_page(app, (lx, ly), (lx + 30.0, ly + 40.0));
    let after = spec(app);
    assert!(
        (after.legend.offset.0 - 30.0).abs() < 1.5 && (after.legend.offset.1 - 40.0).abs() < 1.5,
        "legend offset {:?}",
        after.legend.offset
    );
    app.cmd(Cmd::Undo);
    d.idle(app, 1);
    assert_eq!(spec(app).legend.offset, (0.0, 0.0));

    // Drag the title and an axis title.
    let (tx, ty) = center_of(app, g, Tag::Title);
    d.drag_page(app, (tx, ty), (tx - 20.0, ty + 10.0));
    let s = spec(app);
    assert!(
        (s.title_offset.0 + 20.0).abs() < 1.5 && (s.title_offset.1 - 10.0).abs() < 1.5,
        "title offset {:?}",
        s.title_offset
    );
    let (ax, ay) = center_of(app, g, Tag::AxisTitle(0));
    d.drag_page(app, (ax, ay), (ax + 15.0, ay));
    assert!((spec(app).x_axis.title_offset.0 - 15.0).abs() < 1.5);

    // Double-click the title, select everything and type a new one.
    let (tx, ty) = center_of(app, g, Tag::Title);
    d.double_click_page(app, (tx, ty));
    assert!(app.ui.graph.edit.is_some(), "the title is edited in place");
    d.key(app, egui::Key::A, egui::Modifiers::COMMAND);
    d.type_text(app, "Potency of the agonist");
    d.key(app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(app, 1);
    assert!(app.ui.graph.edit.is_none());
    assert_eq!(spec(app).title, "Potency of the agonist");

    // Click the plotting area, then drag its bottom-right handle: the graph grows.
    let w0 = spec(app).width;
    let h0 = spec(app).height;
    let area = box_of(app, g, Tag::PlotArea);
    d.click_page(app, (area.left() + area.width() * 0.3, area.top() + area.height() * 0.15));
    assert_eq!(app.ui.graph.selected, Some(Tag::PlotArea));
    d.drag_page(app, (area.right(), area.bottom()), (area.right() + 40.0, area.bottom() + 20.0));
    let s = spec(app);
    assert!((s.width - (w0 + 40.0)).abs() < 1.5, "width {} to {}", w0, s.width);
    assert!((s.height - (h0 + 20.0)).abs() < 1.5, "height {} to {}", h0, s.height);
}

/// Tests drawing/resizing/moving annotations, double-clicking axes, and deleting the legend.
fn draw_and_edit_graph_annotations(
    d: &mut Driver,
    app: &mut App,
    g: variance_engine::core::SheetId,
) {
    use variance_engine::core::graph::Annotation;
    use variance_engine::render::Tag;
    let spec = |app: &App| app.session.project.sheet(g).unwrap().as_graph().unwrap().clone();
    let n = spec(app).annotations.len();
    app.cmd(Cmd::AddRect);
    d.idle(app, 1);
    assert!(app.ui.graph.tool.is_some());
    let area = box_of(app, g, Tag::PlotArea);
    let at = |x: f32, y: f32| (area.left() + x, area.top() + y);
    d.drag_page(app, at(10.0, 10.0), at(70.0, 40.0));
    let s = spec(app);
    assert_eq!(s.annotations.len(), n + 1);
    match s.annotations.last().unwrap() {
        Annotation::Rect { x, y, w, h, .. } => {
            assert!((x - 10.0).abs() < 1.5 && (y - 10.0).abs() < 1.5, "{x} {y}");
            assert!((w - 60.0).abs() < 1.5 && (h - 30.0).abs() < 1.5, "{w} {h}");
        }
        other => panic!("{other:?}"),
    }
    assert!(app.ui.graph.tool.is_none(), "the tool is used once");
    assert_eq!(app.ui.graph.selected, Some(Tag::Annotation(n)));
    d.drag_page(app, at(70.0, 25.0), at(100.0, 25.0));
    match spec(app).annotations.last().unwrap() {
        Annotation::Rect { w, .. } => assert!((w - 90.0).abs() < 1.5, "{w}"),
        other => panic!("{other:?}"),
    }
    d.drag_page(app, at(40.0, 12.0), at(50.0, 22.0));
    match spec(app).annotations.last().unwrap() {
        Annotation::Rect { x, y, .. } => {
            assert!((x - 20.0).abs() < 1.5 && (y - 20.0).abs() < 1.5, "{x} {y}");
        }
        other => panic!("{other:?}"),
    }

    // Text tool: click, type, Enter.
    app.cmd(Cmd::AddText);
    d.idle(app, 1);
    d.click_page(app, at(20.0, 80.0));
    assert!(app.ui.graph.edit.is_some());
    d.type_text(app, "n = 3");
    d.key(app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(app, 1);
    let s = spec(app);
    assert_eq!(s.annotations.len(), n + 2);
    assert!(matches!(s.annotations.last(), Some(Annotation::Text { text, .. }) if text == "n = 3"));

    // Double-click on the X axis opens the Format Axes dialog.
    let xb = box_of(app, g, Tag::XAxis);
    d.double_click_page(app, (xb.center().x, xb.top() + 1.0));
    assert!(matches!(app.ui.dialog, Dialog::FormatAxes(_)), "Format Axes is open");
    app.ui.dialog = Dialog::None;
    d.idle(app, 1);

    // Delete key on the legend hides it.
    let lb = box_of(app, g, Tag::Legend);
    d.click_page(app, (lb.center().x, lb.top() + 4.0));
    assert_eq!(app.ui.graph.selected, Some(Tag::Legend));
    d.key(app, egui::Key::Delete, egui::Modifiers::NONE);
    d.idle(app, 1);
    assert!(!spec(app).legend.show);
}

#[test]
fn graphs_are_edited_with_the_mouse() {
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    // The dose-response graph: two data sets, a legend, a title, axis titles.
    let g = app.session.sheets(SheetKind::Graph)[0];
    app.cmd(Cmd::Goto(g));
    d.idle(&mut app, 3);
    drag_graph_labels_and_resize_area(&mut d, &mut app, g);
    draw_and_edit_graph_annotations(&mut d, &mut app, g);
}

/// Screen center of a table cell drawn at the last frame (row, editor column).
fn cell_center(r: usize, c: usize) -> egui::Pos2 {
    crate::views::table::CELL_RECTS
        .with(|m| m.borrow().get(&(r, c)).copied())
        .unwrap_or_else(|| panic!("cell ({r}, {c}) not drawn"))
        .center()
}

/// Tests spreadsheet-style keyboard navigation, typing, F2 editing, and Escape cancellation.
fn edit_table_with_keyboard(d: &mut Driver, app: &mut App, t: variance_engine::core::SheetId) {
    use egui::{Key, Modifiers};
    use variance_engine::core::table::GridCol;
    let value = |app: &App, ds: usize, r: usize| {
        app.session.project.table(t, None).unwrap().value(ds, 0, r)
    };
    let cols = |app: &App| {
        crate::views::table::visible_columns(app.session.project.table(t, None).unwrap(), false)
    };
    assert_eq!(cols(app)[1], GridCol::Y(0, 0));
    d.key(app, Key::ArrowRight, Modifiers::NONE);
    d.type_text(app, "12");
    d.idle(app, 1);
    d.key(app, Key::Tab, Modifiers::NONE);
    d.type_text(app, "3.5");
    d.idle(app, 1);
    d.key(app, Key::Enter, Modifiers::NONE);
    d.idle(app, 1);
    assert_eq!(value(app, 0, 0), Some(12.0));
    assert_eq!(value(app, 1, 0), Some(3.5));
    assert_eq!(app.ui.table.cursor, (1, 2));
    d.type_text(app, "7");
    d.idle(app, 1);
    d.key(app, Key::ArrowDown, Modifiers::NONE);
    d.idle(app, 1);
    assert_eq!(value(app, 1, 1), Some(7.0));
    assert_eq!(app.ui.table.cursor, (2, 2));
    d.key(app, Key::Tab, Modifiers::NONE);
    d.idle(app, 1);
    assert_eq!(app.ui.table.cursor, (2, 3));
    d.type_text(app, "9");
    d.idle(app, 1);
    d.key(app, Key::Enter, Modifiers::NONE);
    d.idle(app, 1);
    assert_eq!(value(app, 2, 2), Some(9.0), "typing after Tab reaches the grid");
    d.key(app, Key::Home, Modifiers::COMMAND);
    d.key(app, Key::ArrowRight, Modifiers::NONE);
    d.key(app, Key::F2, Modifiers::NONE);
    d.idle(app, 1);
    assert_eq!(app.ui.table.editing.as_deref(), Some("12"));
    assert!(!matches!(app.ui.dialog, Dialog::Rename(..)));
    d.type_text(app, "0");
    d.key(app, Key::Escape, Modifiers::NONE);
    d.idle(app, 1);
    assert!(app.ui.table.editing.is_none());
    assert_eq!(value(app, 0, 0), Some(12.0), "Escape keeps the old value");
}

/// Tests drag selection, right-click selection, header click, paste with hidden titles, and column removal.
fn edit_table_with_mouse_and_paste(
    d: &mut Driver,
    app: &mut App,
    t: variance_engine::core::SheetId,
) {
    use egui::{Key, Modifiers};
    let value = |app: &App, ds: usize, r: usize| {
        app.session.project.table(t, None).unwrap().value(ds, 0, r)
    };
    let cols = |app: &App| {
        crate::views::table::visible_columns(app.session.project.table(t, None).unwrap(), false)
    };
    let (a, b) = (cell_center(0, 1), cell_center(2, 2));
    d.drag(app, a, b);
    assert_eq!(app.ui.table.anchor, (0, 1));
    assert_eq!(app.ui.table.cursor, (2, 2));
    let c3 = cell_center(2, 3);
    d.move_to(app, c3);
    for pressed in [true, false] {
        d.step(
            app,
            vec![egui::Event::PointerButton {
                pos: c3,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    d.idle(app, 1);
    assert_eq!((app.ui.table.anchor, app.ui.table.cursor), ((2, 3), (2, 3)));
    app.cmd(Cmd::ClearCells);
    d.idle(app, 1);
    assert_eq!(value(app, 2, 2), None);
    assert_eq!(value(app, 0, 0), Some(12.0), "cells outside the clicked one are kept");
    assert_eq!(value(app, 1, 0), Some(3.5));
    let header = crate::views::table::COL_HEADERS.with(|m| m.borrow()[&2]).center();
    d.click(app, header);
    assert_eq!(app.ui.table.anchor.1, 2);
    assert_eq!(app.ui.table.cursor.1, 2);
    assert_eq!(app.ui.table.anchor.0, 0);

    app.ui.table.hide_row_titles = true;
    d.idle(app, 1);
    d.click(app, cell_center(5, 0));
    d.step(app, vec![egui::Event::Paste("41\t42".into())]);
    d.idle(app, 1);
    assert_eq!(value(app, 0, 5), Some(41.0));
    assert_eq!(value(app, 1, 5), Some(42.0));
    app.ui.table.hide_row_titles = false;
    d.idle(app, 1);

    let last = cols(app).len() - 1;
    d.click(app, cell_center(0, last));
    app.session
        .edit_table(t, "Remove data set", |tb| {
            tb.datasets.pop();
        })
        .unwrap();
    d.idle(app, 1);
    d.key(app, Key::F2, Modifiers::NONE);
    d.key(app, Key::Enter, Modifiers::NONE);
    d.idle(app, 2);
    assert!(app.ui.table.cursor.1 < cols(app).len());
}

#[test]
fn tables_are_edited_like_a_spreadsheet() {
    let (mut d, mut app) = Driver::new();
    let opts = NewTable { sample: None, ..NewTable::of(TableKind::Column) };
    let (t, _) = app.session.new_table("Data 1", &opts).unwrap();
    app.cmd(Cmd::Goto(t));
    d.idle(&mut app, 3);
    edit_table_with_keyboard(&mut d, &mut app, t);
    edit_table_with_mouse_and_paste(&mut d, &mut app, t);
}

/// Keystrokes as the desktop sends them, a character key coming with its text: `⏎` Enter,
/// `⇥` Tab, `⎋` Escape, `⌫` Backspace, `↑` `↓` `←` `→` arrows. Digits need Shift, as on a
/// French keyboard.
fn keystrokes(typed: &str) -> Vec<egui::Event> {
    typed
        .chars()
        .flat_map(|c| {
            let key = match c {
                '⏎' => Some(egui::Key::Enter),
                '⇥' => Some(egui::Key::Tab),
                '⎋' => Some(egui::Key::Escape),
                '⌫' => Some(egui::Key::Backspace),
                '↑' => Some(egui::Key::ArrowUp),
                '↓' => Some(egui::Key::ArrowDown),
                '←' => Some(egui::Key::ArrowLeft),
                '→' => Some(egui::Key::ArrowRight),
                _ => None,
            };
            if let Some(key) = key {
                return chord(key, egui::Modifiers::NONE);
            }
            let held =
                if c.is_ascii_digit() { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
            let mut events =
                egui::Key::from_name(&c.to_string()).map_or_else(Vec::new, |k| chord(k, held));
            events.push(egui::Event::Text(c.to_string()));
            events
        })
        .collect()
}

/// A key pressed with modifiers.
fn chord(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]
}

/// Modifiers held at the end of a frame: those of its last key.
fn held(events: &[egui::Event]) -> egui::Modifiers {
    let key = events.iter().rev().find_map(|e| match e {
        egui::Event::Key { modifiers, .. } => Some(*modifiers),
        _ => None,
    });
    key.unwrap_or_default()
}

/// Shows a new one-way table, the cursor on the first value of data set A.
fn show_empty_table(d: &mut Driver, app: &mut App) -> variance_engine::core::SheetId {
    let opts = NewTable { sample: None, with_graph: false, ..NewTable::of(TableKind::Column) };
    let (t, _) = app.session.new_table("Data 1", &opts).unwrap();
    app.cmd(Cmd::Goto(t));
    d.idle(app, 3);
    (app.ui.table.cursor, app.ui.table.anchor) = ((0, 1), (0, 1));
    t
}

/// The application on an empty one-way table.
fn table_to_fill() -> (Driver, App, variance_engine::core::SheetId) {
    let (mut d, mut app) = Driver::new();
    let t = show_empty_table(&mut d, &mut app);
    (d, app, t)
}

/// Texts of the first `rows` cells of a column of the grid.
fn column(app: &App, col: usize, rows: usize) -> Vec<String> {
    let id = app.session.current.expect("a sheet");
    let t = app.session.project.table(id, None).expect("a table");
    let col = crate::views::table::visible_columns(t, false)[col];
    (0..rows).map(|r| t.edit_text(col, r)).collect()
}

/// A slow frame brings several keystrokes at once: each value goes to its own cell.
#[test]
fn values_typed_within_one_frame_go_to_their_own_cells() {
    let burst = |typed: &str| {
        let (mut d, mut app, t) = table_to_fill();
        d.step(&mut app, keystrokes(typed));
        d.settle(&mut app);
        (d, app, t)
    };
    let (mut d, mut app, _) = burst("142⏎150⏎");
    assert_eq!(column(&app, 1, 4), ["142", "150", "", ""]);
    assert_eq!(app.ui.table.cursor, (2, 1));
    // One undo step per value, as when they are typed slowly.
    app.cmd(Cmd::Undo);
    d.idle(&mut app, 2);
    assert_eq!(column(&app, 1, 4), ["142", "", "", ""]);

    // Tab goes right, and no button takes the Enter that follows for a click.
    let (d, app, _) = burst("1⇥2 000⇥3⏎4");
    assert_eq!(column(&app, 1, 2), ["1", ""]);
    assert_eq!(column(&app, 2, 2), ["2000", ""]);
    assert_eq!(column(&app, 3, 2), ["3", ""]);
    assert_eq!(app.ui.table.editing.as_deref(), Some("4"), "the last value is still being typed");
    assert!(!egui::Popup::is_any_open(&d.ctx), "no menu opened");
}

#[test]
fn an_open_editor_only_takes_the_keystrokes_of_its_cell() {
    let (mut d, mut app, t) = table_to_fill();
    d.type_text(&mut app, "1");
    d.idle(&mut app, 2);
    assert_eq!(app.ui.table.editing.as_deref(), Some("1"));
    d.step(&mut app, keystrokes("42⏎150⏎7⇥8⏎"));
    d.settle(&mut app);
    assert_eq!(column(&app, 1, 4), ["142", "150", "7", ""]);
    assert_eq!(column(&app, 2, 4), ["", "", "8", ""]);
    // The keystrokes that come while the editor opens are not lost either.
    d.step(&mut app, keystrokes("9"));
    d.step(&mut app, keystrokes("5⇥"));
    d.step(&mut app, keystrokes("6⏎"));
    d.settle(&mut app);
    assert_eq!(column(&app, 2, 4), ["", "", "8", "95"]);
    assert_eq!(column(&app, 3, 4), ["", "", "", "6"]);
    // The editor of a column title does the same.
    let header = crate::views::table::COL_HEADERS.with(|m| m.borrow()[&1]).center();
    d.double_click(&mut app, header - egui::vec2(0.0, 17.0));
    assert!(app.ui.table.edit_header.is_some(), "the title is edited");
    app.ui.table.cursor = (4, 1);
    d.step(&mut app, keystrokes("Dose⏎8⏎"));
    d.settle(&mut app);
    let table = app.session.project.table(t, None).unwrap();
    assert!(table.datasets[0].title.ends_with("Dose"), "{}", table.datasets[0].title);
    assert_eq!(column(&app, 1, 5)[4], "8");
}

#[test]
fn row_titles_typed_within_one_frame_are_completed() {
    let (mut d, mut app, _) = table_to_fill();
    d.step(&mut app, keystrokes("←Placebo⏎pla⏎Drug⏎dr"));
    d.settle(&mut app);
    d.step(&mut app, keystrokes("⏎"));
    d.settle(&mut app);
    assert_eq!(column(&app, 0, 5), ["Placebo", "Placebo", "Drug", "Drug", ""]);
}

#[test]
fn a_locked_table_ignores_typing_within_one_frame() {
    let (mut d, mut app, t) = table_to_fill();
    app.session.project.sheet_mut(t).unwrap().frozen = true;
    d.step(&mut app, keystrokes("142⏎150⏎7"));
    d.settle(&mut app);
    assert_eq!(column(&app, 1, 4), ["", "", "", ""]);
    assert_eq!(app.ui.table.cursor, (2, 1), "the cursor still moves");
    assert!(app.ui.table.editing.is_none());
}

/// The rows below the window scroll into view while the values go on being typed.
#[test]
fn a_long_column_is_typed_without_a_pause() {
    let expected: Vec<String> = (1..=90).map(|k| (100 + k).to_string()).collect();
    let events = keystrokes(&(expected.join("⏎") + "⏎"));
    for per_frame in [1, 2, 5, events.len()] {
        let (mut d, mut app, _) = table_to_fill();
        for chunk in events.chunks(per_frame) {
            d.step_with(&mut app, chunk.to_vec(), held(chunk));
        }
        d.settle(&mut app);
        assert_eq!(column(&app, 1, 90), expected, "{per_frame} events per frame");
        assert_eq!(app.ui.table.cursor, (90, 1));
    }
}

/// The same keystrokes give the same table at any speed.
#[test]
fn a_table_does_not_depend_on_the_speed_of_typing() {
    use egui::{Key, Modifiers};
    let ctrl = Modifiers::COMMAND;
    let click = |r, c| {
        let pos = cell_center(r, c);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        vec![egui::Event::PointerMoved(pos), button(true), button(false)]
    };
    let (mut d, mut app, _) = table_to_fill();
    let cases: Vec<(&str, Vec<Vec<egui::Event>>)> = vec![
        ("Enter", vec![keystrokes("142⏎150⏎⏎7")]),
        (
            "Shift+Enter",
            vec![keystrokes("5⏎6"), chord(Key::Enter, Modifiers::SHIFT), keystrokes("7⏎")],
        ),
        ("Shift+Tab", vec![keystrokes("⇥5"), chord(Key::Tab, Modifiers::SHIFT), keystrokes("7⏎")]),
        ("Escape", vec![keystrokes("12⎋34⏎56⎋⏎")]),
        ("Arrows", vec![keystrokes("1↓2→3↑4←5⏎↓↓→6⏎")]),
        ("Backspace", vec![keystrokes("12⌫3⏎4⌫⏎5⏎")]),
        ("F2", vec![keystrokes("12⏎↑"), chord(Key::F2, Modifiers::NONE), keystrokes("3←4⏎5⏎")]),
        (
            "Delete",
            vec![keystrokes("1⏎2⏎3⏎↑↑"), chord(Key::Delete, Modifiers::NONE), keystrokes("↑9⏎")],
        ),
        (
            "Undo",
            vec![
                keystrokes("1⏎2⏎"),
                chord(Key::Z, ctrl),
                keystrokes("3⏎"),
                chord(Key::Z, ctrl),
                chord(Key::Y, ctrl),
            ],
        ),
        (
            "Home and End",
            vec![
                keystrokes("1⏎2⏎"),
                chord(Key::Home, ctrl),
                keystrokes("→3⏎"),
                chord(Key::End, ctrl),
                keystrokes("4⏎"),
            ],
        ),
        (
            "Paste",
            vec![
                keystrokes("1⏎"),
                vec![egui::Event::Paste("7\t8\n9\t10".into())],
                keystrokes("↓⏎x⏎"),
            ],
        ),
        ("Row titles", vec![keystrokes("←Placebo⏎pla⏎Dose⌫⏎do⏎x⏎")]),
        (
            "Click",
            vec![keystrokes("5"), click(3, 2), keystrokes("6⏎7"), click(0, 1), keystrokes("8⏎")],
        ),
        (
            "AltGr",
            vec![
                chord(Key::Num0, ctrl | Modifiers::ALT),
                vec![egui::Event::Text("@".into())],
                keystrokes("⏎1⏎"),
            ],
        ),
    ];
    for (name, parts) in cases {
        let events: Vec<egui::Event> = parts.concat();
        let mut replay = |per_frame: usize, pause: usize| {
            show_empty_table(&mut d, &mut app);
            for chunk in events.chunks(per_frame) {
                d.step_with(&mut app, chunk.to_vec(), held(chunk));
                d.idle(&mut app, pause);
            }
            d.settle(&mut app);
            let cells: Vec<Vec<String>> = (0..4).map(|c| column(&app, c, 7)).collect();
            (cells, app.ui.table.cursor, app.ui.table.anchor, app.ui.table.editing.clone())
        };
        let slow = replay(1, 4);
        for per_frame in [1, 2, 3, 5, events.len()] {
            assert_eq!(replay(per_frame, 0), slow, "{name}, {per_frame} events per frame");
        }
    }
}

#[test]
fn every_new_dialog_opens_on_every_graph() {
    use crate::format::axes::AxesTab;
    let (mut d, mut app) = Driver::new();
    app.ui.place_objects_directly = true;
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    for g in app.session.sheets(SheetKind::Graph) {
        app.cmd(Cmd::Goto(g));
        d.idle(&mut app, 1);
        for c in [
            Cmd::NewGraph,
            Cmd::ChangeGraphTypeDialog,
            Cmd::FormatGraph,
            Cmd::FormatAxes(Some(AxesTab::Frame)),
            Cmd::FormatAxes(Some(AxesTab::X)),
            Cmd::FormatAxes(Some(AxesTab::Y)),
            Cmd::FormatAxes(Some(AxesTab::Y2)),
            Cmd::FormatAxes(Some(AxesTab::Titles)),
        ] {
            app.cmd(c.clone());
            d.idle(&mut app, 2);
            assert!(!app.ui.dialog.is_none(), "{c:?} opens a dialog");
            app.ui.dialog = Dialog::None;
        }
        // An object of the graph and its Format Object dialog.
        app.cmd(Cmd::AddRect);
        d.idle(&mut app, 1);
        let n = app.session.project.sheet(g).unwrap().as_graph().unwrap().annotations.len();
        app.ui.graph.selected = Some(variance_engine::render::Tag::Annotation(n - 1));
        app.cmd(Cmd::FormatObject);
        d.idle(&mut app, 2);
        assert!(matches!(app.ui.dialog, Dialog::FormatObject(..)));
        app.ui.dialog = Dialog::None;
    }
    // The Start window, on every table type.
    app.cmd(Cmd::NewTableDialog);
    d.idle(&mut app, 2);
    assert!(matches!(app.ui.dialog, Dialog::Welcome(_)));
    // The Inspector can be hidden and shown again.
    let shown = app.ui.show_inspector;
    app.cmd(Cmd::ToggleInspector);
    d.idle(&mut app, 1);
    assert_eq!(app.ui.show_inspector, !shown);
}

#[test]
fn double_clicks_keep_working() {
    use variance_engine::render::Tag;
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    let g = app.session.sheets(SheetKind::Graph)[0];
    app.cmd(Cmd::Goto(g));
    d.idle(&mut app, 3);
    for round in 0..3 {
        // An axis: Format Axes, closed, then again.
        let xb = box_of(&app, g, Tag::XAxis);
        d.double_click_page(&mut app, (xb.center().x, xb.top() + 1.0));
        assert!(matches!(app.ui.dialog, Dialog::FormatAxes(_)), "round {round}: Format Axes");
        // Closed with its Cancel button, as a user does.
        d.idle(&mut app, 2);
        let cancel = LAST_CANCEL.with(std::cell::Cell::get).expect("cancel button drawn");
        d.wait(&mut app, 1.0);
        d.click(&mut app, cancel.center());
        d.idle(&mut app, 1);
        assert!(app.ui.dialog.is_none(), "round {round}: Cancel closes Format Axes");
        d.wait(&mut app, 1.0);
        // A data point: Format Graph.
        let pb = box_of(&app, g, Tag::DataSet(0));
        let dl = app.session.render(g).unwrap();
        // A point in the middle of the curve (the first one lies on the Y axis).
        let points: Vec<(f32, f32)> = dl
            .items
            .iter()
            .filter_map(|it| match (&it.prim, it.tag) {
                (variance_engine::render::Prim::Circle { cx, cy, .. }, Tag::DataSet(0)) => {
                    Some((*cx, *cy))
                }
                _ => None,
            })
            .collect();
        let point = points.get(points.len() / 2).copied().unwrap_or((pb.center().x, pb.center().y));
        d.double_click_page(&mut app, point);
        assert!(
            matches!(app.ui.dialog, Dialog::FormatGraph(_)),
            "round {round}: Format Graph, selected {:?}",
            app.ui.graph.selected
        );
        d.idle(&mut app, 2);
        let cancel = LAST_CANCEL.with(std::cell::Cell::get).expect("cancel button drawn");
        d.wait(&mut app, 1.0);
        d.click(&mut app, cancel.center());
        d.idle(&mut app, 1);
        assert!(app.ui.dialog.is_none(), "round {round}: Cancel closes Format Graph");
        d.wait(&mut app, 1.0);
        // The title: edited in place, validated, then again.
        let (tx, ty) = center_of(&app, g, Tag::Title);
        d.double_click_page(&mut app, (tx, ty));
        assert!(app.ui.graph.edit.is_some(), "round {round}: title edited");
        d.key(&mut app, egui::Key::Enter, egui::Modifiers::NONE);
        d.idle(&mut app, 2);
        assert!(app.ui.graph.edit.is_none());
        d.wait(&mut app, 1.0);
    }
    // A click, then at once a double-click elsewhere: still a double-click (egui alone
    // counted it as a triple click).
    let area = box_of(&app, g, Tag::PlotArea);
    d.click_page(&mut app, (area.center().x, area.top() + 4.0));
    let xb = box_of(&app, g, Tag::XAxis);
    d.double_click_page(&mut app, (xb.center().x, xb.top() + 1.0));
    assert!(matches!(app.ui.dialog, Dialog::FormatAxes(_)), "double-click right after a click");
}

/// Edit › Copy, Cut, Select All act on the selected text of the notes even though opening
/// the menu takes the keyboard focus away from them; a click on a constant gives the menu
/// back to the constants.
#[test]
fn edit_menu_acts_on_the_selected_text_of_the_notes() {
    use crate::views::info::notes_id;
    use egui::text::{CCursor, CCursorRange};
    let (mut d, mut app) = Driver::new();
    let id = app.session.new_info().expect("info");
    app.session.edit_info_once(id, "Notes", |i| i.notes = "Hello world".into()).unwrap();
    app.cmd(Cmd::Goto(id));
    d.idle(&mut app, 3);
    let notes = |app: &App| app.session.project.sheet(id).unwrap().as_info().unwrap().notes.clone();
    // The user selects "world" in the notes…
    let tid = notes_id(id);
    let mut state = egui::TextEdit::load_state(&d.ctx, tid).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(6), CCursor::new(11))));
    state.store(&d.ctx, tid);
    d.ctx.memory_mut(|m| m.request_focus(tid));
    d.idle(&mut app, 2);
    assert!(app.ui.info.notes_active);
    // …then opens the Edit menu, which takes the focus away from them.
    d.ctx.memory_mut(|m| m.surrender_focus(tid));
    app.cmd(Cmd::Copy);
    d.idle(&mut app, 2);
    assert_eq!(d.copied.last().map(String::as_str), Some("world"));
    assert_eq!(notes(&app), "Hello world", "copying leaves the notes alone");
    d.ctx.memory_mut(|m| m.surrender_focus(tid));
    app.cmd(Cmd::Cut);
    d.idle(&mut app, 2);
    assert_eq!(notes(&app), "Hello ");
    d.ctx.memory_mut(|m| m.surrender_focus(tid));
    app.cmd(Cmd::SelectAll);
    d.idle(&mut app, 2);
    app.cmd(Cmd::Cut);
    d.idle(&mut app, 2);
    assert_eq!(notes(&app), "");
    assert_eq!(d.copied.last().map(String::as_str), Some("Hello "));
    // A click on a constant (which takes the focus away from the notes): Select All
    // selects the constants again.
    d.ctx.memory_mut(|m| m.surrender_focus(tid));
    app.ui.info.notes_active = false;
    app.cmd(Cmd::SelectAll);
    d.idle(&mut app, 2);
    let n = app.session.project.sheet(id).unwrap().as_info().unwrap().constants.len();
    assert_eq!(app.ui.info.selected.len(), n);
}

/// The icon of the window is a valid picture (the executable embeds the same drawing).
#[test]
fn the_window_icon_is_readable() {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/variance.png"))
        .expect("PNG icon");
    assert_eq!((icon.width, icon.height), (256, 256));
    assert_eq!(icon.rgba.len(), 256 * 256 * 4);
}

/// Format Graph lists the fitted curves after the data sets: a double-click on a curve opens
/// it, and every page of the dialog draws for data sets and curves.
#[test]
fn format_graph_shows_fitted_curves_and_every_option() {
    use crate::format::graph::GraphTab;
    use crate::views::graph::FormatFocus;
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.ui.dialog = Dialog::None;
    let g = app
        .session
        .project
        .sheets
        .iter()
        .find(|s| s.as_graph().is_some_and(|g| !g.curves.is_empty()))
        .map(|s| s.id)
        .expect("a graph with a fitted curve");
    app.cmd(Cmd::Goto(g));
    d.idle(&mut app, 3);
    assert_eq!(
        FormatFocus::of(variance_engine::render::Tag::Curve(0)),
        Some(FormatFocus::Curve(0))
    );
    app.cmd(Cmd::FormatGraphAt(FormatFocus::Curve(0)));
    d.idle(&mut app, 3);
    let Dialog::FormatGraph(st) = &mut app.ui.dialog else { panic!("Format Graph is open") };
    assert_eq!(st.curve, Some(0));
    // Every page: the curve, each data set with every option on, the other tabs.
    st.spec.curves[0].line.show = false;
    d.idle(&mut app, 2);
    let Dialog::FormatGraph(st) = &mut app.ui.dialog else { panic!("still open") };
    st.curve = None;
    st.current = 0;
    let f = &mut st.spec.datasets[0].format;
    f.droplines.show = true;
    f.area.show = true;
    f.line.gap_at_symbols = true;
    d.idle(&mut app, 2);
    for tab in [GraphTab::DataSets, GraphTab::Settings] {
        let Dialog::FormatGraph(st) = &mut app.ui.dialog else { panic!("still open") };
        st.tab = tab;
        d.idle(&mut app, 2);
    }
    assert!(matches!(app.ui.dialog, Dialog::FormatGraph(_)));
}

/// Whether a text is on screen (the titles of the sections are in capitals).
fn shows(texts: &[(String, egui::Rect)], label: &str) -> bool {
    let title = label.to_uppercase();
    texts.iter().any(|(t, _)| t == label || *t == title)
}

/// The first graph of the project of one of these types.
fn graph_of(
    app: &App,
    kind: variance_engine::core::graph::GraphKind,
) -> variance_engine::core::SheetId {
    let is = |s: &variance_engine::core::Sheet| s.as_graph().is_some_and(|g| g.kind == kind);
    app.session.project.sheets.iter().find(|s| is(s)).map(|s| s.id).expect("a graph of this type")
}

/// The points of a bubble plot are its variables: a double-click on one of them offers those,
/// and not the symbols, error bars and lines of data sets that it does not draw.
#[test]
fn a_bubble_plot_is_formatted_by_its_variables() {
    use variance_engine::core::graph::GraphKind;
    use variance_engine::render::{Prim, Tag};
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.ui.dialog = Dialog::None;
    let g = graph_of(&app, GraphKind::Bubble);
    app.cmd(Cmd::Goto(g));
    d.idle(&mut app, 3);
    let page = app.session.render(g).expect("rendered");
    let bubble = page.items.iter().find_map(|i| match (&i.prim, i.tag) {
        (Prim::Circle { cx, cy, .. }, Tag::DataSet(_)) => Some((*cx, *cy)),
        _ => None,
    });
    d.double_click_page(&mut app, bubble.expect("a bubble"));
    assert!(matches!(app.ui.dialog, Dialog::FormatGraph(_)));
    let texts = d.texts(&mut app);
    for label in ["Bubble plot", "X axis:", "Y axis:", "Size:", "Convex hulls", "Palette:"] {
        assert!(shows(&texts, label), "{label}");
    }
    for label in [
        "Symbols",
        "Error bars",
        "Connecting line or curve",
        "Area fill",
        "Global",
        "Plotted Data Sets",
        "Annotations",
    ] {
        assert!(!shows(&texts, label), "{label} does nothing on a bubble plot");
    }
    // Another variable on the X axis brings its name; OK writes both in the graph.
    d.click_text(&mut app, "C: Height");
    d.click_text(&mut app, "A: Age");
    d.click_text(&mut app, "OK");
    assert!(app.ui.dialog.is_none());
    let spec = app.session.project.sheet(g).unwrap().as_graph().unwrap();
    assert_eq!((spec.bubble.x, spec.x_axis.title.as_str()), (0, "Age"));
}

/// Format Graph and Format Axes on every type of graph: every page draws, and the pages and
/// the sections that would change nothing are not there.
#[test]
fn the_format_dialogs_follow_the_type_of_graph() {
    use crate::format::axes::AxesTab;
    use crate::format::graph::{GraphTab, own::has_own_settings};
    use variance_engine::core::graph::{GraphKind, Setting};
    let (mut d, mut app) = Driver::new();
    let mut seen: Vec<GraphKind> = Vec::new();
    for table in TableKind::ALL {
        let opts = NewTable { sample: Some(0), ..NewTable::of(table) };
        let (_, g) = app.session.new_table(table.label(), &opts).expect("table");
        let g = g.expect("graph");
        app.cmd(Cmd::Goto(g));
        for &kind in GraphKind::for_table(table) {
            if seen.contains(&kind) {
                continue;
            }
            seen.push(kind);
            app.session.edit_graph(g, "Type", |s| s.set_kind(kind)).expect("type");
            let spec = app.session.project.sheet(g).unwrap().as_graph().unwrap().clone();
            app.cmd(Cmd::FormatGraph);
            d.idle(&mut app, 2);
            let mut palettes = 0;
            for tab in [
                GraphTab::Appearance,
                GraphTab::DataSets,
                GraphTab::Settings,
                GraphTab::Annotations,
            ] {
                let Dialog::FormatGraph(st) = &mut app.ui.dialog else { panic!("{kind:?}: open") };
                st.tab = tab;
                d.idle(&mut app, 1);
                let texts = d.texts(&mut app);
                let sets = spec.uses(Setting::DataSets);
                assert_eq!(shows(&texts, "Plotted Data Sets"), sets, "{kind:?}: data sets");
                let labels = spec.uses(Setting::BarLabels);
                assert_eq!(shows(&texts, "Annotations"), labels, "{kind:?}: annotations");
                let Dialog::FormatGraph(st) = &app.ui.dialog else { panic!("{kind:?}: open") };
                // A tab that this graph does not have shows the first one instead.
                palettes += usize::from(st.tab == tab && shows(&texts, "Palette:"));
                if st.tab != GraphTab::Appearance {
                    continue;
                }
                let own = has_own_settings(kind);
                assert_eq!(shows(&texts, "Global"), !own, "{kind:?}: list of data sets");
                let symbols = !own && spec.uses(Setting::SymbolSize);
                assert_eq!(shows(&texts, "Symbols"), symbols, "{kind:?}: symbols");
                assert!(!shows(&texts, "Error bars") || spec.uses(Setting::ErrorBars), "{kind:?}");
            }
            assert_eq!(palettes, 1, "{kind:?}: one place for the palette");
            app.cmd(Cmd::FormatAxes(Some(AxesTab::Y2)));
            d.idle(&mut app, 2);
            let texts = d.texts(&mut app);
            assert_eq!(shows(&texts, "Frame and Crossing"), kind.has_axes(), "{kind:?}: frame");
            let second = spec.uses(Setting::SecondYAxis);
            assert_eq!(shows(&texts, "Second Y axis"), second, "{kind:?}: second axis");
            app.ui.dialog = Dialog::None;
        }
    }
    assert_eq!(seen.len(), 48);
}

/// A graph without axes has no Format Axes to open: a double-click anywhere on it opens its
/// own settings.
#[test]
fn double_clicks_on_a_pie_open_its_settings() {
    use variance_engine::render::Tag;
    let (mut d, mut app) = Driver::new();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::PartsOfWhole) };
    let (_, g) = app.session.new_table("Parts", &opts).expect("table");
    let g = g.expect("graph");
    app.cmd(Cmd::Goto(g));
    d.idle(&mut app, 3);
    let area = box_of(&app, g, Tag::PlotArea);
    for at in [area.left_top() + egui::vec2(2.0, 2.0), area.center() + egui::vec2(20.0, 10.0)] {
        d.double_click_page(&mut app, (at.x, at.y));
        assert!(matches!(app.ui.dialog, Dialog::FormatGraph(_)), "at {at:?}");
        let texts = d.texts(&mut app);
        assert!(shows(&texts, "Start angle:") && !shows(&texts, "Symbols"));
        d.click_text(&mut app, "Cancel");
        assert!(app.ui.dialog.is_none());
        d.wait(&mut app, 1.0);
    }
}

/// Change Graph Type: a click on a tab shows its graph types (the tab was put back on the
/// tab of the chosen type at once), and every family of graphs is offered.
#[test]
fn graph_type_tabs_answer_clicks_and_every_family_is_offered() {
    use crate::dialogs::tabs;
    use variance_engine::core::graph::GraphKind;
    let (mut d, mut app) = Driver::new();
    let (_, g) = app.session.new_table("Data 1", &NewTable::of(TableKind::Column)).unwrap();
    app.cmd(Cmd::Goto(g.expect("graph")));
    d.idle(&mut app, 3);
    app.cmd(Cmd::ChangeGraphTypeDialog);
    d.idle(&mut app, 3);
    let rects = GRAPH_TABS.with(|t| t.borrow().clone());
    assert!(rects.len() >= 3, "tabs of the column graphs: {rects:?}");
    for (i, r) in rects.iter().enumerate().rev() {
        d.click(&mut app, r.center());
        d.idle(&mut app, 2);
        let Dialog::NewGraph(st) = &app.ui.dialog else { panic!("the dialog stays open") };
        assert_eq!(st.tab, i, "a click on tab {i} shows it");
        assert!(tabs(st.family)[i].1.contains(&st.kind), "a type of tab {i} is chosen");
    }
    // Every family, whatever the table.
    assert_eq!(GraphKind::all_families().len(), TableKind::ALL.len());
    for table in TableKind::ALL {
        for &f in GraphKind::all_families() {
            for &k in GraphKind::for_table(f) {
                assert!(GraphKind::for_table(k.family_of(table)).contains(&k));
            }
        }
    }
}

/// A column of a table follows the mouse when it is widened or narrowed by its edge, and
/// keeps its width while values are typed.
#[test]
fn table_columns_resize_with_the_mouse() {
    let (mut d, mut app) = Driver::new();
    let (t, _) = app
        .session
        .new_table(
            "Data 1",
            &NewTable { with_graph: false, sample: Some(0), ..NewTable::of(TableKind::Column) },
        )
        .unwrap();
    app.cmd(Cmd::Goto(t));
    d.idle(&mut app, 4);
    let width = |c: usize| crate::views::table::COL_HEADERS.with(|m| m.borrow()[&c].width());
    let edge = |c: usize| crate::views::table::COL_HEADERS.with(|m| m.borrow()[&c].right_center());
    let w0 = width(2);
    // A quick drag: the pointer jumps 30 points in one frame.
    let quick = |d: &mut Driver, app: &mut App, from: egui::Pos2, to: egui::Pos2| {
        d.move_to(app, from);
        d.button(app, true);
        d.move_to(app, from + (to - from) * 0.1);
        d.move_to(app, to);
        d.idle(app, 1);
        d.button(app, false);
        d.idle(app, 2);
    };
    // Narrower by 30 points, then wider by 50 points.
    quick(&mut d, &mut app, edge(2), edge(2) - egui::vec2(30.0, 0.0));
    assert!((width(2) - (w0 - 30.0)).abs() < 3.0, "narrowed: {w0} → {}", width(2));
    let w1 = width(2);
    quick(&mut d, &mut app, edge(2), edge(2) + egui::vec2(50.0, 0.0));
    assert!((width(2) - (w1 + 50.0)).abs() < 3.0, "widened: {w1} → {}", width(2));
    let w2 = width(2);
    // A long value typed in another column leaves this width alone.
    let cell = cell_center(0, 1);
    d.click(&mut app, cell);
    d.type_text(&mut app, "123456789.123456");
    d.key(&mut app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(&mut app, 3);
    assert!((width(2) - w2).abs() < 1.0, "kept: {w2} → {}", width(2));
}

/// The column of row titles stays narrow while there is none; a title typed is completed
/// from the titles already written (View preferences).
#[test]
fn row_titles_are_narrow_until_used_and_autocompleted() {
    let (mut d, mut app) = Driver::new();
    let (t, _) = app
        .session
        .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .unwrap();
    app.cmd(Cmd::Goto(t));
    d.idle(&mut app, 4);
    let width = || crate::views::table::COL_HEADERS.with(|m| m.borrow()[&0].width());
    assert!(width() < 50.0, "no title: narrow column ({})", width());
    app.session.edit_table(t, "Title", |tb| tb.row_titles[0] = "Placebo".into()).unwrap();
    d.idle(&mut app, 3);
    assert!(width() >= 70.0, "titles: wider column ({})", width());
    // "pla" in the next row becomes "Placebo".
    d.click(&mut app, cell_center(1, 0));
    d.type_text(&mut app, "pla");
    d.idle(&mut app, 1);
    d.key(&mut app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(&mut app, 2);
    let titles = app.session.project.table(t, None).unwrap().row_titles.clone();
    assert_eq!(titles[1], "Placebo");
}

/// Print and Print to PDF open the Print dialog (what to print, printer or PDF file).
#[test]
fn print_opens_its_dialog() {
    use crate::dialogs::{PrintState, PrintWhat};
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.ui.dialog = Dialog::None;
    app.cmd(Cmd::PrintToPdf);
    d.idle(&mut app, 2);
    assert!(matches!(app.ui.dialog, Dialog::Print(PrintState { pdf: true, .. })));
    app.ui.dialog = Dialog::None;
    app.cmd(Cmd::PrintLinkedSheets);
    d.idle(&mut app, 2);
    assert!(matches!(
        app.ui.dialog,
        Dialog::Print(PrintState { what: PrintWhat::LinkedSheets, pdf: false })
    ));
}

/// Ctrl+click selects several sheets in the navigator: they are highlighted and deleted
/// together.
#[test]
fn several_sheets_are_selected_with_ctrl_click() {
    use variance_engine::core::style::Highlight;
    let (mut d, mut app) = Driver::new();
    let mk = |app: &mut App, n: &str| {
        app.session
            .new_table(n, &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
            .unwrap()
            .0
    };
    let (a, b, c) = (mk(&mut app, "A"), mk(&mut app, "B"), mk(&mut app, "C"));
    app.cmd(Cmd::Goto(a));
    d.idle(&mut app, 3);
    let row = |id| crate::navigator::NAV_ROWS.with(|m| m.borrow()[&id].center());
    // Ctrl+click on C.
    let at = row(c);
    d.move_to(&mut app, at);
    for pressed in [true, false] {
        d.step_with(
            &mut app,
            vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::COMMAND,
            }],
            egui::Modifiers::COMMAND,
        );
    }
    d.idle(&mut app, 2);
    assert_eq!(app.selected_sheets(), vec![a, c]);
    app.cmd(Cmd::Highlight(Highlight::Yellow));
    d.idle(&mut app, 2);
    let hl = |id| app.session.project.sheet(id).unwrap().highlight;
    assert_eq!((hl(a), hl(b), hl(c)), (Highlight::Yellow, Highlight::None, Highlight::Yellow));
    app.cmd(Cmd::DeleteSheet);
    d.idle(&mut app, 2);
    let Dialog::Confirm(st) = &app.ui.dialog else { panic!("confirmation") };
    assert_eq!(st.on_yes, vec![Cmd::DeleteSheetsNow(vec![a, c])]);
}

#[test]
fn new_tables_start_from_the_default_format_of_their_type() {
    use crate::dialogs::{WelcomeState, YChoice};
    use variance_engine::core::prefs::TableDefault;
    use variance_engine::core::table::{DateUnit, XFormat, YFormat};
    let format = |kind, x_format, y_format, replicates, date_unit| TableDefault {
        kind,
        x_format,
        y_format,
        replicates,
        date_unit,
    };
    let mut prefs = Preferences::default();
    let mut st = WelcomeState::default();
    st.apply_default(&prefs);
    assert_eq!((st.x_format, st.y_choice), (XFormat::Numbers, YChoice::Single));
    let xy =
        format(TableKind::XY, XFormat::NumbersWithError, YFormat::Replicates, 3, DateUnit::Days);
    prefs.set_table_default(TableKind::XY, Some(xy));
    let grouped =
        format(TableKind::Grouped, XFormat::Numbers, YFormat::MeanSemN, 1, DateUnit::Days);
    prefs.set_table_default(TableKind::Grouped, Some(grouped));
    let survival = format(
        TableKind::Survival,
        XFormat::StartEndDates,
        YFormat::Replicates,
        1,
        DateUnit::Months,
    );
    prefs.set_table_default(TableKind::Survival, Some(survival));
    st.apply_default(&prefs);
    assert_eq!(st.x_format, XFormat::NumbersWithError);
    assert_eq!(st.table_format(), (YFormat::Replicates, 3));
    st.kind = TableKind::Grouped;
    st.apply_default(&prefs);
    assert_eq!(st.table_format(), (YFormat::MeanSemN, 1));
    st.kind = TableKind::Survival;
    st.apply_default(&prefs);
    assert!(st.survival_dates);
    assert_eq!(st.time_unit, "months");
    // A format saved for another type is ignored; the original format comes back.
    prefs.set_table_default(TableKind::Column, Some(xy));
    assert!(prefs.table_default(TableKind::Column).is_none());
    prefs.set_table_default(TableKind::XY, None);
    assert!(prefs.table_default(TableKind::XY).is_none());
    assert_eq!(prefs.table_defaults.len(), 2);
}

#[test]
fn a_very_short_window_does_not_panic() {
    // The navigator shares the height between the sections and the family of the sheet.
    let ctx = egui::Context::default();
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.dialog = Dialog::None;
    app.session.load_demo().expect("demo");
    let ids: Vec<_> = app.session.project.sheets.iter().map(|s| s.id).collect();
    for id in ids {
        app.cmd(Cmd::Goto(id));
        for h in [420.0, 240.0, 120.0] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, h),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| eframe::App::update(&mut app, ctx, &mut frame));
        }
    }
}

#[test]
fn quick_format_menus_draw_and_moving_a_data_set_keeps_its_color() {
    use crate::format::quick::{TextTarget, axis_menu, dataset_menu, swap_datasets, text_menu};
    let ctx = egui::Context::default();
    let mut app = App::new(&ctx, Preferences::default(), None);
    app.ui.dialog = Dialog::None;
    app.session.load_demo().expect("demo");
    for g in app.session.project.sheets_of(SheetKind::Graph) {
        let spec = app.session.project.sheet(g).and_then(|s| s.as_graph()).cloned().expect("graph");
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if let Some(last) = spec.datasets.len().checked_sub(1) {
                    dataset_menu(ui, &mut app, g, 0, &spec);
                    dataset_menu(ui, &mut app, g, last, &spec);
                }
                axis_menu(ui, &mut app, g, 0, &spec, !spec.kind.is_categorical());
                axis_menu(ui, &mut app, g, 1, &spec, true);
                for t in [
                    TextTarget::Title,
                    TextTarget::AxisTitle(0),
                    TextTarget::AxisTitle(2),
                    TextTarget::Legend,
                ] {
                    text_menu(ui, &mut app, g, &spec, t);
                }
            });
        });
    }
    // Send Back / Bring Forward: each data set keeps its (automatic) color.
    let g = app.session.project.sheets_of(SheetKind::Graph)[0];
    let mut spec = app.session.project.sheet(g).and_then(|s| s.as_graph()).cloned().expect("graph");
    let scheme = variance_engine::core::style::find_scheme(&[], &spec.color_scheme);
    let (first, second) = (spec.datasets[0].dataset, spec.datasets[1].dataset);
    swap_datasets(&mut spec, &scheme, 0, 1);
    assert_eq!((spec.datasets[0].dataset, spec.datasets[1].dataset), (second, first));
    assert_eq!(spec.datasets[0].format.color, Some(scheme.color(1)));
    assert_eq!(spec.datasets[1].format.color, Some(scheme.color(0)));
    swap_datasets(&mut spec, &scheme, 1, 99);
    assert_eq!(spec.datasets[1].dataset, first);
}

#[test]
fn check_in_r_opens_dialog_for_all_demo_sheets_and_handles_errors() {
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    let results = app.session.sheets(SheetKind::Results);
    assert!(!results.is_empty(), "demo has results sheets");
    for &id in &results {
        assert!(
            app.session.r_export_check(id).is_ok(),
            "every demo results sheet should be covered by Check in R (failed on {id:?})"
        );
    }
    let first = results[0];
    app.cmd(Cmd::Goto(first));
    d.idle(&mut app, 2);
    app.cmd(Cmd::CheckInR);
    d.idle(&mut app, 3);
    assert!(matches!(app.ui.dialog, Dialog::CheckInR(_)), "Check in R dialog should open");

    app.ui.dialog = Dialog::None;
    if let Some(sh) = app.session.project.sheet_mut(first)
        && let Some(r) = sh.as_results_mut()
    {
        r.analysis = "unknown_analysis".into();
    }
    app.cmd(Cmd::CheckInR);
    d.idle(&mut app, 2);
    assert!(
        matches!(&app.ui.dialog, Dialog::Message(title, msg) if title == "Check in R" && msg.contains("Unknown analysis")),
        "unknown analysis should explain why Check in R cannot export it"
    );
}

#[test]
fn prism_import_opens_summary_without_auto_graphs_and_switches_xy_to_grouped() {
    let (mut d, mut app) = Driver::new();
    let dir = std::env::temp_dir().join(format!("variance_ui_prism_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pzfx = dir.join("study.pzfx");
    std::fs::write(
        &pzfx,
        r#"<?xml version="1.0"?>
<GraphPadPrismFile PrismXMLVersion="5.00">
<Info ID="Info0"><Title>Lab notes</Title><Notes>Plate 4</Notes><Constant><Name>Lot</Name><Value>B2</Value></Constant></Info>
<Table ID="Table0" XFormat="numbers" YFormat="replicates" Replicates="2" TableType="XY">
<Title>Assay</Title>
<RowTitlesColumn><Subcolumn><d>Row A</d><d>Row B</d></Subcolumn></RowTitlesColumn>
<XColumn Subcolumns="1"><Title>X</Title><Subcolumn><d/><d/></Subcolumn></XColumn>
<YColumn Subcolumns="2"><Title>Ctrl</Title>
  <Subcolumn><d>10,5</d><d>20</d></Subcolumn>
  <Subcolumn><d>11,5</d><d Excluded="1">22</d></Subcolumn>
</YColumn>
</Table>
<Table ID="Table1" XFormat="none" YFormat="replicates" Replicates="1" TableType="OneWay">
<Title>Groups</Title>
<YColumn Subcolumns="1"><Title>Control</Title><Subcolumn><d>4</d><d>5</d><d>6</d></Subcolumn></YColumn>
<YColumn Subcolumns="1"><Title>Treated</Title><Subcolumn><d>8</d><d>9</d><d>10</d></Subcolumn></YColumn>
</Table>
</GraphPadPrismFile>"#,
    )
    .unwrap();

    app.cmd(Cmd::OpenPath(pzfx.clone()));
    d.idle(&mut app, 3);

    // Clear summary dialog appears, no graphs are auto-generated, and the first data table is active.
    assert!(app.session.sheets(SheetKind::Graph).is_empty());
    assert_eq!(app.session.sheets(SheetKind::Info).len(), 1);
    let tables = app.session.sheets(SheetKind::Data);
    assert_eq!(tables.len(), 2);
    let table_id = tables[0];
    assert_eq!(app.session.current, Some(table_id));
    let Dialog::ImportSummary(st) = &app.ui.dialog else {
        panic!("expected Prism import summary dialog");
    };
    assert_eq!(st.title, "Prism import");
    assert_eq!(st.tables, tables);
    assert!(st.message.contains("Imported 2 Prism data tables and 1 info sheet"));
    assert!(st.message.contains("remain in the source file"));

    // Transition guide chapter targeted by the link exists in both languages.
    for lang in [crate::guide::Lang::Fr, crate::guide::Lang::En] {
        let g = crate::guide::GuideState::at(lang, "07-prism-transition");
        assert_eq!(crate::guide::chapters()[g.chapter].file, "07-prism-transition");
    }

    // Batch graph selector starts unchecked, flags XY with empty X, and suggests sensible styles.
    app.cmd(Cmd::BatchGraphsDialog);
    d.idle(&mut app, 2);
    let Dialog::BatchGraphs(bg) = &app.ui.dialog else {
        panic!("expected Create Graphs dialog");
    };
    assert_eq!(bg.rows.len(), 2);
    assert!(bg.rows.iter().all(|r| !r.selected));
    assert_eq!(bg.rows[0].switch_to_kind, Some(TableKind::Grouped));
    assert_eq!(bg.rows[1].switch_to_kind, None);
    assert_eq!(bg.rows[1].recommended_kind, variance_engine::core::graph::GraphKind::ColumnScatter);
    app.ui.dialog = Dialog::None;

    // Creating a graph while converting XY (empty X) to Two factors keeps replicates, row titles and exclusions.
    let created = app
        .session
        .new_graphs(&[variance_engine::BatchGraphItem {
            table: table_id,
            kind: variance_engine::core::graph::GraphKind::GroupedScatterBars,
            convert_table_to: Some(TableKind::Grouped),
        }])
        .unwrap();
    assert_eq!(created.len(), 1);
    let tb = app.session.project.sheet(table_id).unwrap().as_table().unwrap();
    assert_eq!(tb.kind, TableKind::Grouped);
    assert_eq!(tb.replicates, 2);
    assert_eq!(tb.row_titles, ["Row A", "Row B"]);
    assert_eq!(tb.value(0, 0, 0), Some(10.5));
    assert_eq!(tb.value(0, 1, 0), Some(11.5));
    assert_eq!(tb.value(0, 1, 1), None);
    assert_eq!(tb.cell(variance_engine::core::table::GridCol::Y(0, 1), 1).raw_num(), Some(22.0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ctrl_wheel_zooms_graph_canvas() {
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    let graph = app.session.sheets(SheetKind::Graph)[0];
    app.cmd(Cmd::Goto(graph));
    d.idle(&mut app, 3);

    let (origin, initial_zoom) = app.ui.graph.canvas.expect("graph canvas geometry");
    let pos = origin + egui::vec2(60.0, 60.0);
    d.step(&mut app, vec![egui::Event::PointerMoved(pos)]);

    // Ctrl + wheel up zooms in.
    d.step(
        &mut app,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, 2.0),
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    d.idle(&mut app, 4);
    let zoomed_in = app.ui.zoom;
    assert!(zoomed_in > initial_zoom * 1.05, "expected zoom in: {initial_zoom} -> {zoomed_in}");

    // Ctrl + wheel down zooms out.
    d.step(
        &mut app,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -4.0),
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    d.idle(&mut app, 4);
    assert!(app.ui.zoom < zoomed_in * 0.95, "expected zoom out: {zoomed_in} -> {}", app.ui.zoom);

    // Ctrl + wheel is ignored while a modal dialog is open.
    app.ui.dialog = Dialog::About;
    d.idle(&mut app, 2);
    let frozen = app.ui.zoom;
    d.step(
        &mut app,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, 2.0),
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    d.idle(&mut app, 4);
    assert!((app.ui.zoom - frozen).abs() < f32::EPSILON);
}

#[test]
fn selective_sheet_import_and_file_drop_work_cleanly() {
    let (mut d, mut app) = Driver::new();
    let dir = std::env::temp_dir().join(format!("variance_ui_drop_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pzfx = dir.join("multi.pzfx");
    std::fs::write(
        &pzfx,
        r#"<?xml version="1.0"?>
<GraphPadPrismFile PrismXMLVersion="5.00">
<Info ID="Info0"><Title>Notes</Title><Notes>Batch 7</Notes></Info>
<Table ID="Table0" XFormat="none" YFormat="replicates" Replicates="1" TableType="OneWay">
<Title>First</Title>
<YColumn Subcolumns="1"><Title>A</Title><Subcolumn><d>1</d><d>2</d></Subcolumn></YColumn>
</Table>
<Table ID="Table1" XFormat="none" YFormat="replicates" Replicates="1" TableType="OneWay">
<Title>Second</Title>
<YColumn Subcolumns="1"><Title>B</Title><Subcolumn><d>3</d><d>4</d></Subcolumn></YColumn>
</Table>
</GraphPadPrismFile>"#,
    )
    .unwrap();

    // Start with one existing table, then selectively import only "Second" from multi.pzfx.
    app.ui.dialog = Dialog::None;
    app.session
        .new_table("Keep", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .unwrap();
    app.session.dirty = false;

    app.import_sheets_from_path(&pzfx);
    d.idle(&mut app, 2);
    let Dialog::ImportSheets(mut st) = std::mem::take(&mut app.ui.dialog) else {
        panic!("expected ImportSheets chooser for multi-sheet Prism file");
    };
    assert_eq!(st.rows.len(), 3);
    for row in &mut st.rows {
        row.selected = row.name == "Second";
    }
    let selected = st.selected_ids();
    assert_eq!(selected.len(), 1);
    app.ui.dialog = Dialog::ImportSheets(st);
    d.idle(&mut app, 1);

    let Dialog::ImportSheets(st) = std::mem::take(&mut app.ui.dialog) else {
        panic!("ImportSheets should stay open");
    };
    let opened = variance_engine::io::project::open_with_report(&pzfx).unwrap();
    let created = app.session.merge_selected(&opened.project, &st.selected_ids()).unwrap();
    assert_eq!(created.len(), 1);
    let names: Vec<String> = app
        .session
        .sheets(SheetKind::Data)
        .into_iter()
        .map(|id| app.session.project.sheet(id).unwrap().name.clone())
        .collect();
    assert_eq!(names, ["Keep", "Second"]);

    // Dropping multi.pzfx opens it cleanly (once dirty is cleared) and shows ImportSummary.
    app.session.dirty = false;
    app.handle_dropped_file(pzfx.clone());
    d.idle(&mut app, 3);
    assert!(matches!(app.ui.dialog, Dialog::ImportSummary(_)));
    assert_eq!(app.session.sheets(SheetKind::Data).len(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn command_palette_and_updates_dialog_work() {
    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    app.ui.dialog = Dialog::None;
    d.idle(&mut app, 2);

    // Open Command Palette via Ctrl+K, filter to "About Variance", press Enter.
    d.key(&mut app, egui::Key::K, egui::Modifiers::COMMAND);
    d.idle(&mut app, 2);
    let Dialog::CommandPalette(mut st) = std::mem::take(&mut app.ui.dialog) else {
        panic!("Ctrl+K should open the Command Palette");
    };
    st.query = "About Variance".into();
    app.ui.dialog = Dialog::CommandPalette(st);
    d.idle(&mut app, 1);
    d.key(&mut app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(&mut app, 2);
    assert!(matches!(app.ui.dialog, Dialog::About), "Enter should execute the matched command");

    // Opt-in Check for Updates dialog opens cleanly and resolves offline in tests.
    app.cmd(Cmd::CheckUpdates);
    d.idle(&mut app, 3);
    assert!(matches!(app.ui.dialog, Dialog::Updates(_)));

    // Check in Python dialog opens cleanly for every demo results sheet.
    app.ui.dialog = Dialog::None;
    for rs in app.session.sheets(SheetKind::Results) {
        app.cmd(Cmd::Goto(rs));
        d.idle(&mut app, 1);
        app.cmd(Cmd::CheckInPython);
        d.idle(&mut app, 2);
        assert!(
            matches!(app.ui.dialog, Dialog::CheckInPython(_)),
            "Check in Python should open for demo sheet {:?}",
            app.session.project.sheet(rs).map(|s| &s.name)
        );
        app.ui.dialog = Dialog::None;
    }
}

#[test]
fn french_interface_switches_live_and_renders_cleanly() {
    use variance_engine::core::prefs::Language;

    let (mut d, mut app) = Driver::new();
    app.session.load_demo().expect("demo");
    app.session.dirty = false;
    app.ui.dialog = Dialog::None;

    // Switch live to French and verify the thread-local locale state updates immediately.
    app.cmd(Cmd::SetLanguage(Language::French));
    d.idle(&mut app, 2);
    assert!(crate::i18n::is_french());
    assert!(!app.session.prefs.guide_english);
    assert_eq!(crate::i18n::tr("File"), "Fichier");
    assert_eq!(crate::i18n::section_name(SheetKind::Layout), "Planches");
    // The menus name the keys as they are on a French keyboard.
    let shortcut = crate::menus::widgets::platform_shortcut;
    if cfg!(target_os = "macos") {
        assert_eq!(shortcut("Ctrl+Shift+S"), "⌘⇧S");
    } else {
        assert_eq!(shortcut("Ctrl+Shift+S"), "Ctrl+Maj+S");
        assert_eq!(shortcut("Ctrl+PgDn"), "Ctrl+Page suiv.");
    }

    // Drive every major view and dialog in French (Start, Preferences, Palette, Results, Graph, Layout, Inspector).
    app.ui.show_inspector = true;
    for kind in [SheetKind::Data, SheetKind::Results, SheetKind::Graph, SheetKind::Layout] {
        if let Some(&id) = app.session.sheets(kind).first() {
            app.cmd(Cmd::Goto(id));
            d.idle(&mut app, 2);
        }
    }
    for cmd in [
        Cmd::NewTableDialog,
        Cmd::Preferences,
        Cmd::CommandPalette,
        Cmd::CheckUpdates,
        Cmd::CheckInPython,
    ] {
        app.cmd(cmd);
        d.idle(&mut app, 2);
    }

    // Command Palette matches French queries in French mode and can switch back to English live.
    app.cmd(Cmd::CommandPalette);
    d.idle(&mut app, 1);
    let Dialog::CommandPalette(mut st) = std::mem::take(&mut app.ui.dialog) else {
        panic!("expected CommandPalette");
    };
    st.query = "Switch Language to English".into();
    app.ui.dialog = Dialog::CommandPalette(st);
    d.idle(&mut app, 1);
    d.key(&mut app, egui::Key::Enter, egui::Modifiers::NONE);
    d.idle(&mut app, 2);
    assert!(!crate::i18n::is_french());
    assert_eq!(app.session.prefs.language, Language::English);
}

#[test]
fn the_questions_of_which_test_lead_to_results() {
    let (mut d, mut app) = Driver::new();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (groups, _) = app.session.new_table("Groups", &opts).expect("table");
    let (curves, _) = app.session.new_table("Curves", &NewTable::of(TableKind::XY)).expect("table");
    app.session.current = Some(curves);
    d.idle(&mut app, 2);

    // From the menu, one click per question.
    d.click_text(&mut app, "Analysis");
    d.click_text(&mut app, "Which Test?");
    assert!(matches!(app.ui.dialog, Dialog::WhichTest));
    for answer in [
        "Compare groups",
        "Three groups or moments, or more",
        "Different subjects",
        "Scores, ranks, or extreme values",
    ] {
        d.click_text(&mut app, answer);
        // The window takes the size of its new page.
        d.idle(&mut app, 2);
    }
    let texts = d.texts(&mut app);
    assert!(shows(&texts, "Kruskal-Wallis test") && shows(&texts, "Create This Table…"));

    // The XY table does not suit; the link shows the one that does.
    assert!(shows(&texts, "\u{201c}Curves\u{201d} is a table of another type: XY."));
    d.click_text(&mut app, "Groups");
    assert_eq!(app.session.current, Some(groups));

    // The other choice, then back to the first one.
    for name in ["Jonckheere-Terpstra test", "Kruskal-Wallis test"] {
        d.idle(&mut app, 2);
        d.click_text(&mut app, name);
    }
    d.idle(&mut app, 2);

    // The settings open filled in, and the analysis runs as it is.
    d.click_text(&mut app, "Open the Analysis");
    let Dialog::Params(params) = &app.ui.dialog else { panic!("the settings are not open") };
    assert_eq!(params.params.str("nonparam", ""), "kruskal");
    d.click_text(&mut app, "OK");
    assert!(matches!(app.ui.dialog, Dialog::None));
    let results = app.session.sheets(SheetKind::Results);
    assert_eq!(results.len(), 1);
    assert!(shows(&d.texts(&mut app), "Kruskal-Wallis test"));

    // The answers are still there when the window opens again.
    app.cmd(Cmd::WhichTest);
    d.idle(&mut app, 5);
    assert!(shows(&d.texts(&mut app), "Different subjects"));
    d.click_text(&mut app, "Start Over");
    d.idle(&mut app, 2);
    assert!(shows(&d.texts(&mut app), "What do you want to do?"));
    d.click_text(&mut app, "Close");
    assert!(matches!(app.ui.dialog, Dialog::None));
}
