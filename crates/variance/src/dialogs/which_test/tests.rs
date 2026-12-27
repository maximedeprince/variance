//! Tests of "Which Test?": every path of the questions, what each one recommends, and the
//! window.

use super::advice::Fit;
use super::*;
use crate::dialogs::welcome::{WelcomeState, welcome};
use crate::guide::chapters;
use crate::i18n::{is_known, set_french};
use std::collections::BTreeSet;
use variance_engine::analysis::spec::ParamKind;
use variance_engine::analysis::{find, registry, run};
use variance_engine::core::prefs::{Preferences, Theme};
use variance_engine::core::table::{GridCol, YFormat};
use variance_engine::core::{DataTable, ParamSet, ParamValue, Project, TableKind};
use variance_engine::{NewTable, samples};

/// An analysis recommended at the end of a path.
struct Recommended {
    /// Answers and choice that lead to it.
    st: WhichTest,
    /// The analysis.
    advice: &'static Advice,
    /// Settings decided by the answers.
    answered: Vec<Setting>,
}

impl Recommended {
    /// The answers and the name of the analysis, for the messages.
    fn place(&self) -> String {
        let titles: Vec<&str> = self.st.walk().0.iter().map(|s| s.answer.title).collect();
        format!("{} → {}", titles.join(" › "), self.advice.name)
    }

    /// Settings of the analysis once opened from the help.
    fn params(&self) -> ParamSet {
        let mut params = self.advice.def().expect("analysis").default_params();
        self.advice.apply(&self.answered, &mut params);
        params
    }
}

/// Every way through the questions.
fn paths() -> Vec<WhichTest> {
    let mut paths = Vec::new();
    let mut waiting = vec![WhichTest::default()];
    while let Some(st) = waiting.pop() {
        if let Next::Ask(question) = st.walk().1 {
            for i in 0..question.answers.len() {
                let answers = [st.answers.as_slice(), &[i]].concat();
                waiting.push(WhichTest { answers, ..WhichTest::default() });
            }
        } else {
            paths.push(st);
        }
    }
    paths
}

/// Every analysis recommended, at the end of every path.
fn recommended() -> Vec<Recommended> {
    let mut all = Vec::new();
    for path in paths() {
        let Next::Analyses(analyses) = path.walk().1 else { continue };
        for choice in 0..analyses.len() {
            let answers = path.answers.clone();
            let st = WhichTest { answers, changed: None, choice };
            let (advice, answered) = st.advice().expect("analysis");
            all.push(Recommended { st, advice, answered });
        }
    }
    all
}

/// A table with these values: one list per row, X first when the table has one.
fn table_of(kind: TableKind, rows: &[&[f64]]) -> DataTable {
    let x = usize::from(kind.has_x());
    let mut table = DataTable::new(kind, YFormat::Replicates, 1, rows[0].len() - x, rows.len());
    for (r, row) in rows.iter().enumerate() {
        for (c, &value) in row.iter().enumerate() {
            let col = if c < x { GridCol::X } else { GridCol::Y(c - x, 0) };
            table.set_number(col, r, value);
        }
    }
    table
}

/// A table that has the shape announced: the example of the Start window, or one made here.
fn example_for(advice: &Advice) -> DataTable {
    let kind = advice.table.kind;
    if advice.name == "Binomial test" {
        return table_of(kind, &[&[18.0], &[32.0]]);
    }
    if let Some(sample) = advice.table.sample {
        return samples::sample(kind, sample).expect("sample");
    }
    let rows: &[&[f64]] = match advice.analysis {
        "pstack" => &[&[0.001], &[0.02], &[0.04], &[0.2], &[0.6]],
        "contingency" => &[&[4.0, 21.0], &[9.0, 16.0], &[15.0, 10.0]],
        "logistic_simple" => &[
            &[1.0, 0.0],
            &[2.0, 0.0],
            &[3.0, 1.0],
            &[4.0, 0.0],
            &[5.0, 1.0],
            &[6.0, 0.0],
            &[7.0, 1.0],
            &[8.0, 1.0],
        ],
        "cmh" => &[
            &[1.0, 0.0, 0.0],
            &[1.0, 0.0, 1.0],
            &[1.0, 1.0, 0.0],
            &[1.0, 1.0, 1.0],
            &[1.0, 1.0, 1.0],
            &[2.0, 0.0, 0.0],
            &[2.0, 0.0, 0.0],
            &[2.0, 0.0, 1.0],
            &[2.0, 1.0, 0.0],
            &[2.0, 1.0, 1.0],
        ],
        other => panic!("no example for {other}"),
    };
    table_of(kind, rows)
}

/// Fills in what the help leaves to the user, for the tables of [`example_for`].
fn fill_in(advice: &Advice, params: &mut ParamSet) {
    let variables = |v: &[f64]| ParamValue::Numbers(v.to_vec());
    for &key in advice.to_fill {
        match (advice.analysis, key) {
            ("compare_expected", _) if advice.name == "Binomial test" => {
                params.set_str(key, "50, 50");
            }
            ("compare_expected", _) => params.set_str(key, "9, 3, 3, 1"),
            (_, "mu") => params.set_f64(key, 5.0),
            (_, "lower") => params.set_f64(key, -50.0),
            (_, "upper") => params.set_f64(key, 50.0),
            ("multiple_logistic", "y") => params.set_f64(key, 4.0),
            ("multiple_logistic", _) => params.set(key, variables(&[0.0, 1.0])),
            ("multiple_linear", _) => {
                let (y, predictors) = match advice.name {
                    "Poisson regression" => (3.0, [0.0, 1.0]),
                    "Negative binomial regression" => (0.0, [1.0, 2.0]),
                    _ => (1.0, [0.0, 2.0]),
                };
                if key == "y" {
                    params.set_f64(key, y);
                } else {
                    params.set(key, variables(&predictors));
                }
            }
            ("cox", "predictors") => params.set(key, variables(&[2.0, 3.0])),
            (_, "controls") => params.set(key, variables(&[2.0])),
            (_, "markers") => params.set(key, variables(&[1.0, 2.0, 3.0])),
            // The default value suits the example.
            _ => {}
        }
    }
}

/// Runs an analysis on `table` with the settings of the help, filled in.
fn run_on(table: &DataTable, r: &Recommended) -> Result<(), String> {
    let def = r.advice.def().expect("analysis");
    let mut params = r.params();
    fill_in(r.advice, &mut params);
    run(def, table, &table.used_datasets(), &params, &Project::default(), "Data", None)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn four_questions_at_most_lead_to_an_analysis() {
    let mut without_analysis = 0;
    for path in paths() {
        assert!(path.answers.len() <= 4, "{:?}", path.answers);
        match path.walk().1 {
            Next::Analyses(analyses) => {
                assert!(!analyses.is_empty(), "{:?}", path.answers);
                for (i, advice) in analyses.iter().enumerate() {
                    let first = analyses.iter().position(|other| other.name == advice.name);
                    assert_eq!(first, Some(i), "{} appears twice", advice.name);
                    // Its tile among the other choices says when to prefer it.
                    let explained = analyses.len() == 1 || !advice.when.is_empty();
                    assert!(explained, "{}", advice.name);
                }
            }
            _ => without_analysis += 1,
        }
    }
    assert_eq!(without_analysis, 1, "only the sample size leads to no analysis");
}

#[test]
fn every_analysis_accepts_the_table_announced() {
    for r in recommended() {
        let (place, shape) = (r.place(), r.advice.table);
        let def = r.advice.def().unwrap_or_else(|| panic!("{place}: no analysis"));
        assert!(def.accepts(shape.kind), "{place}: {:?}", shape.kind);
        assert!(shape.at_least <= shape.datasets, "{place}");

        // The new table has the shape announced: it only lacks the data.
        let new = shape.new_table();
        let (y_format, replicates) = new.table_format();
        let mut table = DataTable::new(new.kind, y_format, replicates, new.datasets, 10);
        assert_eq!((new.kind, replicates), (shape.kind, shape.replicates.max(1)), "{place}");
        assert_eq!(r.advice.fit(&table), Fit::Empty, "{place}");
        for d in 0..shape.at_least {
            assert_ne!(r.advice.fit(&table), Fit::Suits, "{place}: {d} data sets");
            table.set_number(GridCol::Y(d, 0), 0, 1.0);
        }
        assert_eq!(r.advice.fit(&table), Fit::Suits, "{place}");
        assert_eq!(r.advice.fit(&example_for(r.advice)), Fit::Suits, "{place}: example");
        for other in TableKind::ALL.into_iter().filter(|&kind| !def.accepts(kind)) {
            let table = DataTable::new(other, YFormat::Replicates, 1, 4, 4);
            assert_eq!(r.advice.fit(&table), Fit::OtherType, "{place}: {other:?}");
        }
    }
}

#[test]
fn every_setting_exists_and_acts() {
    for r in recommended() {
        let place = r.place();
        let schema = r.advice.def().expect("analysis").schema();
        let params = r.params();
        let spec = |key: &str| {
            let found = schema.iter().find(|spec| spec.key == key);
            found.unwrap_or_else(|| panic!("{place}: no setting {key}"))
        };
        for &(key, value) in r.answered.iter().chain(r.advice.settings) {
            let spec = spec(key);
            assert!(!spec.is_disabled(&params), "{place}: {key} is greyed");
            match &spec.kind {
                ParamKind::Choice { options, .. } => {
                    assert!(options.iter().any(|(k, _)| *k == value), "{place}: {key} = {value}");
                    assert_eq!(params.str(key, ""), value, "{place}: {key}");
                }
                ParamKind::Bool(_) => {
                    assert_eq!(params.bool(key, value != "true"), value == "true", "{place}");
                }
                other => panic!("{place}: {key} is {other:?}"),
            }
        }
        // What the user has to fill in is shown, and nothing twice.
        let shown = r.advice.shown(&r.answered, false);
        for key in r.advice.to_fill {
            assert!(r.advice.settings.iter().all(|(k, _)| k != key), "{place}: {key} twice");
            let greyed = spec(key).is_disabled(&params);
            let label = spec(key).label;
            assert_eq!(shown.contains(&(label, None)), !greyed, "{place}: {key}");
        }
        let decided = shown.iter().filter(|(_, value)| value.is_some()).count();
        assert_eq!(decided, r.answered.len() + r.advice.settings.len(), "{place}");
        assert!(r.advice.to_fill.is_empty() || decided < shown.len(), "{place}");
    }
}

#[test]
fn a_table_with_more_groups_asks_which_two_to_compare() {
    for r in recommended() {
        let more = r.advice.shown(&r.answered, true).len();
        let asked = more - r.advice.shown(&r.answered, false).len();
        let two = ["ttest", "multiple_t", "bland_altman", "ccc", "roc"];
        let expected = if two.contains(&r.advice.analysis) { 2 } else { 0 };
        assert_eq!(asked, expected, "{}", r.place());
    }
}

#[test]
fn every_analysis_runs_with_the_settings_of_the_help() {
    for r in recommended() {
        if let Err(error) = run_on(&example_for(r.advice), &r) {
            panic!("{}: {error}", r.place());
        }
    }
}

#[test]
fn means_computed_elsewhere_are_accepted_where_the_help_says() {
    for r in recommended().iter().filter(|r| r.advice.table.kind == TableKind::Column) {
        let mut table = DataTable::new(TableKind::Column, YFormat::MeanSdN, 1, 3, 1);
        for d in 0..3 {
            for (s, value) in [20.0 + d as f64, 3.0, 8.0].into_iter().enumerate() {
                table.set_number(GridCol::Y(d, s), 0, value);
            }
        }
        let suits = r.advice.fit(&table) == Fit::Suits;
        assert_eq!(suits, r.advice.from_means, "{}", r.place());
        if suits {
            assert_eq!(run_on(&table, r), Ok(()), "{}", r.place());
        }
    }
}

/// Texts written the same way in both languages.
const SAME: [&str; 3] = ["LOWESS", "Test", "Y"];

#[test]
fn every_text_has_a_french_version() {
    let mut texts: Vec<&str> = Vec::new();
    for path in paths() {
        for step in path.walk().0 {
            let (question, answer) = (step.question, step.answer);
            texts.extend([question.topic, question.text, question.hint]);
            texts.extend([answer.title, answer.detail]);
        }
    }
    for r in recommended() {
        let def = r.advice.def().expect("analysis");
        texts.extend([r.advice.name, r.advice.when, r.advice.why, r.advice.table.text]);
        texts.extend([def.name, def.family.label(), r.advice.table.kind.label()]);
        for (label, value) in r.advice.shown(&r.answered, true) {
            texts.extend([label, value.unwrap_or_default()]);
        }
    }
    texts.retain(|text| !text.is_empty() && !SAME.contains(text) && !is_known(text));
    let missing: BTreeSet<&str> = texts.into_iter().collect();
    assert!(missing.is_empty(), "no French text: {missing:#?}");
}

/// The names in bold in a text of the guide, without the family before `›`.
fn names_in_bold(text: &str) -> Vec<String> {
    let bold = text.split("**").skip(1).step_by(2);
    let one_line = |name: &str| name.split_whitespace().collect::<Vec<_>>().join(" ");
    bold.map(|name| one_line(name.rsplit('›').next().unwrap_or(name))).collect()
}

#[test]
fn the_guide_and_the_help_agree() {
    let chapter = chapters().iter().find(|c| c.file.starts_with("11")).expect("chapter 11");
    let all = recommended();

    // Every analysis of the table "From goal to analysis" is reached, with a type of table
    // of the same row.
    let (_, table) = chapter.en.split_once("## From goal to analysis").expect("section");
    let (table, _) = table.split_once("\n## ").expect("next section");
    let mut compared = 0;
    for row in table.lines().filter(|line| line.starts_with("| ")) {
        let cells: Vec<&str> = row.trim_matches('|').split(" | ").map(str::trim).collect();
        let [_, types, analyses] = cells[..] else { panic!("{row}") };
        let types: Vec<&str> = types.split([',', ';']).map(str::trim).collect();
        for name in names_in_bold(analyses) {
            let Some(def) = registry().iter().find(|def| def.name == name) else { continue };
            if types == ["none"] {
                continue; // The simulations need no table: see the page on the sample size.
            }
            let reached = all.iter().any(|r| {
                r.advice.analysis == def.id && types.contains(&r.advice.table.kind.label())
            });
            assert!(reached, "{name}: not reached with {types:?}");
            compared += 1;
        }
    }
    assert!(compared >= 35, "the table of the guide was not read: {compared}");

    // Every analysis reached is named in the chapter.
    let named = names_in_bold(chapter.en);
    let reached: BTreeSet<&str> = all.iter().map(|r| r.advice.analysis).collect();
    for id in &reached {
        let name = find(id).expect("analysis").name;
        assert!(named.iter().any(|n| n == name), "{name} is not in the chapter");
    }
    assert_eq!(reached.len(), 44);
}

#[test]
fn the_answers_that_still_apply_are_kept() {
    let titles = |st: &WhichTest| -> Vec<&str> {
        st.walk().0.iter().map(|step| step.answer.title).collect()
    };
    // Three groups, different subjects, scores.
    let mut st = WhichTest::from_spec("1,3,1,3");
    st.choice = 1;
    assert_eq!(st.advice().expect("analysis").0.name, "Jonckheere-Terpstra test");
    // Two groups instead: the same questions follow, with the same answers.
    st.changed = Some(1);
    st.answer(1);
    assert_eq!(st.changed, None);
    assert_eq!(
        titles(&st)[1..],
        ["Two groups, or two moments", "Different subjects", "Scores, ranks, or extreme values"]
    );
    assert_eq!(st.advice().expect("analysis").0.name, "Mann-Whitney test");
    // The same answer again changes nothing.
    st.choice = 1;
    st.changed = Some(1);
    st.answer(1);
    assert_eq!((st.answers.len(), st.choice), (4, 1));
    // Units measured several times: nothing more to ask.
    st.changed = Some(2);
    st.answer(2);
    assert_eq!(titles(&st).len(), 3);
    assert_eq!(st.advice().expect("analysis").0.name, "Nested t Test");
    // Another goal: the next question is another one.
    st.changed = Some(0);
    st.answer(2);
    assert_eq!(titles(&st), ["Compare proportions"]);
    assert!(st.advice().is_none());
    // Answers that no longer exist are ignored.
    assert_eq!(titles(&WhichTest::from_spec("1,99,1")), ["Compare groups"]);
    assert_eq!(titles(&WhichTest::from_spec("")), Vec::<&str>::new());
}

/// The application without any project, and the context that draws it.
fn application() -> (egui::Context, App) {
    let ctx = egui::Context::default();
    let app = App::new(&ctx, Preferences::default(), None);
    (ctx, app)
}

/// Draws one frame of a screen of `size` points; returns what is on it.
fn draw(
    ctx: &egui::Context,
    size: egui::Vec2,
    content: impl FnMut(&egui::Context),
) -> Vec<egui::epaint::ClippedShape> {
    let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
    ctx.run(egui::RawInput { screen_rect, ..Default::default() }, content).shapes
}

/// Where a label is on screen, if all of it is.
fn place(shapes: &[egui::epaint::ClippedShape], label: &str) -> Option<egui::Rect> {
    let text = tr(label);
    shapes.iter().find_map(|shape| match &shape.shape {
        egui::Shape::Text(t) if t.galley.text() == text => {
            Some(t.visual_bounding_rect()).filter(|&place| shape.clip_rect.contains_rect(place))
        }
        _ => None,
    })
}

#[test]
fn the_texts_take_few_lines_on_their_tiles() {
    // The tiles are drawn for the font of Windows: one line for each text. Those of the other
    // systems are wider: two lines at most.
    let most = if cfg!(windows) { 1 } else { 2 };
    let (ctx, _app) = application();
    draw(&ctx, egui::vec2(800.0, 600.0), |_| {});
    let mut too_long = BTreeSet::new();
    let mut tile = |title: &str, detail: &str, narrowest: f32, picture: bool| {
        let room = tile::text_width(narrowest, picture);
        for french in [false, true] {
            set_french(french);
            for (text, font) in [(title, tile::title_font()), (detail, tile::detail_font())] {
                let text = tr(text).into_owned();
                let color = egui::Color32::BLACK;
                let lines = ctx.fonts(|f| f.layout(text.clone(), font, color, room).rows.len());
                if lines > most {
                    too_long.insert(format!("“{text}”: {lines} lines"));
                }
            }
        }
        set_french(false);
    };
    for path in paths() {
        for step in path.walk().0 {
            let picture = step.answer.picture.is_some();
            let narrowest = if picture { GOAL_TILE } else { TILE };
            tile(step.answer.title, step.answer.detail, narrowest, picture);
        }
    }
    for r in recommended() {
        tile(r.advice.name, r.advice.when, TILE, false);
    }
    assert!(too_long.is_empty(), "{too_long:#?}");
}

#[test]
fn the_buttons_of_the_start_window_leave_room_for_its_title() {
    for french in [false, true] {
        for width in (840_u16..=960).step_by(8) {
            let (ctx, mut app) = application();
            crate::theme::apply(&ctx, Theme::Light);
            set_french(french);
            let mut start = WelcomeState::default();
            let mut shapes = Vec::new();
            // The window finds its size in the first frames.
            for _ in 0..3 {
                shapes = draw(&ctx, egui::vec2(f32::from(width), 700.0), |ctx| {
                    assert!(welcome(ctx, &mut app, &mut start));
                });
            }
            // The label of a button comes after its margin and its icon.
            let [title, label] = ["New table", "Open…"].map(|text| {
                place(&shapes, text).unwrap_or_else(|| panic!("no “{text}” on screen"))
            });
            let gap = label.left() - 32.0 - title.right();
            assert!(gap > 8.0, "{width} points, French: {french}: {gap} left");
        }
    }
    set_french(false);
}

#[test]
fn the_pages_show_their_buttons_in_three_frames() {
    // On a slow computer, no more follow a click: the page would wait for the next move of the
    // mouse to be whole.
    let sizes = [egui::vec2(800.0, 500.0), egui::vec2(1024.0, 768.0), egui::vec2(1920.0, 1080.0)];
    for size in sizes {
        let (ctx, mut app) = application();
        crate::theme::apply(&ctx, Theme::Light);
        for answers in ["", "1", "1,3", "1,3,1", "1,3,1,1", "3,5", "11"] {
            app.ui.which_test = WhichTest::from_spec(answers);
            let mut shapes = Vec::new();
            for _ in 0..3 {
                shapes = draw(&ctx, size, |ctx| assert!(show(ctx, &mut app)));
            }
            assert!(place(&shapes, "Close").is_some(), "answers {answers:?}, screen {size:?}");
        }
    }
}

#[test]
fn every_page_is_drawn_in_both_languages() {
    let (ctx, mut app) = application();
    let sizes = [egui::vec2(1400.0, 900.0), egui::vec2(800.0, 500.0), egui::vec2(480.0, 400.0)];
    let mut pages: Vec<WhichTest> = recommended().into_iter().map(|r| r.st).collect();
    pages.extend(paths());
    for (i, page) in pages.into_iter().enumerate() {
        for french in [false, true] {
            set_french(french);
            let theme = if (i % 2 == 0) == french { Theme::Dark } else { Theme::Light };
            crate::theme::apply(&ctx, theme);
            let changed = (i % 3 == 0).then_some(page.answers.len() - 1);
            app.ui.which_test =
                WhichTest { answers: page.answers.clone(), changed, choice: page.choice };
            draw(&ctx, sizes[i % sizes.len()], |ctx| assert!(show(ctx, &mut app)));
        }
    }
    set_french(false);
}

#[test]
fn the_buttons_lead_to_the_right_windows() {
    let (_ctx, mut app) = application();
    let next = |app: &App, st: &WhichTest| {
        result::next_step(app, st).map(|(label, enabled, _)| (label, enabled))
    };
    let mut st = WhichTest::from_spec("1,3,1,1");

    // Without any table: the Start window, ready to create the right one.
    assert_eq!(next(&app, &st), Some(("Create This Table…", true)));
    assert!(act(&mut app, &mut st, Action::CreateTable));
    let Dialog::Welcome(start) = &app.ui.dialog else { panic!("no Start window") };
    assert_eq!((start.kind, start.datasets), (TableKind::Column, 3));

    // With a table that suits: the settings, already filled in.
    let groups = NewTable { sample: Some(0), ..NewTable::of(TableKind::Column) };
    let (sheet, _) = app.session.new_table("Groups", &groups).expect("table");
    app.session.current = Some(sheet);
    assert_eq!(next(&app, &st), Some(("Open the Analysis", true)));
    st.choice = 1;
    assert!(act(&mut app, &mut st, Action::OpenAnalysis));
    let Dialog::Params(params) = &app.ui.dialog else { panic!("no settings") };
    assert_eq!(params.analysis, "anova1");
    assert_eq!(params.params.str("comparisons", ""), "control");
    assert_eq!(params.params.str("mc_test", ""), "dunnett");

    // With an empty table of the right type, there is nothing to analyse yet.
    let empty = NewTable { datasets: 3, ..NewTable::of(TableKind::Column) };
    let (sheet, _) = app.session.new_table("Empty", &empty).expect("table");
    app.session.current = Some(sheet);
    assert_eq!(next(&app, &st), Some(("Open the Analysis", false)));

    // While an answer is being changed, and before the last one, there is no analysis.
    st.changed = Some(1);
    assert_eq!(next(&app, &st), None);
    assert_eq!(next(&app, &WhichTest::from_spec("1,3")), None);

    // Sample size.
    st = WhichTest::from_spec("11");
    assert_eq!(next(&app, &st), Some(("Open the Calculators", true)));
    assert!(act(&mut app, &mut st, Action::OpenCalculators));
    let Dialog::Calculators(calculators) = &app.ui.dialog else { panic!("no calculators") };
    assert_eq!(calculators.calc, Calc::Power);

    assert!(act(&mut app, &mut st, Action::OpenGuide));
    assert!(matches!(app.ui.dialog, Dialog::Manual(_)));
    assert!(act(&mut app, &mut st, Action::StartOver));
    assert!(st.answers.is_empty());
    assert!(!act(&mut app, &mut st, Action::Close));
}
