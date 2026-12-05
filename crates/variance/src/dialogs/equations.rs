//! The equations saved in the project: renamed, edited or deleted, with the rules that give
//! the initial values of their parameters.

use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::core::project::UserEquation;

/// Variables of the initial value rules, with what they are.
const VARIABLES: [(&str, &str); 16] = [
    ("XMIN", "smallest X"),
    ("XMAX", "largest X"),
    ("XMID", "middle of the X range"),
    ("XMEAN", "mean of the X values"),
    ("YMIN", "smallest Y"),
    ("YMAX", "largest Y"),
    ("YMID", "middle of the Y range"),
    ("YMEAN", "mean of the Y values"),
    ("XRANGE", "XMAX − XMIN"),
    ("YRANGE", "YMAX − YMIN"),
    ("XATYMID", "X of the point whose Y is closest to YMID"),
    ("YATXMIN", "Y of the point with the smallest X"),
    ("YATXMAX", "Y of the point with the largest X"),
    ("SLOPE", "slope of the straight line through the points"),
    ("INTERCEPT", "intercept of that line"),
    ("N", "number of points"),
];

/// State of the dialog.
#[derive(Default)]
pub struct EquationsState {
    /// Name of the equation edited, as saved (`None`: a new equation).
    original: Option<String>,
    /// Editable display name of the equation.
    name: String,
    /// Equation source code in the Variance expression language.
    source: String,
    /// Rule of the initial value of each parameter (empty: the automatic rule).
    rules: Vec<(String, String)>,
    /// Last message, and whether it is an error.
    message: Option<(bool, String)>,
    /// Equations renamed (former name, new name): the dialog of an analysis that opened this
    /// one follows them.
    pub renamed: Vec<(String, String)>,
}

impl EquationsState {
    /// Dialog opened on the saved equation `name`, or on the first one.
    pub fn new(app: &App, name: Option<&str>) -> Self {
        let mut st = Self::default();
        let equations = &app.session.project.equations;
        let eq = name
            .and_then(|n| equations.iter().find(|e| e.name.eq_ignore_ascii_case(n)))
            .or_else(|| equations.first());
        if let Some(e) = eq {
            st.load(e);
        }
        st
    }

    /// Loads an equation's name, expression, and initial-value rules into the editor.
    fn load(&mut self, e: &UserEquation) {
        self.original = Some(e.name.clone());
        self.name = e.name.clone();
        self.source = e.source.clone();
        self.rules = e.initial_rules.clone();
    }

    /// Clears all editor fields to author a new equation.
    fn clear(&mut self) {
        self.original = None;
        self.name.clear();
        self.source.clear();
        self.rules.clear();
    }

    /// The equation as saved in the project.
    fn saved<'a>(&self, app: &'a App) -> Option<&'a UserEquation> {
        let o = self.original.as_ref()?;
        app.session.project.equations.iter().find(|e| e.name == *o)
    }

    /// Changes not saved yet.
    fn modified(&self, app: &App) -> bool {
        let rules = |r: &[(String, String)]| -> Vec<(String, String)> {
            r.iter()
                .filter(|(_, v)| !v.trim().is_empty())
                .map(|(p, v)| (p.to_ascii_lowercase(), v.trim().to_string()))
                .collect()
        };
        match self.saved(app) {
            None => !self.name.trim().is_empty() || !self.source.trim().is_empty(),
            Some(e) => {
                e.name != self.name.trim()
                    || e.source != self.source.trim()
                    || rules(&e.initial_rules) != rules(&self.rules)
            }
        }
    }

    /// Rule of a parameter (added, empty, when it has none).
    fn rule_mut(&mut self, parameter: &str) -> &mut String {
        let i = if let Some(i) =
            self.rules.iter().position(|(p, _)| p.eq_ignore_ascii_case(parameter))
        {
            i
        } else {
            self.rules.push((parameter.to_string(), String::new()));
            self.rules.len() - 1
        };
        &mut self.rules[i].1
    }

    /// Persists the current equation edits into the project and records any rename.
    fn save(&mut self, app: &mut App) {
        let edited = UserEquation {
            name: self.name.trim().to_string(),
            source: self.source.clone(),
            initial_rules: self.rules.clone(),
        };
        let original = self.saved(app).map(|e| e.name.clone());
        match app.session.put_equation(original.as_deref(), &edited) {
            Ok(()) => {
                let name = self.name.trim().to_string();
                if let Some(o) = original.filter(|o| *o != name) {
                    self.renamed.push((o, name.clone()));
                }
                if let Some(e) =
                    app.session.project.equations.iter().find(|e| e.name == name).cloned()
                {
                    self.load(&e);
                }
                let users = app.session.equation_users(&name).len();
                let note = match users {
                    0 => String::new(),
                    1 => tr(", the analysis that uses it was recomputed").into_owned(),
                    n => {
                        crate::i18n::tr_args(", the {} analyses that use it were recomputed", &[&n])
                    }
                };
                self.message = Some((
                    false,
                    format!(
                        "{}{note}",
                        crate::i18n::tr_args("\"{}\" saved in the project", &[&name])
                    ),
                ));
            }
            Err(e) => self.message = Some((true, e.to_string())),
        }
    }
}

/// Draws the dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut EquationsState) -> bool {
    let mut open = true;
    let mut close = false;
    crate::theme::dialog("Custom Equations")
        .resizable(false)
        .default_width(760.0)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(
                    tr("Equations saved in this project, offered under \"Custom equations\" by the curve fitting analyses."),
                )
                .weak(),
            );
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| list(ui, app, st));
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.set_width(520.0);
                    editor(ui, app, st);
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(tr("Close")).clicked() {
                    close = true;
                }
                if st.modified(app) {
                    ui.label(egui::RichText::new(tr("Changes not saved")).weak().italics());
                }
            });
        });
    open && !close
}

/// List of the saved equations, with New and Delete.
fn list(ui: &mut egui::Ui, app: &mut App, st: &mut EquationsState) {
    ui.vertical(|ui| {
        ui.set_width(190.0);
        ui.set_min_height(380.0);
        ui.strong(tr("Saved in this project"));
        ui.add_space(2.0);
        let equations = app.session.project.equations.clone();
        egui::ScrollArea::vertical()
            .id_salt("eq_list")
            .max_height(320.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if equations.is_empty() {
                    ui.label(egui::RichText::new(tr("No equation saved yet.")).weak());
                }
                for e in &equations {
                    let selected = st.original.as_deref() == Some(e.name.as_str());
                    if ui.selectable_label(selected, &e.name).clicked() && !selected {
                        st.load(e);
                        st.message = None;
                    }
                }
            });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(tr("New")).on_hover_text(tr("Write a new equation")).clicked() {
                st.clear();
                st.message = None;
            }
            let saved = st.saved(app).map(|e| e.name.clone());
            if ui
                .add_enabled(saved.is_some(), egui::Button::new(tr("Delete")))
                .on_hover_text(tr(
                    "Remove this equation from the project (Edit › Undo brings it back)",
                ))
                .clicked()
                && let Some(name) = saved
            {
                match app.session.delete_equation(&name) {
                    Ok(()) => {
                        match app.session.project.equations.first().cloned() {
                            Some(e) => st.load(&e),
                            None => st.clear(),
                        }
                        st.message =
                            Some((false, crate::i18n::tr_args("\"{}\" deleted", &[&name])));
                    }
                    Err(e) => st.message = Some((true, e.to_string())),
                }
            }
        });
    });
}

/// Name, text and initial value rules of the equation edited.
fn editor(ui: &mut egui::Ui, app: &mut App, st: &mut EquationsState) {
    egui::Grid::new("eq_head").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Name:"));
        ui.add(
            egui::TextEdit::singleline(&mut st.name)
                .hint_text(tr("name of the equation"))
                .desired_width(320.0),
        );
        ui.end_row();
    });
    ui.add_space(4.0);
    ui.label(tr("Equation:"));
    ui.add(
        egui::TextEdit::multiline(&mut st.source)
            .code_editor()
            .hint_text("Y = Bottom + (Top - Bottom)*exp(-K*X)")
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    );
    let parameters = variance_engine::analysis::equation_parameters(&st.source);
    match &parameters {
        _ if st.source.trim().is_empty() => {}
        Ok(p) => {
            ui.label(
                egui::RichText::new(crate::i18n::tr_args("Parameters: {}", &[&p.join(", ")]))
                    .weak(),
            );
        }
        Err(e) => {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
    }
    ui.add_space(8.0);
    initial_rules_section(ui, st, &parameters.unwrap_or_default());
    editor_footer(ui, app, st);
}

/// Editable per-parameter initial value rules and variable reference grid.
fn initial_rules_section(ui: &mut egui::Ui, st: &mut EquationsState, parameters: &[String]) {
    ui.strong(tr("Initial values"));
    ui.label(
        egui::RichText::new(
            tr("Each fit starts from values computed from the data of each data set. Write a rule to replace the automatic one: a number, or an expression of the variables below (0.5*YMAX, XATYMID…)."),
        )
        .weak(),
    );
    if parameters.is_empty() {
        ui.label(
            egui::RichText::new(tr("(the parameters of the equation are listed here)")).weak(),
        );
    }
    egui::ScrollArea::vertical()
        .id_salt("eq_rules")
        .max_height(170.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            // Two columns: in a grid, only the last column gets the width the field asks for.
            egui::Grid::new("eq_rules_grid").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                for p in parameters {
                    ui.label(egui::RichText::new(p).strong());
                    let auto = variance_engine::analysis::automatic_initial_rule(p);
                    ui.horizontal(|ui| {
                        let rule = st.rule_mut(p);
                        ui.add(
                            egui::TextEdit::singleline(rule)
                                .hint_text(crate::i18n::tr_args("automatic: {}", &[&auto]))
                                .desired_width(240.0),
                        );
                        let rule = rule.trim().to_string();
                        if !rule.is_empty() {
                            match variance_engine::analysis::equations::check_rule(&rule) {
                                Ok(()) => {
                                    ui.label(
                                        egui::RichText::new("✔")
                                            .color(egui::Color32::from_rgb(46, 160, 67)),
                                    );
                                }
                                Err(e) => {
                                    ui.colored_label(ui.visuals().error_fg_color, "⚠")
                                        .on_hover_text(e);
                                }
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        });
    egui::CollapsingHeader::new(tr("Variables of the rules")).id_salt("eq_vars").show(ui, |ui| {
        egui::Grid::new("eq_vars_grid").num_columns(4).spacing([10.0, 2.0]).show(ui, |ui| {
            for pair in VARIABLES.chunks(2) {
                for (v, what) in pair {
                    ui.monospace(*v);
                    ui.label(egui::RichText::new(tr(what)).weak());
                }
                ui.end_row();
            }
        });
    });
}

/// Usage list, Save/Revert buttons, and status feedback line for the equation editor.
fn editor_footer(ui: &mut egui::Ui, app: &mut App, st: &mut EquationsState) {
    if let Some(name) = st.saved(app).map(|e| e.name.clone()) {
        let users: Vec<String> = app
            .session
            .equation_users(&name)
            .into_iter()
            .filter_map(|id| app.session.project.sheet(id).map(|s| s.name.clone()))
            .collect();
        if !users.is_empty() {
            ui.label(
                egui::RichText::new(crate::i18n::tr_args("Used by: {}", &[&users.join(", ")]))
                    .weak(),
            );
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let modified = st.modified(app);
        let can_save = modified && !st.name.trim().is_empty() && !st.source.trim().is_empty();
        let label = if st.saved(app).is_some() { "Save Changes" } else { "Save in Project" };
        if ui.add_enabled(can_save, egui::Button::new(tr(label))).clicked() {
            st.save(app);
        }
        let saved = st.saved(app).cloned();
        if ui
            .add_enabled(modified && saved.is_some(), egui::Button::new(tr("Revert")))
            .on_hover_text(tr("Go back to the equation as saved"))
            .clicked()
            && let Some(e) = saved
        {
            st.load(&e);
            st.message = None;
        }
    });
    if let Some((error, text)) = &st.message {
        let color =
            if *error { ui.visuals().error_fg_color } else { egui::Color32::from_rgb(46, 160, 67) };
        ui.colored_label(color, text);
    }
}
