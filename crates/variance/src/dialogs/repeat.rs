//! Repeat Analyses and Graphs from Another Table: repeats on a data table the
//! analyses and graphs made for another table.

use crate::app::App;
use crate::i18n::tr;
use crate::icons::Icon;
use eframe::egui;
use variance_engine::core::{SheetId, SheetKind};

/// State of the dialog.
pub struct RepeatState {
    /// The data table to analyze and graph.
    target: SheetId,
    /// Analyses and graphs chosen as examples.
    checked: Vec<SheetId>,
    /// Prefix of the names of the new sheets.
    prefix: String,
}

impl RepeatState {
    /// Dialog for the data table `target`.
    pub fn new(target: SheetId) -> Self {
        Self { target, checked: Vec::new(), prefix: String::new() }
    }
}

/// Draws the scrollable tree of example tables and their reusable analyses and graphs.
fn examples_list(
    ui: &mut egui::Ui,
    app: &App,
    st: &mut RepeatState,
    groups: &[(SheetId, Vec<SheetId>)],
) {
    let name =
        |id: SheetId| app.session.project.sheet(id).map_or_else(String::new, |s| s.name.clone());
    egui::Frame::group(ui.style()).show(ui, |ui| {
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .min_scrolled_height(200.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if groups.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            tr("Analyze or graph another table of the same type in this project: its analyses and graphs will be offered here."),
                        )
                        .weak(),
                    );
                }
                for (root, items) in groups {
                    ui.horizontal(|ui| {
                        crate::icons::show(ui, Icon::DataSheet, 15.0);
                        ui.strong(name(*root));
                    });
                    ui.indent(("repeat", *root), |ui| {
                        for &id in items {
                            let icon = match app
                                .session
                                .project
                                .sheet(id)
                                .map(variance_engine::core::Sheet::kind)
                            {
                                Some(SheetKind::Results) => Icon::ResultsSheet,
                                _ => Icon::GraphSheet,
                            };
                            let mut on = st.checked.contains(&id);
                            ui.horizontal(|ui| {
                                crate::icons::show(ui, icon, 15.0);
                                if ui.checkbox(&mut on, name(id)).changed() {
                                    if on {
                                        st.checked.push(id);
                                    } else {
                                        st.checked.retain(|x| *x != id);
                                    }
                                }
                            });
                        }
                    });
                    ui.add_space(4.0);
                }
            });
    });
}

/// Draws the dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut RepeatState) -> bool {
    let mut open = true;
    let mut close = false;
    let target = app.session.project.sheet(st.target).map_or_else(String::new, |s| s.name.clone());
    let groups = app.session.examples_for(st.target);
    crate::theme::dialog("Reuse Analyses and Graphs")
        .resizable(false)
        .default_width(520.0)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_width(500.0);
            ui.label(crate::i18n::tr_args(
                "Analyze and/or graph \"{}\" to match the analyses and graphs of another table:",
                &[&target],
            ));
            ui.add_space(4.0);
            examples_list(ui, app, st, &groups);
            // The analyses whose outputs are used come along.
            let all = app.session.with_parents(&st.checked);
            let count = |kind: SheetKind| {
                all.iter()
                    .filter(|&&id| app.session.project.sheet(id).is_some_and(|s| s.kind() == kind))
                    .count()
            };
            let (analyses, graphs) = (count(SheetKind::Results), count(SheetKind::Graph));
            let a_noun = tr(if analyses == 1 { "analysis" } else { "analyses" });
            let g_noun = tr(if graphs == 1 { "graph" } else { "graphs" });
            ui.label(crate::i18n::tr_args(
                "{} {} and {} {} will be created.",
                &[&analyses, &a_noun, &graphs, &g_noun],
            ));
            ui.horizontal(|ui| {
                ui.label(tr("Name prefix of the new sheets:"));
                ui.add(egui::TextEdit::singleline(&mut st.prefix).desired_width(160.0));
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!st.checked.is_empty(), egui::Button::new("OK")).clicked() {
                    let prefix = st.prefix.clone();
                    match app.session.analyze_like(st.target, &st.checked, &prefix) {
                        Ok((created, errors)) => {
                            let mut msg = crate::i18n::tr_args(
                                "{} sheet(s) created for \"{}\" by example",
                                &[&created.len(), &target],
                            );
                            if !errors.is_empty() {
                                msg.push_str(&crate::i18n::tr_args(
                                    ", not repeated: {}",
                                    &[&errors.join("; ")],
                                ));
                            }
                            app.status(msg);
                            close = true;
                        }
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
