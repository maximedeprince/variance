//! "Which Test?": a few simple questions lead to the analysis that suits the data, to its
//! settings, and to the table that it needs.
//!
//! The questions are in [`questions`], the analyses that they lead to in [`groups`] and
//! [`others`], and the shapes of the tables in [`shapes`]. The window only fills in the
//! settings: the user reviews them and starts the analysis.

mod advice;
mod groups;
mod others;
mod pictures;
mod questions;
mod result;
mod shapes;
#[cfg(test)]
mod tests;

use super::tile::{self, Tile};
use super::tools::Calc;
use super::{Calculators, Dialog, ParamsState, window};
use crate::app::App;
use crate::commands::Cmd;
use crate::guide::{GuideState, Lang};
use crate::i18n::tr;
use crate::icons::{self, Icon};
use advice::{Advice, Setting};
use eframe::egui;
use questions::{Answer, GOAL, Next, Question};
use variance_engine::core::SheetId;

/// Width of the window, when the screen is wide enough.
const WIDTH: f32 = 784.0;
/// Height of what surrounds the page: title, margins, buttons, and a little space below.
const AROUND: f32 = 156.0;
/// Part of the right margin of the window that the scroll bar uses.
const SCROLL_MARGIN: f32 = 12.0;
/// Narrowest tile of a goal, with its drawing.
const GOAL_TILE: f32 = 254.0;
/// Narrowest tile without a drawing, whose text is longer.
const TILE: f32 = 346.0;

/// Answers given in "Which Test?", kept until "Start Over" or the end of the session.
#[derive(Default)]
pub struct WhichTest {
    /// Position of the answer given to each question, in the order of the questions.
    answers: Vec<usize>,
    /// Question shown again to change its answer: its position in `answers`.
    changed: Option<usize>,
    /// Analysis shown, among those that suit the answers.
    choice: usize,
}

/// A question and the answer that it received.
#[derive(Clone, Copy)]
struct Step {
    /// The question.
    question: &'static Question,
    /// The answer.
    answer: &'static Answer,
}

/// What a click asks for.
#[derive(Clone, Copy)]
enum Action {
    /// Answers the question shown.
    Answer(usize),
    /// Shows a question again, to change its answer.
    Change(usize),
    /// Shows another analysis among those that suit the answers.
    Choose(usize),
    /// Forgets the answers.
    StartOver,
    /// Shows a table of the project behind the window.
    ShowTable(SheetId),
    /// Opens the settings of the analysis on the active table.
    OpenAnalysis,
    /// Opens the Start window, ready to create the table.
    CreateTable,
    /// Opens the calculator of sample sizes.
    OpenCalculators,
    /// Opens the chapter of the guide.
    OpenGuide,
    /// Closes the window.
    Close,
}

/// What comes before any answer.
static START: Next = Next::Ask(&GOAL);

impl WhichTest {
    /// The answers given by their numbers, from 1 (`1,3,1`), for the screenshots.
    pub fn from_spec(spec: &str) -> Self {
        let numbers = spec.split(',').filter_map(|n| n.trim().parse::<usize>().ok());
        Self { answers: numbers.map(|n| n.saturating_sub(1)).collect(), ..Self::default() }
    }

    /// The questions answered so far, and what comes next.
    fn walk(&self) -> (Vec<Step>, &'static Next) {
        let mut steps = Vec::new();
        let mut next = &START;
        for &i in &self.answers {
            let Next::Ask(question) = next else { break };
            let Some(answer) = question.answers.get(i) else { break };
            steps.push(Step { question, answer });
            next = &answer.next;
        }
        (steps, next)
    }

    /// Records the answer to the question shown. When it changes an earlier answer, those
    /// that follow are kept as long as the same questions come back with the same answers.
    fn answer(&mut self, i: usize) {
        let (before, _) = self.walk();
        let at = self.changed.take().unwrap_or(before.len());
        if self.answers.get(at) != Some(&i) {
            self.choice = 0;
        }
        self.answers.truncate(at);
        self.answers.push(i);
        for old in before.iter().skip(at + 1) {
            let (_, Next::Ask(question)) = self.walk() else { break };
            let same = |a: &Answer| a.title == old.answer.title;
            match question.answers.iter().position(same) {
                Some(same) if question.text == old.question.text => self.answers.push(same),
                _ => break,
            }
        }
    }

    /// The analysis recommended by the answers, or the one chosen instead of it, with the
    /// settings that the answers decide.
    fn advice(&self) -> Option<(&'static Advice, Vec<Setting>)> {
        let (steps, Next::Analyses(analyses)) = self.walk() else { return None };
        let advice = analyses.get(self.choice).or(analyses.first())?;
        Some((advice, steps.iter().flat_map(|s| s.answer.settings).copied().collect()))
    }
}

/// Shows the window; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App) -> bool {
    let mut st = std::mem::take(&mut app.ui.which_test);
    let mut open = true;
    let mut action = None;
    let screen = ctx.screen_rect();
    // The top of the window stays in place while its height follows the page shown.
    let top = (screen.center().y - 330.0).max(8.0);
    let height = (screen.bottom() - top - AROUND).max(120.0);
    window("Which Test?")
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(egui::pos2(screen.center().x, top))
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_width(WIDTH.min(screen.width() - 48.0));
            ui.scope(|ui| {
                // The scroll bar goes beside the tiles, in the margin of the window.
                let mut visible = ui.clip_rect();
                visible.max.x += SCROLL_MARGIN;
                ui.set_clip_rect(visible);
                ui.spacing_mut().scroll.bar_outer_margin = -SCROLL_MARGIN;
                egui::ScrollArea::vertical()
                    .id_salt(("which_test", &st.answers, st.changed, st.choice))
                    // The full height at once, instead of a little more on each frame.
                    .min_scrolled_height(height)
                    .max_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| action = page(ui, app, &st));
            });
            action = footer(ui, app, &st).or(action.take());
        });
    let keep = action.is_none_or(|action| act(app, &mut st, action));
    app.ui.which_test = st;
    open && keep
}

/// The answers given so far, then the next question or the analysis recommended.
fn page(ui: &mut egui::Ui, app: &App, st: &WhichTest) -> Option<Action> {
    let (steps, next) = st.walk();
    let shown = st.changed.unwrap_or(steps.len()).min(steps.len());
    let change = answered(ui, &steps[..shown]).map(Action::Change);
    let action = match (steps.get(shown), next) {
        (Some(step), _) => {
            question(ui, step.question, st.answers.get(shown).copied()).map(Action::Answer)
        }
        (None, Next::Ask(asked)) => question(ui, asked, None).map(Action::Answer),
        (None, Next::Analyses(analyses)) => {
            st.advice().and_then(|advice| result::analysis(ui, app, &advice, analyses))
        }
        (None, Next::SampleSize) => {
            result::sample_size(ui);
            None
        }
    };
    change.or(action)
}

/// The questions already answered, one per row; returns the one to change.
fn answered(ui: &mut egui::Ui, steps: &[Step]) -> Option<usize> {
    if steps.is_empty() {
        return None;
    }
    let mut change = None;
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(if p.dark { p.panel } else { p.surface })
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(3)
        .inner_margin(egui::Margin::symmetric(11, 5))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, step) in steps.iter().enumerate() {
                crate::theme::form_row(ui, 96.0, step.question.topic, |ui| {
                    ui.label(tr(step.answer.title));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.link(egui::RichText::new(tr("Change")).size(12.0)).clicked() {
                            change = Some(i);
                        }
                    });
                });
            }
        });
    ui.add_space(12.0);
    change
}

/// A question and its answers; returns the answer chosen. `current` is the answer given
/// before, when the question is shown again.
fn question(ui: &mut egui::Ui, asked: &Question, current: Option<usize>) -> Option<usize> {
    let p = crate::theme::ui_palette(ui);
    ui.label(egui::RichText::new(tr(asked.text)).font(crate::theme::semibold(16.0)));
    if !asked.hint.is_empty() {
        ui.label(egui::RichText::new(tr(asked.hint)).size(12.5).color(p.text_weak));
    }
    ui.add_space(8.0);
    let choices: Vec<Tile<'_>> = (asked.answers.iter().enumerate())
        .map(|(i, answer)| {
            let selected = current == Some(i);
            Tile { title: answer.title, detail: answer.detail, selected }
        })
        .collect();
    let mut chosen = None;
    tiles(ui, &choices, asked.answers[0].picture.is_some(), |ui, i, size| {
        let clicked = match asked.answers[i].picture {
            Some(picture) => {
                let draw = |painter: &egui::Painter, rect, p, selected| {
                    picture.paint(painter, rect, p, selected);
                };
                choices[i].show(ui, size, Some(&draw)).clicked()
            }
            None => choices[i].show(ui, size, None).clicked(),
        };
        if clicked {
            chosen = Some(i);
        }
    });
    chosen
}

/// Lays out tiles of the same size, with a drawing or not: as many per row as there is room for.
/// `show` draws one, given its number and its size.
fn tiles(
    ui: &mut egui::Ui,
    choices: &[Tile<'_>],
    with_picture: bool,
    mut show: impl FnMut(&mut egui::Ui, usize, egui::Vec2),
) {
    let narrowest = if with_picture { GOAL_TILE } else { TILE };
    let total = ui.available_width();
    let columns = (((total + tile::GAP) / (narrowest + tile::GAP)) as usize).max(1);
    let width = ((total + tile::GAP) / columns as f32 - tile::GAP).floor();
    let size = egui::vec2(width, tile::common_height(ui, choices, width, with_picture));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(tile::GAP, tile::GAP);
        for row in 0..choices.len().div_ceil(columns) {
            ui.horizontal(|ui| {
                for i in (row * columns..choices.len()).take(columns) {
                    show(ui, i, size);
                }
            });
        }
    });
}

/// Buttons at the bottom: start over and guide on the left, what to do next on the right.
fn footer(ui: &mut egui::Ui, app: &App, st: &WhichTest) -> Option<Action> {
    let mut action = None;
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if !st.answers.is_empty() && crate::theme::secondary_button(ui, "Start Over").clicked() {
            action = Some(Action::StartOver);
        }
        if icons::button(ui, Icon::Help, "Guide")
            .on_hover_text(tr("The chapter “Choosing an analysis”, with its decision tables"))
            .clicked()
        {
            action = Some(Action::OpenGuide);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some((label, enabled, what)) = result::next_step(app, st)
                && crate::theme::primary_button_enabled(ui, enabled, label).clicked()
            {
                action = Some(what);
            }
            if crate::theme::secondary_button(ui, "Close").clicked() {
                action = Some(Action::Close);
            }
        });
    });
    action
}

/// Carries out a click; returns `false` when the window closes.
fn act(app: &mut App, st: &mut WhichTest, action: Action) -> bool {
    match action {
        Action::Answer(i) => st.answer(i),
        Action::Change(i) => st.changed = Some(i),
        Action::Choose(i) => st.choice = i,
        Action::StartOver => *st = WhichTest::default(),
        Action::ShowTable(id) => app.cmd(Cmd::Goto(id)),
        Action::OpenAnalysis => {
            if let (Some((advice, answered)), Some((sheet, output))) =
                (st.advice(), app.active_table())
            {
                let mut params =
                    ParamsState::new_analysis(&app.session, advice.analysis, sheet, output);
                advice.apply(&answered, &mut params.params);
                app.ui.dialog = Dialog::Params(Box::new(params));
            }
        }
        Action::CreateTable => {
            if let Some((advice, _)) = st.advice() {
                app.ui.dialog = Dialog::Welcome(Box::new(advice.table.new_table()));
            }
        }
        Action::OpenCalculators => {
            let mut calculators = Calculators::default();
            calculators.calc = Calc::Power;
            app.ui.dialog = Dialog::Calculators(Box::new(calculators));
        }
        Action::OpenGuide => {
            let lang = if app.session.prefs.guide_english { Lang::En } else { Lang::Fr };
            app.ui.dialog = Dialog::Manual(Box::new(GuideState::at(lang, "11")));
        }
        Action::Close => return false,
    }
    true
}
