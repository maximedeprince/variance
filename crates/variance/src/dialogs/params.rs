//! Analysis parameter dialogs, generated from the declarative parameter schemas.

use super::equations::{self, EquationsState};
use crate::app::App;
use crate::i18n::tr;
use eframe::egui;
use variance_engine::Session;
use variance_engine::analysis::equations as eq_lib;
use variance_engine::analysis::spec::{ParamKind, ParamSpec};
use variance_engine::core::{ParamSet, ParamValue, SheetId};

/// What the dialog will do on OK.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// Create a new results sheet.
    New {
        /// Input sheet.
        input: SheetId,
        /// Output table of the input (when the input is a results sheet).
        output: Option<usize>,
    },
    /// Change an existing analysis.
    Edit(SheetId),
}

/// Dialog state.
pub struct ParamsState {
    /// Analysis identifier.
    pub analysis: &'static str,
    /// Target.
    pub target: Target,
    /// Parameter values.
    pub params: ParamSet,
    /// Data sets analysed.
    pub datasets: Vec<bool>,
    /// Names of the data sets.
    pub names: Vec<String>,
    /// Active tab.
    pub tab: String,
    /// Filter of the equation list.
    pub filter: String,
    /// "Save as the default for new analyses".
    pub make_default: bool,
    /// Name under which the custom equation is saved in the project.
    pub equation_name: String,
    /// The dialog of the saved equations, opened from this one.
    pub equations: Option<Box<EquationsState>>,
}

impl ParamsState {
    /// Dialog for a new analysis.
    pub fn new_analysis(
        s: &Session,
        analysis: &'static str,
        input: SheetId,
        output: Option<usize>,
    ) -> Self {
        let def = variance_engine::analysis::find(analysis);
        let names: Vec<String> = s
            .project
            .table(input, output)
            .map(|t| t.datasets.iter().map(|d| d.title.clone()).collect())
            .unwrap_or_default();
        let used: Vec<usize> = s
            .project
            .table(input, output)
            .map(variance_engine::core::DataTable::used_datasets)
            .unwrap_or_default();
        let datasets = (0..names.len()).map(|i| used.is_empty() || used.contains(&i)).collect();
        Self {
            analysis,
            target: Target::New { input, output },
            params: {
                // Digits and P value style of the Analysis preferences, then the choices made
                // the default for this analysis.
                let mut p = def
                    .map(variance_engine::analysis::AnalysisDef::default_params)
                    .unwrap_or_default();
                p.set_f64("digits", s.prefs.digits as f64);
                p.set_str("p_style", s.prefs.p_style.key());
                if let Some((_, saved)) =
                    s.prefs.analysis_defaults.iter().find(|(a, _)| a == analysis)
                {
                    for (k, v) in &saved.0 {
                        p.0.insert(k.clone(), v.clone());
                    }
                }
                // Choices that depend on the table (variables of Extract and Rearrange).
                if let Some(t) = s.project.table(input, output) {
                    for (k, v) in variance_engine::analysis::table_defaults(analysis, t) {
                        p.set_f64(k, v);
                    }
                }
                p
            },
            datasets,
            names,
            tab: String::new(),
            filter: String::new(),
            make_default: false,
            equation_name: String::new(),
            equations: None,
        }
    }

    /// Dialog to edit an existing analysis.
    pub fn edit(s: &Session, id: SheetId) -> Option<Self> {
        let rs = s.project.sheet(id)?.as_results()?.clone();
        let def = variance_engine::analysis::find(&rs.analysis)?;
        let names: Vec<String> = s
            .project
            .table(rs.input, rs.input_output)
            .map(|t| t.datasets.iter().map(|d| d.title.clone()).collect())
            .unwrap_or_default();
        let datasets =
            (0..names.len()).map(|i| rs.datasets.is_empty() || rs.datasets.contains(&i)).collect();
        Some(Self {
            analysis: def.id,
            target: Target::Edit(id),
            params: def.default_params().merged(&rs.params),
            datasets,
            names,
            tab: String::new(),
            filter: String::new(),
            make_default: false,
            equation_name: String::new(),
            equations: None,
        })
    }
}

/// Filterable list of custom and built-in equations for curve-fitting parameters.
fn equation_picker(ui: &mut egui::Ui, value: &mut String, filter: &mut String, user: &[String]) {
    let p = crate::theme::ui_palette(ui);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Search")).color(p.text_weak));
        ui.add(
            egui::TextEdit::singleline(filter)
                .hint_text(tr("Filter equations…"))
                .desired_width((ui.available_width() - 12.0).max(160.0)),
        );
    });
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Selected:")).color(p.text_weak));
        ui.label(egui::RichText::new(tr(value.as_str())).font(crate::theme::semibold(13.0)));
    });
    ui.add_space(2.0);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.set_min_width((ui.available_width() - 12.0).max(200.0));
            egui::ScrollArea::vertical()
                .max_height(198.0)
                .auto_shrink([false, false])
                .id_salt("eq_list")
                .show(ui, |ui| {
                    crate::theme::clean_list_style(ui);
                    let f = filter.to_lowercase();
                    if !user.is_empty() {
                        egui::CollapsingHeader::new(tr("Custom equations"))
                            .default_open(true)
                            .show(ui, |ui| {
                                for u in user {
                                    if ui.selectable_label(value == u, u).clicked() {
                                        *value = u.clone();
                                    }
                                }
                            });
                    }
                    for fam in eq_lib::families() {
                        let items: Vec<&eq_lib::LibEquation> = eq_lib::LIBRARY
                            .iter()
                            .filter(|e| {
                                // The filter matches the English and the displayed names.
                                e.family == fam
                                    && (f.is_empty()
                                        || e.name.to_lowercase().contains(&f)
                                        || tr(e.name).to_lowercase().contains(&f)
                                        || fam.to_lowercase().contains(&f)
                                        || tr(fam).to_lowercase().contains(&f))
                            })
                            .collect();
                        if items.is_empty() {
                            continue;
                        }
                        let open = !f.is_empty() || items.iter().any(|e| e.name == value.as_str());
                        egui::CollapsingHeader::new(tr(fam)).id_salt(fam).default_open(open).show(
                            ui,
                            |ui| {
                                for e in items {
                                    if ui
                                        .selectable_label(value == e.name, tr(e.name))
                                        .on_hover_text(e.source)
                                        .clicked()
                                    {
                                        *value = e.name.to_string();
                                    }
                                }
                            },
                        );
                    }
                });
        });
    if let Some(e) = eq_lib::find(value) {
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(p.faint)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(2)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 12.0).max(180.0));
                ui.label(egui::RichText::new(e.source).monospace().size(12.0));
            });
    }
}

/// Renders a single choice (radio group or combo box) parameter control.
fn choice_widget(
    ui: &mut egui::Ui,
    spec: &ParamSpec,
    params: &mut ParamSet,
    default: &str,
    options: &[(&str, &str)],
) {
    let key = spec.key;
    ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
    let cur = params.str(key, default).to_string();
    if options.len() <= 4 {
        for (k, label) in options {
            if ui.radio(cur == *k, tr(label)).clicked() {
                params.set_str(key, k);
            }
        }
    } else {
        let text = options.iter().find(|(k, _)| *k == cur).map_or(cur.as_str(), |(_, l)| l);
        crate::theme::combo_box(key).selected_text(tr(text)).width(360.0).show_ui(ui, |ui| {
            for (k, label) in options {
                if ui.selectable_label(cur == *k, tr(label)).clicked() {
                    params.set_str(key, k);
                }
            }
        });
    }
}

/// Renders a multi-select dataset checkbox parameter control.
fn datasets_widget(ui: &mut egui::Ui, spec: &ParamSpec, params: &mut ParamSet, names: &[String]) {
    let key = spec.key;
    ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
    let mut sel: Vec<f64> = params.numbers(key);
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for (i, n) in names.iter().enumerate() {
            let mut on = sel.contains(&(i as f64));
            if ui.checkbox(&mut on, n).changed() {
                changed = true;
                if on {
                    sel.push(i as f64);
                } else {
                    sel.retain(|v| *v != i as f64);
                }
            }
        }
    });
    if changed {
        sel.sort_by(f64::total_cmp);
        params.set(key, ParamValue::Numbers(sel));
    }
    if !spec.help.is_empty() {
        ui.label(egui::RichText::new(tr(spec.help)).small().weak());
    }
}

/// Renders one parameter widget according to its declarative [`ParamSpec`].
fn widget(
    ui: &mut egui::Ui,
    spec: &ParamSpec,
    params: &mut ParamSet,
    names: &[String],
    filter: &mut String,
    user_eq: &[String],
) {
    let key = spec.key;
    match &spec.kind {
        ParamKind::Bool(d) => {
            let mut v = params.bool(key, *d);
            if ui.checkbox(&mut v, tr(spec.label)).on_hover_text(tr(spec.help)).changed() {
                params.set_bool(key, v);
            }
        }
        ParamKind::Number { default, min, max } => {
            ui.horizontal(|ui| {
                ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
                let mut v = params.f64(key, *default);
                let speed = ((max - min).abs().min(1e6) / 1000.0).max(1e-4);
                if ui.add(egui::DragValue::new(&mut v).speed(speed).range(*min..=*max)).changed() {
                    params.set_f64(key, v);
                }
            });
        }
        ParamKind::Integer { default, min, max } => {
            ui.horizontal(|ui| {
                ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
                let mut v = params.f64(key, *default as f64) as i64;
                if ui.add(egui::DragValue::new(&mut v).range(*min..=*max)).changed() {
                    params.set_f64(key, v as f64);
                }
            });
        }
        ParamKind::Choice { default, options } => choice_widget(ui, spec, params, default, options),
        ParamKind::Text(d) => {
            ui.horizontal(|ui| {
                ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
                let mut v = params.str(key, d).to_string();
                if ui.text_edit_singleline(&mut v).changed() {
                    params.set_str(key, &v);
                }
            });
        }
        ParamKind::MultiText(d) => {
            ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
            let mut v = params.str(key, d).to_string();
            if ui
                .add(
                    egui::TextEdit::multiline(&mut v)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                )
                .changed()
            {
                params.set_str(key, &v);
            }
            if !spec.help.is_empty() {
                ui.label(egui::RichText::new(tr(spec.help)).small().weak());
            }
        }
        ParamKind::Dataset(d) => {
            ui.horizontal(|ui| {
                ui.label(tr(spec.label)).on_hover_text(tr(spec.help));
                let cur = params.usize(key, *d);
                let text = names.get(cur).cloned().unwrap_or_else(|| format!("#{}", cur + 1));
                crate::theme::combo_box(key).selected_text(text).show_ui(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        if ui.selectable_label(cur == i, n).clicked() {
                            params.set_f64(key, i as f64);
                        }
                    }
                });
            });
        }
        ParamKind::Datasets => datasets_widget(ui, spec, params, names),
        ParamKind::Equation(d) => {
            crate::theme::section_label(ui, spec.label);
            ui.add_space(3.0);
            let mut v = params.str(key, d).to_string();
            equation_picker(ui, &mut v, filter, user_eq);
            params.set_str(key, &v);
        }
    }
}

/// Saves the custom equation in the project, under a name; it is then chosen in the
/// equation list (under "Custom equations") and the text field is emptied.
fn save_equation_row(ui: &mut egui::Ui, app: &mut App, st: &mut ParamsState) {
    let source = st.params.str("custom_equation", "").trim().to_string();
    if source.is_empty() {
        return;
    }
    ui.horizontal(|ui| {
        ui.label(tr("Save in the project as"));
        ui.add(
            egui::TextEdit::singleline(&mut st.equation_name)
                .hint_text(tr("equation name"))
                .desired_width(200.0),
        );
        let named = !st.equation_name.trim().is_empty();
        if ui
            .add_enabled(named, egui::Button::new(tr("Save equation")))
            .on_hover_text(tr("Offered from now on under \"Custom equations\" in this project"))
            .clicked()
        {
            let name = st.equation_name.trim().to_string();
            match app.session.save_equation(&name, &source) {
                Ok(()) => {
                    st.params.set_str("equation", &name);
                    st.params.set_str("custom_equation", "");
                    app.status(crate::i18n::tr_args(
                        "Equation \"{}\" saved in the project",
                        &[&name],
                    ));
                }
                Err(e) => app.status(e.to_string()),
            }
        }
    });
}

/// Renders the scrollable body of either the Data sets tab or the active parameter tab.
fn params_body(ui: &mut egui::Ui, app: &mut App, st: &mut ParamsState, schema: &[ParamSpec]) {
    let user_eq: Vec<String> =
        app.session.project.equations.iter().map(|e| e.name.clone()).collect();
    egui::ScrollArea::vertical().max_height(418.0).show(ui, |ui| {
        if st.tab == "Data sets" {
            crate::theme::section_label(ui, "Data sets to analyze");
            ui.add_space(4.0);
            for (i, n) in st.names.iter().enumerate() {
                ui.checkbox(&mut st.datasets[i], n);
            }
            return;
        }
        let tab = st.tab.clone();
        for s in schema.iter().filter(|s| s.tab == tab) {
            // Options that do not apply with the other choices are greyed out.
            let enabled = !s.is_disabled(&st.params);
            ui.add_enabled_ui(enabled, |ui| {
                widget(ui, s, &mut st.params, &st.names, &mut st.filter, &user_eq);
            });
            if s.key == "custom_equation" {
                save_equation_row(ui, app, st);
            }
            if s.key == "equation" && matches!(s.kind, ParamKind::Equation(_)) {
                ui.add_space(4.0);
                let label = if app.session.project.equations.is_empty() {
                    "Saved equations…"
                } else {
                    "Manage saved equations…"
                };
                if crate::theme::secondary_button(ui, label)
                    .on_hover_text(tr("Rename, edit or delete the equations saved in this project, and set the initial values of their parameters"))
                    .clicked()
                {
                    let current = st.params.str("equation", "").to_string();
                    st.equations = Some(Box::new(EquationsState::new(app, Some(&current))));
                }
            }
            ui.add_space(4.0);
        }
    });
}

/// Commits the configured analysis parameters, optionally saving them as defaults.
fn apply_params(app: &mut App, st: &ParamsState, schema: &[ParamSpec]) -> bool {
    let datasets: Vec<usize> =
        st.datasets.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i).collect();
    let datasets = if datasets.len() == st.datasets.len() { Vec::new() } else { datasets };
    let res = match &st.target {
        Target::New { input, output } => app
            .session
            .add_analysis(st.analysis, *input, *output, &datasets, &st.params)
            .map(|_| ()),
        Target::Edit(id) => app.session.set_params(*id, st.params.clone(), Some(datasets)),
    };
    if st.make_default {
        // Every choice but those naming data sets of this table.
        let mut saved = st.params.clone();
        for spec in schema {
            if matches!(spec.kind, ParamKind::Dataset(_) | ParamKind::Datasets) {
                saved.0.remove(spec.key);
            }
        }
        saved.0.remove("auto_seed");
        let prefs = &mut app.session.prefs;
        prefs.analysis_defaults.retain(|(a, _)| a != st.analysis);
        prefs.analysis_defaults.push((st.analysis.to_string(), saved));
        crate::prefs_store::save(&app.session.prefs);
    }
    match res {
        Ok(()) => {
            // Remembered at the top of Analyze Data and of the Analyze menu.
            if matches!(st.target, Target::New { .. }) {
                app.session.prefs.add_recent_analysis(st.analysis);
                crate::prefs_store::save(&app.session.prefs);
            }
            app.ui.results_tab = 0;
            true
        }
        Err(e) => {
            app.status(e.to_string());
            false
        }
    }
}

/// Renders one section entry in the vertical navigation rail of the analysis settings dialog.
fn nav_rail_item(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let p = crate::theme::ui_palette(ui);
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 27.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            painter.rect_filled(rect, 2.0, p.selection);
            let bar = egui::Rect::from_min_size(
                rect.left_top() + egui::vec2(0.0, 4.0),
                egui::vec2(2.0, rect.height() - 8.0),
            );
            painter.rect_filled(bar, 0.5, p.accent);
        } else if resp.hovered() {
            painter.rect_filled(rect, 2.0, p.hover);
        }
        let font =
            if active { crate::theme::semibold(12.5) } else { egui::FontId::proportional(12.5) };
        let color = if active || resp.hovered() { p.text } else { p.text_weak };
        painter.text(
            egui::pos2(rect.left() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            tr(label),
            font,
            color,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Renders the fixed left vertical navigation rail of the analysis settings dialog.
fn params_rail(ui: &mut egui::Ui, tabs: &[&str], active: &mut String, body_h: f32) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.panel)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(2)
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(142.0);
                ui.set_min_height(body_h);
                egui::ScrollArea::vertical()
                    .id_salt("params_rail")
                    .max_height(body_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for t in tabs {
                                if nav_rail_item(ui, t, active == *t).clicked() {
                                    *active = (*t).to_string();
                                }
                            }
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                            if nav_rail_item(ui, "Data sets", active == "Data sets").clicked() {
                                *active = "Data sets".into();
                            }
                        });
                    });
            });
        });
}

/// Draws the dialog. Returns true when it must be closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut ParamsState) -> bool {
    let Some(def) = variance_engine::analysis::find(st.analysis) else { return true };
    let schema = def.schema();
    let mut tabs: Vec<&str> = Vec::new();
    for s in &schema {
        if !tabs.contains(&s.tab) {
            tabs.push(s.tab);
        }
    }
    if st.tab.is_empty() || (st.tab != "Data sets" && !tabs.contains(&st.tab.as_str())) {
        st.tab = tabs.first().copied().unwrap_or("Options").to_string();
    }
    let mut close = false;
    let mut open = true;
    crate::theme::dialog(format!("{} - Settings", def.name))
        .resizable(true)
        .default_width(700.0)
        .default_height(545.0)
        .open(&mut open)
        .show(ctx, |ui| {
            let p = crate::theme::ui_palette(ui);
            ui.label(egui::RichText::new(tr(def.description)).size(12.5).color(p.text_weak));
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            let body_h = 418.0;
            ui.horizontal_top(|ui| {
                params_rail(ui, &tabs, &mut st.tab, body_h);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.set_min_width((ui.available_width() - 4.0).max(320.0));
                    params_body(ui, app, st, &schema);
                });
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if crate::theme::secondary_button(ui, "Defaults")
                    .on_hover_text(tr("Restore the default parameters"))
                    .clicked()
                {
                    st.params = def.default_params();
                }
                ui.add_space(4.0);
                ui.checkbox(&mut st.make_default, tr("Save as default"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::primary_button(ui, "OK").clicked()
                        && apply_params(app, st, &schema)
                    {
                        close = true;
                    }
                    if crate::theme::secondary_button(ui, "Cancel").clicked() {
                        close = true;
                    }
                });
            });
        });
    // The dialog of the saved equations, above this one: the equations renamed there stay
    // chosen here.
    let mut close_equations = false;
    if let Some(es) = st.equations.as_mut() {
        close_equations = !equations::show(ctx, app, es);
        let renamed: Vec<(String, String)> = es.renamed.drain(..).collect();
        for (old, new) in renamed {
            for key in ["equation", "equation2"] {
                if st.params.str(key, "").eq_ignore_ascii_case(&old) {
                    st.params.set_str(key, &new);
                }
            }
        }
    }
    if close_equations {
        st.equations = None;
    }
    close || !open
}
