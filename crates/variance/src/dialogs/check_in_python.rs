//! "Check in Python" dialog: verify a results sheet directly inside Variance by running Python
//! (`NumPy` / `SciPy`) in the background, open the generated `.py` script in an editor, or save
//! the script and companion `.csv` data file for archiving and supplementary materials.

use super::window;
use crate::app::{App, clipboard_newlines, decimal_text};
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
                    .map_or_else(|| r.analysis.clone(), |d| d.name.to_string());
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
                "Python 3 was not found on this machine. Install Python 3 (with numpy and scipy) \
                 or set VARIANCE_PYTHON."
                    .into(),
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
                .map_err(|e| format!("Could not start Python: {e}"));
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
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(
                    "The background Python verification thread stopped unexpectedly.".into(),
                )),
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
            if st.python.is_none() {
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
                format!("{} — {}", st.sheet_name, st.analysis_name)
            };
            ui.label(egui::RichText::new(heading).font(crate::theme::semibold(14.0)).color(p.text));
            if !st.input_name.is_empty() {
                ui.label(
                    egui::RichText::new(format!("Analysed data: {}", st.input_name))
                        .size(12.0)
                        .color(p.text_weak),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, color, tip) = match &st.python {
                Some((path, ver)) => {
                    (format!("Python detected: {ver}"), p.green, path.display().to_string())
                }
                None => (
                    "Python not detected".to_string(),
                    p.warning,
                    "Install Python 3 with numpy and scipy, or set VARIANCE_PYTHON".to_string(),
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
                        let msg = format!(
                            "Opened {} (companion data: {}).",
                            script_path.display(),
                            data_path
                                .file_name()
                                .map_or_else(String::new, |n| n.to_string_lossy().into())
                        );
                        app.status(msg.clone());
                        st.feedback = Some(msg);
                    }
                    Err(e) => st.feedback = Some(format!("Could not open script: {e}")),
                },
                Err(e) => st.feedback = Some(e.to_string()),
            }
        }
        if crate::theme::secondary_button(ui, "Save script & data…").clicked()
            && let Some(p) = crate::app::file_dialog(&app.session.prefs.export_folder)
                .add_filter("Python script", &["py"])
                .set_file_name(&st.script_file)
                .save_file()
        {
            match app.session.export_python(st.sheet, &p) {
                Ok(data) => {
                    let msg = format!("Saved {} and {}.", p.display(), data.display());
                    app.status(msg.clone());
                    st.feedback = Some(msg);
                }
                Err(e) => st.feedback = Some(e.to_string()),
            }
        }
    });
}

/// Language switcher for Python script comments (English / Français).
fn script_language(ui: &mut egui::Ui, app: &mut App, st: &mut CheckInPythonState) {
    let current_french = app.session.prefs.python_script_french;
    let mut french = current_french;
    ui.add_enabled_ui(!matches!(st.phase, RunPhase::Running(_)), |ui| {
        ui.horizontal(|ui| {
            ui.label("Script language");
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
                egui::RichText::new(
                    "Python 3 was not found in PATH or standard installation folders. Install \
                     Python 3 with numpy and scipy (or set VARIANCE_PYTHON) to run checks directly \
                     here, or use \"Save script & data…\" to run on another machine.",
                )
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
                        "Preview of the standalone Python script (requires numpy & scipy):",
                    )
                    .size(12.0)
                    .color(p.text_weak),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::secondary_button(ui, "Copy script").clicked() {
                        ctx.copy_text(clipboard_newlines(&st.script_preview));
                        st.feedback = Some("Python script copied to clipboard.".into());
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
                ui.label("Running the independent verification script in Python…");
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
        ui.selectable_value(tab, ViewTab::Comparison, format!("Comparison ({})", run.rows.len()));
        ui.selectable_value(tab, ViewTab::Output, "Python output");
        ui.selectable_value(tab, ViewTab::Script, "Python script");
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
                feedback = Some(format!("{copy_label} copied to clipboard."));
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
            format!(
                "Python and Variance agree on every value compared ({} values).",
                run.rows.len()
            ),
            None,
        )
    } else if !run.success {
        let code = run.exit_code.map_or_else(String::new, |c| format!(" (exit code {c})"));
        let detail = run.missing_package.as_ref().map(|pkg| {
            format!(
                "This check requires the Python package '{pkg}'. Install it with: pip install {pkg}"
            )
        });
        (p.red, format!("Python stopped with an error{code}. See \"Python output\"."), detail)
    } else if run.disagreement_count() > 0 {
        (
            p.warning,
            format!(
                "Warning: {} of {} compared value(s) differed (rows marked NO).",
                run.disagreement_count(),
                run.rows.len()
            ),
            None,
        )
    } else {
        (p.border_strong, "Python finished without emitting comparison rows.".into(), None)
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
                        && ui.small_button("Copy pip command").clicked()
                    {
                        ctx.copy_text(format!("pip install {pkg}"));
                        feedback = Some(format!("Copied: pip install {pkg}"));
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
                    ui.strong("Quantity");
                });
                h.col(|ui| {
                    ui.strong("Variance");
                });
                h.col(|ui| {
                    ui.strong("Python");
                });
                h.col(|ui| {
                    ui.strong("Match");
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
                        let (lbl, col) = if row.agree { ("yes", p.green) } else { ("NO", p.red) };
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
