//! Unit tests for [`Session`].

use super::*;
use variance_core::graph::{GraphKind, GraphSpec};
use variance_core::params::ParamSet;
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_core::{Sheet, SheetId, SheetKind};

fn shown(s: &Session, g: SheetId) -> Vec<usize> {
    s.project.sheet(g).unwrap().as_graph().unwrap().datasets.iter().map(|d| d.dataset).collect()
}

fn main_rows(s: &Session, r: SheetId) -> Vec<variance_core::results::ResultRow> {
    s.project.sheet(r).unwrap().as_results().unwrap().book.clone().unwrap().tabs[0].rows.clone()
}

#[test]
fn a_duplicated_family_keeps_highlights_notes_and_attachments() {
    use variance_core::style::Highlight;
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), with_graph: false, ..NewTable::of(TableKind::Column) };
    let (t, _) = s.new_table("Data 1", &opts).unwrap();
    if let Some(sh) = s.project.sheet_mut(t) {
        sh.highlight = Highlight::Yellow;
        sh.notes.push(variance_core::sheet::FloatingNote {
            text: "check row 3".into(),
            color: Highlight::Yellow,
            x: 10.0,
            y: 10.0,
            minimized: false,
        });
    }
    s.project.attachments.push(variance_core::project::Attachment {
        sheet: t,
        name: "note.wav".into(),
        data: vec![1u8, 2, 3].into(),
    });
    let created = s.duplicate_family(t, "Copy of ", false).unwrap();
    let copy = s.project.sheet(created[0]).unwrap();
    assert_eq!(copy.highlight, Highlight::Yellow);
    assert_eq!(copy.notes.len(), 1);
    assert_eq!(s.project.attachments.iter().filter(|a| a.sheet == created[0]).count(), 1);
}

#[test]
fn a_second_analysis_of_the_same_data_is_numbered() {
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (t, _) = s.new_table("Data 1", &opts).unwrap();
    let a = s.add_analysis("ttest", t, None, &[0, 1], &ParamSet::new()).unwrap();
    let b = s.add_analysis("ttest", t, None, &[0, 1], &ParamSet::new()).unwrap();
    let name = |id| s.project.sheet(id).unwrap().name.clone();
    assert!(name(a).starts_with("Data 1 – "), "{}", name(a));
    assert!(name(b).starts_with("Data 1 – ") && name(b).ends_with(" 2"), "{}", name(b));
}

#[test]
fn the_elbow_graph_puts_the_silhouette_on_the_right_axis() {
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::MultipleVariables) };
    let (t, _) = s.new_table("Clinical", &opts).unwrap();
    let r = s.add_analysis("kmeans", t, None, &[0, 1, 2], &ParamSet::new()).unwrap();
    let graph = s
        .project
        .sheets
        .iter()
        .filter_map(|sh| sh.as_graph().map(|g| (sh.id, g)))
        .find(|(_, g)| g.source == r)
        .map(|(_, g)| g.clone())
        .expect("graph of the elbow table");
    let sides: Vec<_> = graph.datasets.iter().map(|d| d.format.axis).collect();
    assert_eq!(
        sides,
        vec![variance_core::graph::YAxisSide::Left, variance_core::graph::YAxisSide::Right]
    );
}

#[test]
fn equations_are_saved_in_the_project() {
    let mut s = Session::default();
    s.save_equation("Logistic", "Y = Top/(1 + exp(-K*(X - X0)))").unwrap();
    s.save_equation("logistic", "Y = Top/(1 + exp(-K*X))").unwrap();
    assert_eq!(s.project.equations.len(), 1);
    assert_eq!(s.project.equations[0].source, "Y = Top/(1 + exp(-K*X))");
    assert!(s.save_equation("", "Y = A*X").is_err());
    assert!(s.save_equation("Broken", "Y = (A*X").is_err());
    let library = variance_analysis::equations::LIBRARY[0].name;
    assert!(s.save_equation(library, "Y = A*X").is_err());
    assert!(s.undo());
    assert_eq!(s.project.equations[0].source, "Y = Top/(1 + exp(-K*(X - X0)))");
}

#[test]
fn analyses_and_graphs_are_repeated_on_another_table() {
    let mut s = Session::default();
    s.load_demo().unwrap();
    let dose = s
        .project
        .sheets
        .iter()
        .find(|x| x.name == "Dose-response" && x.kind() == SheetKind::Data)
        .map(|x| x.id)
        .unwrap();
    let opts = NewTable { sample: Some(0), with_graph: false, ..NewTable::of(TableKind::XY) };
    let (target, _) = s.new_table("Second experiment", &opts).unwrap();
    let groups = s.examples_for(target);
    let examples = groups.iter().find(|(r, _)| *r == dose).map(|g| g.1.clone()).unwrap();
    let fit = *examples
        .iter()
        .find(|&&id| s.project.sheet(id).is_some_and(|x| x.kind() == SheetKind::Results))
        .unwrap();
    let graph = *examples
        .iter()
        .find(|&&id| s.project.sheet(id).is_some_and(|x| x.kind() == SheetKind::Graph))
        .unwrap();
    // Analyses of other table types are not offered (one-way ANOVA of a column table).
    assert!(groups.iter().flat_map(|g| &g.1).all(|&id| {
        s.project.sheet(id).and_then(Sheet::as_results).is_none_or(|r| r.analysis != "anova1")
    }));
    let before = s.project.sheets.len();
    let (created, errors) = s.analyze_like(target, &[graph, fit], "New ").unwrap();
    assert!(errors.is_empty(), "{errors:?}");
    let results = created
        .iter()
        .copied()
        .find(|&id| s.project.sheet(id).is_some_and(|x| x.kind() == SheetKind::Results))
        .unwrap();
    let rs = s.project.sheet(results).and_then(Sheet::as_results).unwrap();
    assert_eq!(rs.input, target);
    assert!(rs.error.is_none(), "{:?}", rs.error);
    let new_graph = created
        .iter()
        .copied()
        .find(|&id| s.project.sheet(id).is_some_and(|x| x.kind() == SheetKind::Graph))
        .unwrap();
    let g = s.project.sheet(new_graph).unwrap();
    assert!(g.name.starts_with("New "));
    let spec = g.as_graph().unwrap();
    assert_eq!(spec.source, target);
    // The fitted curves of the repeated analysis are drawn on the new graph.
    assert!(spec.curves.iter().any(|c| c.results == results));
    // One undo step removes everything.
    assert!(s.undo());
    assert_eq!(s.project.sheets.len(), before);
}

#[test]
fn saved_equations_are_renamed_edited_and_deleted() {
    use variance_core::ParamValue;
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), with_graph: false, ..NewTable::of(TableKind::XY) };
    let (t, _) = s.new_table("Data", &opts).unwrap();
    s.save_equation("My line", "Y = Intercept + Slope*X").unwrap();
    let params = ParamSet::new().with("equation", ParamValue::Text("My line".into()));
    let r = s.add_analysis("nonlin", t, None, &[], &params).unwrap();
    assert_eq!(s.equation_users("my LINE"), vec![r]);
    // Renamed, with a rule for Slope: the analysis follows the new name.
    let mut eq = s.project.equations[0].clone();
    eq.name = "Rising line".into();
    eq.initial_rules =
        vec![("slope".into(), "YRANGE/XRANGE".into()), ("Intercept".into(), " ".into())];
    s.put_equation(Some("My line"), &eq).unwrap();
    let rs = s.project.sheet(r).and_then(Sheet::as_results).unwrap();
    assert_eq!(rs.params.str("equation", ""), "Rising line");
    assert!(rs.error.is_none(), "{:?}", rs.error);
    assert_eq!(
        s.project.equations[0].initial_rules,
        vec![("Slope".to_string(), "YRANGE/XRANGE".to_string())]
    );
    // Saving the same text again keeps the rules.
    s.save_equation("rising line", "Y = Intercept + Slope*X").unwrap();
    assert_eq!(s.project.equations[0].initial_rules.len(), 1);
    // A rule naming an unknown variable, a name already used.
    let mut bad = s.project.equations[0].clone();
    bad.initial_rules = vec![("Slope".into(), "1/XWIDTH".into())];
    assert!(s.put_equation(Some("Rising line"), &bad).is_err());
    s.save_equation("Other", "Y = A*X").unwrap();
    let mut dup = s.project.equations[1].clone();
    dup.name = "RISING LINE".into();
    assert!(s.put_equation(Some("Other"), &dup).is_err());
    // An equation in use is not deleted.
    assert!(s.delete_equation("Rising line").is_err());
    s.delete_equation("other").unwrap();
    assert_eq!(s.project.equations.len(), 1);
    // Undo (saving the same equation again changed nothing): the equation and the
    // analysis get their former name back.
    for _ in 0..3 {
        assert!(s.undo());
    }
    assert_eq!(s.project.equations[0].name, "My line");
    let rs = s.project.sheet(r).and_then(Sheet::as_results).unwrap();
    assert_eq!(rs.params.str("equation", ""), "My line");
}

#[test]
fn graphs_and_analyses_follow_inserted_and_deleted_data_sets() {
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (t, g) = s.new_table("Groups", &opts).unwrap();
    let g = g.unwrap();
    assert_eq!(shown(&s, g), vec![0, 1, 2]);
    // A t test of B and C only.
    let r = s.add_analysis("ttest", t, None, &[1, 2], &ParamSet::new()).unwrap();
    let before = main_rows(&s, r);
    // Insert a data set before A: the analysis still compares the same columns, the
    // graph shows the new (empty) column at its place.
    s.insert_datasets(t, 0, 1).unwrap();
    let rs = s.project.sheet(r).unwrap().as_results().unwrap().clone();
    assert_eq!(rs.datasets, vec![2, 3]);
    assert_eq!(main_rows(&s, r), before, "same data, same results");
    assert_eq!(shown(&s, g), vec![0, 1, 2, 3]);
    // Undo puts everything back in one step.
    assert!(s.undo());
    assert_eq!(s.project.sheet(r).unwrap().as_results().unwrap().datasets, vec![1, 2]);
    assert_eq!(shown(&s, g), vec![0, 1, 2]);
    // Delete A: the graph drops it, the analysis keeps comparing the same columns.
    s.delete_datasets(t, 0, 1).unwrap();
    assert_eq!(s.project.sheet(r).unwrap().as_results().unwrap().datasets, vec![0, 1]);
    assert_eq!(main_rows(&s, r), before);
    assert_eq!(shown(&s, g), vec![0, 1]);
    // A table keeps one data set.
    assert!(s.delete_datasets(t, 0, 2).is_err());
    // A data set added at the end appears on the graph that shows them all.
    s.edit_table(t, "Add data set", |tb| tb.push_dataset("New")).unwrap();
    assert_eq!(shown(&s, g), vec![0, 1, 2]);
    // …but not on a graph from which the user removed data sets.
    s.edit_graph(g, "Remove", |gs| {
        gs.datasets.remove(0);
    })
    .unwrap();
    s.edit_table(t, "Add data set", |tb| tb.push_dataset("Other")).unwrap();
    assert_eq!(shown(&s, g), vec![1, 2]);
}

#[test]
fn the_lines_of_an_analysis_go_on_the_graph_of_its_output() {
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (t, _) = s.new_table("Groups", &opts).unwrap();
    let r = s.add_analysis("bland_altman", t, None, &[0, 1], &ParamSet::new()).unwrap();
    // The Bland-Altman plot: a graph of the output table, with the bias and the limits.
    let g = s
        .project
        .sheets
        .iter()
        .find(|sh| sh.as_graph().is_some_and(|gs| gs.source == r))
        .map(|sh| sh.id)
        .expect("graph of the Bland-Altman plot");
    let spec = s.project.sheet(g).unwrap().as_graph().unwrap();
    assert_eq!(spec.curves.len(), 3);
    assert!(spec.curves.iter().all(|c| c.results == r));
}

#[test]
fn deleting_the_data_keeps_the_last_results() {
    let mut s = Session::default();
    let opts = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (t, _) = s.new_table("Groups", &opts).unwrap();
    let r = s.add_analysis("anova1", t, None, &[], &ParamSet::new()).unwrap();
    let rows = main_rows(&s, r);
    s.delete_sheets(&[t]).unwrap();
    let rs = s.project.sheet(r).unwrap().as_results().unwrap().clone();
    assert!(rs.orphaned);
    let book = rs.book.expect("results kept");
    assert_eq!(book.tabs[0].rows, rows);
    assert!(book.warnings.iter().any(|w| w.contains("no longer updated")));
}

#[test]
fn changing_the_y_format_converts_the_values() {
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 3, 1, 2);
    for (s, v) in [20.0, 22.0, 24.0].iter().enumerate() {
        t.set_number(GridCol::Y(0, s), 0, *v);
    }
    assert!(!t.set_y_format(YFormat::MeanSdN));
    assert_eq!(t.value(0, 0, 0), Some(22.0));
    assert!((t.value(0, 1, 0).unwrap() - 2.0).abs() < 1e-12);
    assert_eq!(t.value(0, 2, 0), Some(3.0));
    // SD and N give the SEM.
    t.set_y_format(YFormat::MeanSemN);
    assert!((t.value(0, 1, 0).unwrap() - 2.0 / 3f64.sqrt()).abs() < 1e-12);
    // Back to replicates: the means stay, the errors are reported lost.
    assert!(t.set_y_format(YFormat::Replicates));
    assert_eq!(t.value(0, 0, 0), Some(22.0));
}

/// Every analysis, on every sample table it accepts, gives a project that is saved and
/// opened again (undefined statistics included).
#[test]
fn every_analysis_result_survives_save_and_open() {
    let mut runs = 0;
    for def in variance_analysis::registry() {
        if matches!(def.id, "pstack" | "monte_carlo") {
            continue;
        }
        // One project per analysis (a project holds at most 100 data tables).
        let mut s = Session::default();
        let kinds: Vec<TableKind> =
            if def.tables.is_empty() { TableKind::ALL.to_vec() } else { def.tables.to_vec() };
        for kind in kinds {
            for sample in 0..2 {
                let opts =
                    NewTable { sample: Some(sample), with_graph: false, ..NewTable::of(kind) };
                let Ok((t, _)) = s.new_table(&format!("{} {}", def.id, sample), &opts) else {
                    continue;
                };
                if s.add_analysis(def.id, t, None, &[], &ParamSet::new()).is_ok() {
                    runs += 1;
                }
            }
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        variance_io::project::write_project(&s.project, &mut bytes, false).expect("saved");
        bytes.set_position(0);
        let back = variance_io::project::read_project(bytes)
            .unwrap_or_else(|e| panic!("{}: the saved project does not open: {e}", def.id));
        assert_eq!(back.sheets.len(), s.project.sheets.len(), "{}", def.id);
    }
    assert!(runs > 100, "only {runs} analyses ran");
}

#[test]
fn table_analysis_graph_undo_cycle() {
    let mut s = Session::default();
    let (t, g) = s
        .new_table("Data 1", &NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) })
        .unwrap();
    assert!(g.is_some());
    let r = s.add_analysis("anova1", t, None, &[], &ParamSet::new()).unwrap();
    let book = s.project.sheet(r).unwrap().as_results().unwrap().book.clone().unwrap();
    assert!(!book.tabs.is_empty());
    // Editing data recalculates the analysis.
    let before = book.tabs[1].rows.clone();
    s.set_cell(t, GridCol::Y(0, 0), 0, "1000").unwrap();
    let after = s.project.sheet(r).unwrap().as_results().unwrap().book.clone().unwrap().tabs[1]
        .rows
        .clone();
    assert_ne!(before, after);
    assert!(s.undo());
    let undone = s.project.sheet(r).unwrap().as_results().unwrap().book.clone().unwrap().tabs[1]
        .rows
        .clone();
    assert_eq!(before, undone);
    assert!(s.redo());
    // Duplicate family re-links copies.
    let copies = s.duplicate_family(t, "Copy of ", false).unwrap();
    assert!(copies.len() >= 3);
    let copied_results = copies
        .iter()
        .find(|id| s.project.sheet(**id).unwrap().kind() == SheetKind::Results)
        .unwrap();
    let input = s.project.sheet(*copied_results).unwrap().as_results().unwrap().input;
    assert!(copies.contains(&input));
}

#[test]
fn nonlin_adds_curves_to_graph() {
    let mut s = Session::default();
    let (t, g) =
        s.new_table("Dose", &NewTable { sample: Some(0), ..NewTable::of(TableKind::XY) }).unwrap();
    s.add_analysis("nonlin", t, None, &[], &ParamSet::new()).unwrap();
    let spec = s.project.sheet(g.unwrap()).unwrap().as_graph().unwrap();
    assert!(!spec.curves.is_empty());
    assert!(s.render(g.unwrap()).unwrap().items.len() > 10);
}

#[test]
fn typing_in_a_format_field_is_one_undo_step() {
    let mut s = Session::default();
    let (_, g) = s
        .new_table("Data 1", &NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) })
        .unwrap();
    let g = g.unwrap();
    let original = s.project.sheet(g).unwrap().as_graph().unwrap().title.clone();
    for title in ["M", "My", "My graph"] {
        s.edit_graph_live(g, "Format graph", |spec| spec.title = title.into()).unwrap();
    }
    s.edit_graph(g, "Graph type", |spec| spec.set_kind(GraphKind::ColumnBar)).unwrap();
    assert!(s.undo()); // graph type
    assert_eq!(s.project.sheet(g).unwrap().as_graph().unwrap().title, "My graph");
    assert!(s.undo()); // the whole title
    assert_eq!(s.project.sheet(g).unwrap().as_graph().unwrap().title, original);
    // After an undo, a new edit starts a new step.
    s.edit_graph_live(g, "Format graph", |spec| spec.title = "A".into()).unwrap();
    assert!(s.undo());
    assert_eq!(s.project.sheet(g).unwrap().as_graph().unwrap().title, original);
    // Discrete actions are never merged, however quick: two moves, two steps.
    for dx in [5.0, 7.0] {
        s.edit_graph(g, "Move object", |spec| spec.legend.offset.0 += dx).unwrap();
    }
    assert!(s.undo());
    assert_eq!(s.project.sheet(g).unwrap().as_graph().unwrap().legend.offset.0, 5.0);
}

#[test]
fn monte_carlo_estimates_the_power_of_a_t_test() {
    use variance_core::ParamValue::{Number, Text};
    let mut s = Session::default();
    let (t, _) = s
        .new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .unwrap();
    // Two groups of 10, means 10 and 12, SD 2: effect size 1, power ≈ 0.56 at α = 0.05.
    let sim_params = ParamSet::new()
        .with("datasets", Number(2.0))
        .with("n", Number(10.0))
        .with("means", Text("10, 12".into()))
        .with("sd", Number(2.0));
    let sim = s.add_analysis("sim_column", t, None, &[], &sim_params).unwrap();
    s.add_analysis("ttest", sim, Some(0), &[], &ParamSet::new()).unwrap();
    let mc_params = ParamSet::new()
        .with("simulations", Number(400.0))
        .with("seed", Number(42.0))
        .with("values", Text("P value".into()));
    let mc = s.add_analysis("monte_carlo", sim, Some(0), &[], &mc_params).unwrap();
    let r = s.project.sheet(mc).unwrap().as_results().unwrap();
    assert_eq!(r.error, None);
    let book = r.book.as_ref().unwrap();
    let hits = book.tabs.iter().find(|t| t.name == "Criterion").unwrap();
    let power = hits.find("Proportion meeting the criterion").unwrap().cells[0].as_f64().unwrap();
    assert!((0.45..0.67).contains(&power), "power {power}");
    let values = &book.outputs[0].table;
    assert_eq!(values.used_rows(), 400);
    // The P value of the t test and that of the normality of its residuals.
    assert!(values.datasets.iter().any(|d| d.title.starts_with("P value [")));
    // Changing the repeated analysis recomputes the Monte Carlo analysis: a one-tailed
    // test is more powerful.
    let tt = s
        .project
        .sheets
        .iter()
        .find(|sh| sh.as_results().is_some_and(|r| r.analysis == "ttest"))
        .map(|sh| sh.id)
        .unwrap();
    s.set_params(tt, ParamSet::new().with("tail", Text("greater".into())), None).unwrap();
    let book = s.project.sheet(mc).unwrap().as_results().unwrap().book.as_ref().unwrap();
    let hits = book.tabs.iter().find(|t| t.name == "Criterion").unwrap();
    let one_tailed =
        hits.find("Proportion meeting the criterion").unwrap().cells[0].as_f64().unwrap();
    assert!(one_tailed > power, "{one_tailed} vs {power}");
    // Without an analysis of the simulated data there is nothing to repeat.
    let (t2, _) = s
        .new_table("Data 2", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .unwrap();
    let sim2 = s.add_analysis("sim_column", t2, None, &[], &ParamSet::new()).unwrap();
    let mc2 = s.add_analysis("monte_carlo", sim2, Some(0), &[], &ParamSet::new()).unwrap();
    let err = s.project.sheet(mc2).unwrap().as_results().unwrap().error.clone().unwrap();
    assert!(err.contains("analyse the simulated data first"), "{err}");
}

#[test]
fn automatic_scripts_run_only_for_their_trigger() {
    use variance_core::project::ProjectScript;
    let mut s = Session::default();
    assert!(!s.has_automatic_scripts());
    s.new_table("Data 1", &NewTable { with_graph: false, ..NewTable::of(TableKind::Column) })
        .unwrap();
    s.project.scripts = vec![
        ProjectScript {
            name: "On open".into(),
            source: "GoTo D 1\nSetSheetTitle \"Opened\"\n".into(),
            run_on_open: true,
            run_on_close: false,
        },
        ProjectScript {
            name: "Manual".into(),
            source: "GoTo D 1\nSetSheetTitle \"Manual\"\n".into(),
            ..Default::default()
        },
    ];
    assert!(s.has_automatic_scripts());
    assert!(s.run_automatic_scripts(ScriptTrigger::Close).is_empty());
    let log = s.run_automatic_scripts(ScriptTrigger::Open);
    assert!(log.iter().any(|l| l.starts_with("On open")), "{log:?}");
    assert_eq!(s.project.sheets[0].name, "Opened");
}

#[test]
fn points_formatted_individually_on_tables_and_results() {
    use variance_core::style::Color;
    use variance_core::table::PointFormat;
    let mut s = Session::default();
    let (t, g) =
        s.new_table("Dose", &NewTable { sample: Some(0), ..NewTable::of(TableKind::XY) }).unwrap();
    let g = g.unwrap();
    let look = PointFormat { color: Some(Color::rgb(255, 0, 0)), ..Default::default() };
    s.format_points(t, None, &[(0, 1), (0, 2)], &look).unwrap();
    assert_eq!(s.project.table(t, None).unwrap().point_formats.len(), 2);
    // Reverting one point, then every point of the graph's source.
    s.format_points(t, None, &[(0, 1)], &PointFormat::default()).unwrap();
    assert_eq!(s.project.table(t, None).unwrap().point_formats.len(), 1);
    s.clear_point_formats(g).unwrap();
    assert!(s.project.table(t, None).unwrap().point_formats.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.table(t, None).unwrap().point_formats.len(), 1);
    // Output tables of results keep their formats when they are recomputed.
    let r = s.add_analysis("transform", t, None, &[], &ParamSet::new()).unwrap();
    s.format_points(r, Some(0), &[(0, 0)], &look).unwrap();
    s.recalc(r);
    let res = s.project.sheet(r).unwrap().as_results().unwrap();
    assert_eq!(res.point_formats, vec![(0, PointFormat { dataset: 0, row: 0, ..look })]);
    // Excluded values of an output table stay excluded after a recalculation.
    let excluded =
        |s: &Session| s.project.table(r, Some(0)).unwrap().datasets[0].subcolumns[0][1].excluded;
    assert!(s.toggle_results_exclusion(r, 0, &[(0, 1)]).unwrap());
    assert!(excluded(&s));
    s.recalc(r);
    assert!(excluded(&s));
    assert!(!s.toggle_results_exclusion(r, 0, &[(0, 1)]).unwrap());
    assert!(!excluded(&s));
}

#[test]
fn info_and_notes_sections_are_imported() {
    use variance_io::import::ImportOptions;
    let dir = std::env::temp_dir().join(format!("var_info_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("assay.csv");
    let text = "<Info>\nOperator\tAna\n</Info>\n<Notes>\nRun on <b>day 2</b>\n</Notes>\nDose,Response\n1,2\n2,4\n";
    std::fs::write(&path, text).unwrap();
    let mut s = Session::default();
    let id = s.import_new(&path, TableKind::XY, &ImportOptions::default(), false).unwrap();
    // The sections are not data, and they reach the info sheet of the new table.
    assert_eq!(s.project.table(id, None).unwrap().x_value(1), Some(2.0));
    let info_id = s
        .project
        .sheets
        .iter()
        .find(|x| x.as_info().is_some_and(|i| i.linked_table == Some(id)))
        .map(|x| x.id)
        .unwrap();
    let info = s.project.sheet(info_id).unwrap().as_info().unwrap();
    assert_eq!(info.constant("Operator"), Some("Ana"));
    assert!(info.notes.contains("<b>day 2</b>"));
    // Importing into the table again does not duplicate the notes.
    s.import_into(id, &path, 0, 1, &ImportOptions::default()).unwrap();
    let info = s.project.sheet(info_id).unwrap().as_info().unwrap();
    assert_eq!(info.notes.matches("day 2").count(), 1);
    // "Import Text…": a file without sections becomes notes; undo removes them.
    let free = dir.join("notes.txt");
    std::fs::write(&free, "Free text").unwrap();
    assert_eq!(s.import_info(info_id, &free).unwrap(), (0, true));
    assert!(s.project.sheet(info_id).unwrap().as_info().unwrap().notes.ends_with("Free text"));
    assert!(s.undo());
    assert!(!s.project.sheet(info_id).unwrap().as_info().unwrap().notes.contains("Free text"));
    // Word and PowerPoint documents carry the formatted notes.
    let items = s.office_items(&[info_id]).unwrap();
    assert!(items.iter().any(|i| matches!(i, variance_io::office::OfficeItem::Notes { text, .. } if text.contains("day 2"))));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn save_open_roundtrip() {
    let dir = std::env::temp_dir().join(format!("var_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("p.var");
    let mut s = Session::default();
    let (t, _) = s
        .new_table("Data 1", &NewTable { sample: Some(0), ..NewTable::of(TableKind::Survival) })
        .unwrap();
    s.add_analysis("survival", t, None, &[], &ParamSet::new()).unwrap();
    s.save(Some(&path)).unwrap();
    let mut s2 = Session::default();
    s2.open(&path).unwrap();
    assert_eq!(s2.project.sheets.len(), s.project.sheets.len());
    let r = s2.sheets(SheetKind::Results)[0];
    assert!(s2.project.sheet(r).unwrap().as_results().unwrap().book.is_some());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn edits_outside_the_sheets_are_undone_and_mark_the_project_modified() {
    use variance_core::project::ProjectScript;
    let dir = std::env::temp_dir().join(format!("var_lists_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = Session::default();
    let (t, _) = s.new_table("Data 1", &NewTable::of(TableKind::Column)).unwrap();
    s.dirty = false;
    s.modify("Store script", &[], |p| {
        p.scripts.push(ProjectScript { name: "S".into(), ..Default::default() });
        Ok(())
    })
    .unwrap();
    assert!(s.dirty, "storing a script must be saved");
    assert_eq!(s.undo.undo_label(), Some("Store script"));
    let file = dir.join("note.txt");
    std::fs::write(&file, "hello").unwrap();
    s.attach_file(t, &file).unwrap();
    assert_eq!(s.project.attachments.len(), 1);
    assert!(s.undo());
    assert!(s.project.attachments.is_empty());
    assert!(s.undo());
    assert!(s.project.scripts.is_empty());
    assert!(s.redo() && s.redo());
    assert_eq!((s.project.scripts.len(), s.project.attachments.len()), (1, 1));
    // The files attached to a sheet are deleted with it, and come back with it.
    s.delete_sheets(&[t]).unwrap();
    assert!(s.project.attachments.is_empty());
    assert!(s.undo());
    assert_eq!(s.project.attachments.len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn data_analyzed_moves_the_analysis_its_name_and_its_curves() {
    let mut s = Session::default();
    let xy = |s: &mut Session, name: &str| {
        s.new_table(name, &NewTable { sample: Some(0), ..NewTable::of(TableKind::XY) }).unwrap()
    };
    let (d1, g1) = xy(&mut s, "Data 1");
    let (d2, g2) = xy(&mut s, "Data 2");
    let (g1, g2) = (g1.unwrap(), g2.unwrap());
    let r = s.add_analysis("nonlin", d1, None, &[], &ParamSet::new()).unwrap();
    let name = |s: &Session, id| s.project.sheet(id).unwrap().name.clone();
    let curves = |s: &Session, g| {
        s.project
            .sheet(g)
            .unwrap()
            .as_graph()
            .unwrap()
            .curves
            .iter()
            .filter(|c| c.results == r)
            .count()
    };
    assert!(name(&s, r).starts_with("Data 1 – "), "{}", name(&s, r));
    assert!(curves(&s, g1) > 0);
    assert_eq!(curves(&s, g2), 0);
    s.set_input(r, d2, None, Vec::new()).unwrap();
    let rs = s.project.sheet(r).unwrap().as_results().unwrap();
    assert_eq!(rs.input, d2);
    assert!(rs.book.is_some() && rs.error.is_none());
    assert!(name(&s, r).starts_with("Data 2 – "), "{}", name(&s, r));
    assert_eq!(curves(&s, g1), 0, "the curves leave the graph of the old data");
    assert!(curves(&s, g2) > 0, "and go on the graph of the new data");
    // One undo step brings everything back.
    assert_eq!(s.undo.undo_label(), Some("Analyzed data"));
    assert!(s.undo());
    assert_eq!(s.project.sheet(r).unwrap().as_results().unwrap().input, d1);
    assert!(name(&s, r).starts_with("Data 1 – "));
    assert!(curves(&s, g1) > 0 && curves(&s, g2) == 0);
    // A table the analysis cannot use, frozen results: refused.
    let (surv, _) = s
        .new_table("Survival", &NewTable { with_graph: false, ..NewTable::of(TableKind::Survival) })
        .unwrap();
    let err = s.set_input(r, surv, None, Vec::new()).unwrap_err().to_string();
    assert!(err.contains("cannot analyze"), "{err}");
    if let Some(sheet) = s.project.sheet_mut(r) {
        sheet.frozen = true;
    }
    assert!(s.set_input(r, d2, None, Vec::new()).is_err());
}

#[test]
fn comparisons_letters_and_risk_table_take_their_options() {
    use variance_core::graph::{LetterCase, PairwiseLabel};
    use variance_render::Prim;
    let mut s = Session::default();
    s.load_demo().unwrap();
    let graph_with = |s: &Session, f: &dyn Fn(&GraphSpec) -> bool| {
        s.project.sheets.iter().find(|x| x.as_graph().is_some_and(f)).map(|x| x.id).unwrap()
    };
    let texts = |s: &Session, g: SheetId| -> Vec<String> {
        s.render(g)
            .unwrap()
            .items
            .iter()
            .filter_map(|it| match &it.prim {
                Prim::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    // Comparisons: one hidden, P values written with their prefix.
    let g = graph_with(&s, &|x| x.pairwise.is_some());
    let book = {
        let r = s.project.sheet(g).unwrap().as_graph().unwrap().pairwise.as_ref().unwrap().results;
        s.project.sheet(r).unwrap().as_results().unwrap().book.clone().unwrap()
    };
    let first = (book.comparisons[0].a, book.comparisons[0].b);
    s.edit_graph(g, "Comparisons", |x| {
        let pw = x.pairwise.as_mut().unwrap();
        pw.hidden.push(first);
        pw.label = PairwiseLabel::PValues;
        pw.prefix = "p=".into();
    })
    .unwrap();
    let shown = texts(&s, g).iter().filter(|t| t.starts_with("p=")).count();
    let all = book.comparisons.iter().filter(|c| c.row.is_none()).count();
    assert_eq!(shown, all - 1);
    // Letters in capitals.
    let g = graph_with(&s, &|x| x.letters.is_some());
    s.edit_graph(g, "Letters", |x| x.letters.as_mut().unwrap().style = LetterCase::Upper).unwrap();
    assert!(texts(&s, g).iter().any(|t| t.chars().all(|c| c.is_ascii_uppercase()) && t == "A"));
    // Number at risk with a border: one more rectangle.
    let g = graph_with(&s, &|x| x.risk_table.is_some());
    let rects = |s: &Session| {
        s.render(g).unwrap().items.iter().filter(|it| matches!(it.prim, Prim::Rect { .. })).count()
    };
    let before = rects(&s);
    s.edit_graph(g, "Risk", |x| x.risk_table.as_mut().unwrap().border = true).unwrap();
    assert_eq!(rects(&s), before + 1);
}
