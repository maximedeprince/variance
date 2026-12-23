//! "Check in Python" dialog: verify a results sheet directly inside Variance by running Python
//! (`NumPy` / `SciPy`) in the background, open the generated `.py` script in an editor, or save
//! the script and companion `.csv` data file for archiving and supplementary materials.

use super::{RUNS_PROGRAMS, check_in_browser_notice, window};
use crate::app::{App, clipboard_newlines, decimal_text};
use crate::i18n::tr;
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use variance_engine::core::{SheetContent, SheetId};
use variance_engine::system::{
    PyCheckRun, RComparisonRow, find_python, open_path, python_label, run_python_script,
};
use variance_engine::{EngineResult, Session};

/// Active tab inside the Check in Python dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ViewTab {
    /// Side-by-side Variance vs. Python comparison table.
    #[default]
    Comparison,
    /// Raw stdout and stderr from Python.
    Output,
    /// Generated commented `.py` verification script.
    Script,
}

/// Execution state of the background Python verification run.
enum RunPhase {
    /// Not run yet in this dialog session.
    Idle,
    /// Running Python on a worker thread.
    Running(mpsc::Receiver<Result<PyCheckRun, String>>),
    /// Finished executing Python.
    Done(PyCheckRun),
    /// Failed before or while spawning Python.
    Failed(String),
}

/// State of the Check in Python dialog.
pub struct CheckInPythonState {
    sheet: SheetId,
    sheet_name: String,
    analysis_name: String,
    input_name: String,
    script_file: String,
    script_preview: String,
    python: Option<(PathBuf, String)>,
    temp_files: Option<(PathBuf, PathBuf)>,
    phase: RunPhase,
    tab: ViewTab,
    feedback: Option<String>,
}

impl CheckInPythonState {
    /// Validates that results sheet `id` is covered by Python export and prepares its script
    /// preview plus detected local Python 3 interpreter.
    ///
    /// # Errors
    ///
    /// Returns an engine error explaining why `id` cannot be verified in Python.
    pub fn prepare(session: &Session, id: SheetId) -> EngineResult<Self> {
        let sheet = session.project.get(id)?;
        let stem = variance_engine::safe_file_name(&sheet.name);
        let script_file = format!("{stem}.py");
        let export = session.prepare_python_export(id, &script_file)?;
        let (analysis_name, input_name) = match &sheet.content {
            SheetContent::Results(r) => {
                let analysis = variance_engine::analysis::find(&r.analysis)
                    .map_or_else(|| r.analysis.clone(), |d| tr(d.name).into_owned());
                let input =
                    session.project.sheet(r.input).map_or_else(String::new, |s| s.name.clone());
                (analysis, input)
            }
            _ => (String::new(), String::new()),
        };
        let python = if cfg!(test) {
            None
        } else {
            find_python().map(|p| {
                let lbl = python_label(&p);
                (p, lbl)
            })
        };
        Ok(Self {
            sheet: id,
            sheet_name: sheet.name.clone(),
            analysis_name,
            input_name,
            script_file,
            script_preview: export.script,
            python,
            temp_files: None,
            phase: RunPhase::Idle,
            tab: ViewTab::Script,
            feedback: None,
        })
    }

    /// Ensures temp `.py` and `.csv` exist and returns their paths.
    fn ensure_temp_files(&mut self, session: &Session) -> EngineResult<(PathBuf, PathBuf)> {
        if let Some((ref s, ref d)) = self.temp_files
            && s.exists()
            && d.exists()
        {
            return Ok((s.clone(), d.clone()));
        }
        let pair = session.export_python_to_temp(self.sheet)?;
        self.temp_files = Some(pair.clone());
        Ok(pair)
    }

    /// Launches Python on a background thread and wakes `ctx` once finished.
    fn start_run(&mut self, ctx: &egui::Context, session: &Session) {
        let Some((python, _)) = self.python.clone() else {
            self.phase = RunPhase::Failed(
                tr("Python 3 was not found on this machine. Install Python 3 (with numpy and scipy) \
                 or set VARIANCE_PYTHON.")
                    .into_owned(),
            );
            return;
        };
        let (script_path, data_path) = match self.ensure_temp_files(session) {
            Ok(pair) => pair,
            Err(e) => {
                self.phase = RunPhase::Failed(e.to_string());
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let result = run_python_script(&python, &script_path, &data_path)
                .map_err(|e| crate::i18n::tr_args("Could not start Python: {}", &[&e]));
            let _ = tx.send(result);
            repaint.request_repaint();
        });
        self.phase = RunPhase::Running(rx);
        self.feedback = None;
    }

    /// Polls the background verification channel.
    fn poll_run(&mut self, ctx: &egui::Context) {
        let finished = match &self.phase {
            RunPhase::Running(rx) => match rx.try_recv() {
                Ok(res) => Some(res),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(80));
                    None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(tr("The background Python verification thread stopped unexpectedly.")
                        .into_owned()))
                }
            },
            _ => None,
        };
        if let Some(res) = finished {
            match res {
                Ok(run) => {
                    self.tab =
                        if run.rows.is_empty() { ViewTab::Output } else { ViewTab::Comparison };
                    self.phase = RunPhase::Done(run);
                }
                Err(msg) => self.phase = RunPhase::Failed(msg),
            }
        }
    }
}

/// Renders the Check in Python dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut CheckInPythonState) -> bool {
    st.poll_run(ctx);
    let mut open = true;
    let mut close = false;
    window("Check in Python")
        .default_width(680.0)
        .min_width(540.0)
        .default_height(500.0)
        .open(&mut open)
        .show(ctx, |ui| {
            header_bar(ui, st);
            ui.add_space(6.0);
            action_bar(ctx, ui, app, st);
            script_language(ui, app, st);
            if !RUNS_PROGRAMS {
                ui.add_space(6.0);
                check_in_browser_notice(
                    ui,
                    "In the browser, save the script and its data, then run them in Python \
                     yourself. The desktop version of Variance does it for you: if Python is \
                     installed with numpy and scipy, it runs the script in the background and \
                     shows the comparison in this window.",
                );
            } else if st.python.is_none() {
                ui.add_space(6.0);
                missing_python_banner(ui);
            }
            if let Some(msg) = &st.feedback {
                ui.add_space(4.0);
                let p = crate::theme::ui_palette(ui);
                ui.label(egui::RichText::new(msg).size(12.0).color(p.text_weak));
            }
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            content_area(ctx, ui, app, st);
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::secondary_button(ui, "Close").clicked() {
                        close = true;
                    }
                });
            });
        });
    open && !close
}

/// Header showing sheet title, analysed table name, and Python detection badge.
fn header_bar(ui: &mut egui::Ui, st: &CheckInPythonState) {
    let p = crate::theme::ui_palette(ui);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let heading = if st.analysis_name.is_empty()
                || st.sheet_name.to_lowercase().contains(&st.analysis_name.to_lowercase())
            {
                st.sheet_name.clone()
            } else {
                format!("{} - {}", st.sheet_name, st.analysis_name)
            };
            ui.label(egui::RichText::new(heading).font(crate::theme::semibold(14.0)).color(p.text));
            if !st.input_name.is_empty() {
                let data_line = format!("Analysed data: {}", st.input_name);
                ui.label(
                    egui::RichText::new(tr(&data_line).as_ref()).size(12.0).color(p.text_weak),
                );
            }
        });
        if !RUNS_PROGRAMS {
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, color, tip) = match &st.python {
                Some((path, ver)) => (
                    tr(&format!("Python detected: {ver}")).into_owned(),
                    p.green,
                    path.display().to_string(),
                ),
                None => (
                    tr("Python not detected").into_owned(),
                    p.warning,
                    tr("Install Python 3 with numpy and scipy, or set VARIANCE_PYTHON")
                        .into_owned(),
                ),
            };
            egui::Frame::new()
                .fill(p.faint)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(label).size(11.5).color(color)).on_hover_text(tip);
                });
        });
    });
}

/// Primary actions: Run in Python now, Open script, Save script & data.
fn action_bar(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut App, st: &mut CheckInPythonState) {
    if !RUNS_PROGRAMS {
        if crate::theme::primary_button(ui, "Save script & data…").clicked() {
            save_script_and_data(app, st);
        }
        return;
    }
    let running = matches!(st.phase, RunPhase::Running(_));
    let has_py = st.python.is_some();
    let run_label = if running {
        "Running in Python…"
    } else if matches!(st.phase, RunPhase::Done(_)) {
        "Run in Python again"
    } else {
        "Run in Python now"
    };
    ui.horizontal_wrapped(|ui| {
        if crate::theme::primary_button_enabled(ui, has_py && !running, run_label).clicked() {
            st.start_run(ctx, &app.session);
        }
        if crate::theme::secondary_button(ui, "Open .py script").clicked() {
            match st.ensure_temp_files(&app.session) {
                Ok((script_path, data_path)) => match open_path(&script_path) {
                    Ok(()) => {
                        let data_name = data_path
                            .file_name()
                            .map_or_else(String::new, |n| n.to_string_lossy().into());
                        let msg = crate::i18n::tr_args(
                            "Opened {} (companion data: {}).",
                            &[&script_path.display(), &data_name],
                        );
                        app.status(msg.clone());
                        st.feedback = Some(msg);
                    }
                    Err(e) => {
                        st.feedback =
                            Some(crate::i18n::tr_args("Could not open script: {}", &[&e]));
                    }
                },
                Err(e) => st.feedback = Some(e.to_string()),
            }
        }
        if crate::theme::secondary_button(ui, "Save script & data…").clicked() {
            save_script_and_data(app, st);
        }
    });
}

/// Asks where to save, then writes the `.py` script and its `.csv` data file.
fn save_script_and_data(app: &mut App, st: &mut CheckInPythonState) {
    if let Some(p) = crate::app::file_dialog(&app.session.prefs.export_folder)
        .add_filter(tr("Python script"), &["py"])
        .set_file_name(&st.script_file)
        .save_file()
    {
        match app.session.export_python(st.sheet, &p) {
            Ok(data) => {
                let msg =
                    crate::i18n::tr_args("Saved {} and {}.", &[&p.display(), &data.display()]);
                app.status(msg.clone());
                st.feedback = Some(msg);
            }
            Err(e) => st.feedback = Some(e.to_string()),
        }
    }
}

/// Language switcher for Python script comments (English / Français).
fn script_language(ui: &mut egui::Ui, app: &mut App, st: &mut CheckInPythonState) {
    let current_french = app.session.prefs.python_script_french;
    let mut french = current_french;
    ui.add_enabled_ui(!matches!(st.phase, RunPhase::Running(_)), |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Script language").as_ref());
            egui::ComboBox::from_id_salt("check_in_py_script_language")
                .selected_text(if french { "Français" } else { "English" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut french, false, "English");
                    ui.selectable_value(&mut french, true, "Français");
                });
        });
    });
    if french != current_french {
        app.session.prefs.python_script_french = french;
        match app.session.prepare_python_export(st.sheet, &st.script_file) {
            Ok(export) => {
                st.script_preview = export.script;
                st.temp_files = None;
                st.phase = RunPhase::Idle;
                st.feedback = None;
                crate::prefs_store::save(&app.session.prefs);
            }
            Err(error) => {
                app.session.prefs.python_script_french = current_french;
                st.feedback = Some(error.to_string());
            }
        }
    }
}

/// Banner shown when Python 3 is not detected locally.
fn missing_python_banner(ui: &mut egui::Ui) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.faint)
        .stroke(egui::Stroke::new(1.0, p.warning.gamma_multiply(0.5)))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(tr(
                    "Python 3 was not found in PATH or standard installation folders. Install \
                     Python 3 with numpy and scipy (or set VARIANCE_PYTHON) to run checks directly \
                     here, or use \"Save script & data…\" to run on another machine.",
                ))
                .size(12.0)
                .color(p.text),
            );
        });
}

/// Main dialog body (idle preview, spinner, error, or comparison tabs).
fn content_area(ctx: &egui::Context, ui: &mut egui::Ui, app: &App, st: &mut CheckInPythonState) {
    match &st.phase {
        RunPhase::Idle => {
            let p = crate::theme::ui_palette(ui);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(
                        tr("Preview of the standalone Python script (requires numpy & scipy):")
                            .as_ref(),
                    )
                    .size(12.0)
                    .color(p.text_weak),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::secondary_button(ui, "Copy script").clicked() {
                        ctx.copy_text(clipboard_newlines(&st.script_preview));
                        st.feedback = Some(tr("Python script copied to clipboard.").into_owned());
                    }
                });
            });
            ui.add_space(4.0);
            monospace_box(ui, "check_py_idle_script", &st.script_preview);
        }
        RunPhase::Running(_) => {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.spinner();
                ui.add_space(8.0);
                ui.label(tr("Running the independent verification script in Python…").as_ref());
            });
            ui.add_space(48.0);
        }
        RunPhase::Failed(err) => {
            let p = crate::theme::ui_palette(ui);
            egui::Frame::new()
                .fill(p.faint)
                .stroke(egui::Stroke::new(1.0, p.red.gamma_multiply(0.6)))
                .corner_radius(egui::CornerRadius::same(5))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(err).color(p.red));
                });
        }
        RunPhase::Done(run) => {
            let run_clone = run.clone();
            if let Some(msg) = done_view(ctx, ui, app, &run_clone, &mut st.tab, &st.script_preview)
            {
                st.feedback = Some(msg);
            }
        }
    }
}

/// Renders verdict banner and Comparison / Python output / Python script tabs.
fn done_view(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app: &App,
    run: &PyCheckRun,
    tab: &mut ViewTab,
    script_preview: &str,
) -> Option<String> {
    let mut feedback = verdict_banner(ctx, ui, run);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let cmp_lbl = crate::i18n::tr_args("Comparison ({})", &[&run.rows.len()]);
        ui.selectable_value(tab, ViewTab::Comparison, cmp_lbl);
        ui.selectable_value(tab, ViewTab::Output, tr("Python output").as_ref());
        ui.selectable_value(tab, ViewTab::Script, tr("Python script").as_ref());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let copy_label = match *tab {
                ViewTab::Comparison => "Copy table",
                ViewTab::Output => "Copy output",
                ViewTab::Script => "Copy script",
            };
            if crate::theme::secondary_button(ui, copy_label).clicked() {
                let text = match *tab {
                    ViewTab::Comparison => {
                        decimal_text(&run.format_tsv(), app.session.decimal_comma())
                    }
                    ViewTab::Output => clipboard_newlines(&combined_output(run)),
                    ViewTab::Script => clipboard_newlines(script_preview),
                };
                ctx.copy_text(text);
                let copied_what = match *tab {
                    ViewTab::Comparison => "Table copied to clipboard.",
                    ViewTab::Output => "Output copied to clipboard.",
                    ViewTab::Script => "Script copied to clipboard.",
                };
                feedback = Some(tr(copied_what).into_owned());
            }
        });
    });
    ui.add_space(4.0);
    match *tab {
        ViewTab::Comparison => comparison_table(ui, &run.rows),
        ViewTab::Output => monospace_box(ui, "check_py_output", &combined_output(run)),
        ViewTab::Script => monospace_box(ui, "check_py_script", script_preview),
    }
    feedback
}

/// Verdict banner summarizing agreement, discrepancies, or missing Python packages.
fn verdict_banner(ctx: &egui::Context, ui: &mut egui::Ui, run: &PyCheckRun) -> Option<String> {
    let p = crate::theme::ui_palette(ui);
    let mut feedback = None;
    let (stroke_color, title, detail) = if run.all_agree() {
        (
            p.green,
            crate::i18n::tr_args(
                "Python and Variance agree on every value compared ({} values).",
                &[&run.rows.len()],
            ),
            None,
        )
    } else if !run.success {
        let code = run
            .exit_code
            .map_or_else(String::new, |c| crate::i18n::tr_args(" (exit code {})", &[&c]));
        let detail = run.missing_package.as_ref().map(|pkg| {
            crate::i18n::tr_args(
                "This check requires the Python package '{}'. Install it with: pip install {}",
                &[pkg, pkg],
            )
        });
        (
            p.red,
            crate::i18n::tr_args(
                "Python stopped with an error{}. See \"Python output\".",
                &[&code],
            ),
            detail,
        )
    } else if run.disagreement_count() > 0 {
        (
            p.warning,
            crate::i18n::tr_args(
                "Warning: {} of {} compared value(s) differed (rows marked NO).",
                &[&run.disagreement_count(), &run.rows.len()],
            ),
            None,
        )
    } else {
        (
            p.border_strong,
            tr("Python finished without emitting comparison rows.").into_owned(),
            None,
        )
    };

    egui::Frame::new()
        .fill(p.faint)
        .stroke(egui::Stroke::new(1.2, stroke_color))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(title).font(crate::theme::semibold(13.0)).color(stroke_color),
            );
            if let Some(d) = detail {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(d).size(12.0).color(p.text));
                    if let Some(pkg) = &run.missing_package
                        && ui.small_button(tr("Copy pip command")).clicked()
                    {
                        let cmd = format!("pip install {pkg}");
                        ctx.copy_text(cmd.clone());
                        feedback = Some(crate::i18n::tr_args("Copied: {}", &[&cmd]));
                    }
                });
            }
        });
    feedback
}

/// Side-by-side comparison table (Quantity / Variance / Python / Match).
fn comparison_table(ui: &mut egui::Ui, rows: &[RComparisonRow]) {
    let p = crate::theme::ui_palette(ui);
    egui::ScrollArea::vertical().id_salt("check_py_table").max_height(270.0).show(ui, |ui| {
        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .column(Column::remainder().at_least(180.0))
            .column(Column::initial(110.0).at_least(80.0))
            .column(Column::initial(110.0).at_least(80.0))
            .column(Column::initial(74.0).at_least(60.0))
            .header(22.0, |mut h| {
                h.col(|ui| {
                    ui.strong(tr("Quantity"));
                });
                h.col(|ui| {
                    ui.strong("Variance");
                });
                h.col(|ui| {
                    ui.strong("Python");
                });
                h.col(|ui| {
                    ui.strong(tr("Match"));
                });
            })
            .body(|body| {
                body.rows(20.0, rows.len(), |mut r| {
                    let row = &rows[r.index()];
                    r.col(|ui| {
                        ui.label(&row.quantity);
                    });
                    r.col(|ui| {
                        ui.monospace(&row.variance);
                    });
                    r.col(|ui| {
                        ui.monospace(&row.r);
                    });
                    r.col(|ui| {
                        let (lbl, col) =
                            if row.agree { (tr("yes"), p.green) } else { (tr("NO"), p.red) };
                        ui.label(egui::RichText::new(lbl).color(col).strong());
                    });
                });
            });
    });
}

/// Joins stdout and stderr for display in the Python output tab.
fn combined_output(run: &PyCheckRun) -> String {
    if run.stderr.trim().is_empty() {
        run.stdout.clone()
    } else if run.stdout.trim().is_empty() {
        run.stderr.clone()
    } else {
        format!("{}\n--- stderr ---\n{}", run.stdout.trim_end(), run.stderr.trim_end())
    }
}

/// Read-only scrollable monospace code/output viewer.
fn monospace_box(ui: &mut egui::Ui, id: &str, text: &str) {
    let mut display = text.to_string();
    egui::ScrollArea::both().id_salt(id).max_height(270.0).auto_shrink([false, false]).show(
        ui,
        |ui| {
            ui.add_sized(
                egui::vec2(ui.available_width().max(520.0), 260.0),
                egui::TextEdit::multiline(&mut display)
                    .font(egui::FontId::monospace(11.5))
                    .interactive(false),
            );
        },
    );
}
