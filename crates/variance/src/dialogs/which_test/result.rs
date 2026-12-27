//! Last page of "Which Test?": the analysis, why it suits, its settings, and its table.

use super::advice::{Advice, Fit, Setting};
use super::questions::Next;
use super::{Action, WhichTest, tiles};
use crate::app::App;
use crate::dialogs::tile::{self, Tile};
use crate::i18n::{tr, tr_args};
use crate::icons::{self, Icon};
use crate::theme::{section_label, semibold, ui_palette};
use eframe::egui;
use variance_engine::core::table::XFormat;
use variance_engine::core::{SheetId, SheetKind};

/// Number of tables of the project proposed at most.
const TABLES: usize = 4;
/// Width of the widest picture of a table: three subcolumns in each of its two data sets.
const TABLE_WIDTH: f32 = 352.0;

/// The table that is active, and whether it suits the analysis.
struct ActiveTable {
    /// Name of its sheet.
    name: String,
    /// Label of its type.
    kind: &'static str,
    /// Number of data sets filled in.
    datasets: usize,
    /// Whether it suits.
    fit: Fit,
}

/// The active table, if any, for `advice`.
fn active_table(app: &App, advice: &Advice) -> Option<ActiveTable> {
    let (id, output) = app.active_table()?;
    let table = app.session.project.table(id, output)?;
    let name = app.session.project.sheet(id)?.name.clone();
    let datasets = table.used_datasets().len();
    Some(ActiveTable { name, kind: table.kind.label(), datasets, fit: advice.fit(table) })
}

/// Main button of the window: its label, whether it is enabled, and what it does.
pub(super) fn next_step(app: &App, st: &WhichTest) -> Option<(&'static str, bool, Action)> {
    if st.changed.is_some() {
        return None;
    }
    if matches!(st.walk().1, Next::SampleSize) {
        return Some(("Open the Calculators", true, Action::OpenCalculators));
    }
    let (advice, _) = st.advice()?;
    match active_table(app, advice).map(|table| table.fit) {
        Some(Fit::Suits) => Some(("Open the Analysis", true, Action::OpenAnalysis)),
        Some(Fit::Empty) => Some(("Open the Analysis", false, Action::OpenAnalysis)),
        _ => Some(("Create This Table…", true, Action::CreateTable)),
    }
}

/// The analysis recommended: name, reason, settings, table, and the other choices.
pub(super) fn analysis(
    ui: &mut egui::Ui,
    app: &App,
    (advice, answered): &(&'static Advice, Vec<Setting>),
    analyses: &[&'static Advice],
) -> Option<Action> {
    let p = ui_palette(ui);
    section_label(ui, "Analysis");
    ui.label(egui::RichText::new(tr(advice.name)).font(semibold(16.0)));
    if let Some(def) = advice.def() {
        let path = format!("{} › {}", tr(def.family.label()), tr(def.name));
        ui.label(egui::RichText::new(path).size(12.0).color(p.text_weak));
    }
    ui.add_space(2.0);
    ui.label(tr(advice.why));
    if advice.no_ranks {
        let note = tr("Variance has no nonparametric version of this analysis.");
        ui.label(egui::RichText::new(note).size(12.5).color(p.text_weak));
    }
    ui.add_space(10.0);
    let mut action = None;
    let active = active_table(app, advice);
    let suits = active.as_ref().filter(|table| table.fit == Fit::Suits);
    let shown = advice.shown(answered, suits.is_some_and(|table| table.datasets > 2));
    let width = ((ui.available_width() - tile::GAP) / 2.0).floor();
    if width >= TABLE_WIDTH {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = tile::GAP;
            ui.vertical(|ui| {
                ui.set_width(width);
                settings(ui, &shown);
            });
            ui.vertical(|ui| {
                ui.set_width(width);
                action = table(ui, app, advice, active.as_ref());
            });
        });
    } else {
        settings(ui, &shown);
        ui.add_space(10.0);
        action = table(ui, app, advice, active.as_ref());
    }
    other_choices(ui, advice, analyses).or(action)
}

/// Settings of the analysis, with their value or a reminder to fill them in.
fn settings(ui: &mut egui::Ui, shown: &[(&str, Option<&str>)]) {
    section_label(ui, "Settings");
    ui.add_space(4.0);
    if shown.is_empty() {
        let p = ui_palette(ui);
        let text = tr("The default settings suit it.");
        ui.label(egui::RichText::new(text).size(12.5).color(p.text_weak));
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        for &(label, value) in shown {
            setting(ui, label, value);
        }
    });
}

/// A setting and its value, both on as many lines as they need.
fn setting(ui: &mut egui::Ui, label: &str, value: Option<&str>) {
    let p = ui_palette(ui);
    let label_w = (ui.available_width() * 0.46).floor();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(label_w);
            ui.label(egui::RichText::new(tr(label)).size(12.5).color(p.text_weak));
        });
        ui.vertical(|ui| {
            let text = match value {
                Some(value) => egui::RichText::new(tr(value)),
                None => egui::RichText::new(tr("for you to set")).color(p.accent),
            };
            ui.label(text.size(12.5));
        });
    });
}

/// The table that the analysis needs, and whether the active one suits.
fn table(
    ui: &mut egui::Ui,
    app: &App,
    advice: &Advice,
    active: Option<&ActiveTable>,
) -> Option<Action> {
    let p = ui_palette(ui);
    let shape = advice.table;
    section_label(ui, "Data table");
    ui.add_space(4.0);
    let (y_format, replicates) = shape.new_table().table_format();
    crate::thumbs::table_format(ui, shape.kind, XFormat::Numbers, y_format, replicates);
    ui.add_space(4.0);
    ui.label(egui::RichText::new(tr(shape.text)).size(12.5));
    ui.add_space(4.0);
    let suits = active.is_some_and(|table| table.fit == Fit::Suits);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        icons::show(ui, if suits { Icon::Check } else { Icon::Info }, 14.0);
        let text = egui::RichText::new(state_of(active)).size(12.5);
        ui.vertical(|ui| ui.label(if suits { text } else { text.color(p.text_weak) }));
    });
    if !suits {
        return suitable_tables(ui, app, advice).map(Action::ShowTable);
    }
    let link = egui::RichText::new(tr("Create another table…")).size(12.5);
    ui.link(link).clicked().then_some(Action::CreateTable)
}

/// Says whether the active table suits, and what it lacks.
fn state_of(table: Option<&ActiveTable>) -> String {
    let Some(ActiveTable { name, kind, fit, .. }) = table else {
        return tr("No data table is active.").into_owned();
    };
    match fit {
        Fit::Suits => tr_args("“{}” suits this analysis.", &[name]),
        Fit::OtherType => tr_args("“{}” is a table of another type: {}.", &[name, &tr(kind)]),
        Fit::Empty => tr_args(
            "“{}” has the right type, but it is empty: fill it in, then come back here.",
            &[name],
        ),
        Fit::TooFew(there, needed) => tr_args(
            "“{}” has the right type, but {} column(s) of data out of the {} it takes.",
            &[name, there, needed],
        ),
        Fit::OnlyMeans => tr_args(
            "“{}” holds means computed elsewhere: this analysis needs the values themselves.",
            &[name],
        ),
    }
}

/// Links to the other tables of the project that suit; returns the one clicked.
fn suitable_tables(ui: &mut egui::Ui, app: &App, advice: &Advice) -> Option<SheetId> {
    let project = &app.session.project;
    let tables: Vec<(SheetId, &str)> = app
        .session
        .sheets(SheetKind::Data)
        .into_iter()
        .filter(|&id| project.table(id, None).is_some_and(|t| advice.fit(t) == Fit::Suits))
        .filter_map(|id| project.sheet(id).map(|sheet| (id, sheet.name.as_str())))
        .take(TABLES)
        .collect();
    if tables.is_empty() {
        return None;
    }
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(tr("These tables suit:")).size(12.5));
        for (i, (id, name)) in tables.into_iter().enumerate() {
            if i > 0 {
                ui.label(egui::RichText::new("·").size(12.5));
            }
            if ui.link(egui::RichText::new(name).size(12.5)).clicked() {
                chosen = Some(id);
            }
        }
    });
    chosen
}

/// The other analyses that suit the same answers.
fn other_choices(
    ui: &mut egui::Ui,
    advice: &Advice,
    analyses: &[&'static Advice],
) -> Option<Action> {
    let others: Vec<usize> =
        (0..analyses.len()).filter(|&i| !std::ptr::eq(analyses[i], advice)).collect();
    if others.is_empty() {
        return None;
    }
    ui.add_space(12.0);
    section_label(ui, "Other choices");
    ui.add_space(4.0);
    let choices: Vec<Tile<'_>> = (others.iter().map(|&i| analyses[i]))
        .map(|other| Tile { title: other.name, detail: other.when, selected: false })
        .collect();
    let mut action = None;
    tiles(ui, &choices, false, |ui, i, size| {
        if choices[i].show(ui, size, None).clicked() {
            action = Some(Action::Choose(others[i]));
        }
    });
    action
}

/// The page on sample sizes: no analysis nor table, but the calculators.
pub(super) fn sample_size(ui: &mut egui::Ui) {
    let p = ui_palette(ui);
    section_label(ui, "Calculator");
    ui.label(egui::RichText::new(tr("Power and sample size")).font(semibold(16.0)));
    ui.label(egui::RichText::new(tr("Tools › Calculators…")).size(12.0).color(p.text_weak));
    ui.add_space(2.0);
    ui.label(tr("Gives the number of subjects that is likely to reveal an effect of a given size. Choose the smallest effect that would matter to you, not the one that you hope for."));
    ui.add_space(8.0);
    for text in [
        "It covers the t test, two proportions, one-way ANOVA, correlation, and survival.",
        "For the other designs, simulate data with Analysis › Simulate › Random Groups, then count the detections with Monte Carlo Simulation.",
    ] {
        ui.label(egui::RichText::new(tr(text)).size(12.5).color(p.text_weak));
    }
}
