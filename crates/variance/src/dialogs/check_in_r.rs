//! "Check in R" dialog: verify a results sheet directly inside Variance by running `Rscript`
//! in the background, open the generated script in `RStudio` / R, or save the script and CSV
//! data for publication supplementary materials.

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
    RCheckRun, RComparisonRow, find_rscript, open_path, rscript_label, run_r_script,
};
use variance_engine::{EngineResult, Session};

/// Active preview/result tab inside the Check in R dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ViewTab {
    /// Side-by-side Variance vs. R comparison table.
    #[default]
    Comparison,
    /// Raw standard output and standard error from `Rscript`.
    Output,
    /// Generated commented R script.
    Script,
}

/// Execution state of the background `Rscript` verification run.
enum RunPhase {
    /// Not run yet in this dialog session.
    Idle,
    /// Running `Rscript` on a worker thread.
    Running(mpsc::Receiver<Result<RCheckRun, String>>),
    /// Finished executing `Rscript`.
    Done(RCheckRun),
    /// Could not prepare or spawn `Rscript`.
    Failed(String),
}

/// State of the Check in R dialog.
pub struct CheckInRState {
    /// Target results sheet.
    sheet: SheetId,
    /// Display name of the results sheet.
    sheet_name: String,
    /// Human-readable name of the analysis (e.g. `"One-Way ANOVA"`).
    analysis_name: String,
    /// Display name of the analysed input table.
    input_name: String,
    /// Default `.R` file name (used for temp export and Save dialog).
    script_file: String,
    /// Generated R script preview in the selected script language.
    script_preview: String,
    /// Detected `Rscript` executable, if any.
    rscript: Option<PathBuf>,
    /// Temporary `(script_path, data_path)` written for "Run in R now" or "Open in R / `RStudio`".
    temp_files: Option<(PathBuf, PathBuf)>,
    /// Current background run state.
    phase: RunPhase,
    /// Active content tab when results are shown.
    tab: ViewTab,
    /// Transient confirmation or error banner triggered by Open / Save / Copy.
    feedback: Option<String>,
}

impl CheckInRState {
    /// Validates that results sheet `id` is covered by R export and builds the initial dialog
    /// state with a preview of the script and the detected `Rscript` installation.
    ///
    /// # Errors
    ///
    /// Returns an engine error explaining why `id` cannot be verified in R (for example,
    /// unsupported analysis or locked sheet).
    pub fn prepare(session: &Session, id: SheetId) -> EngineResult<Self> {
        let sheet = session.project.get(id)?;
        let stem = variance_engine::safe_file_name(&sheet.name);
        let script_file = format!("{stem}.R");
        let export = session.prepare_r_export(id, &script_file)?;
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
        Ok(Self {
            sheet: id,
            sheet_name: sheet.name.clone(),
            analysis_name,
            input_name,
            script_file,
            script_preview: export.script,
            rscript: find_rscript(),
            temp_files: None,
            phase: RunPhase::Idle,
            tab: ViewTab::Script,
            feedback: None,
        })
    }

    /// Ensures the `.R` script and `.csv` data file exist in a temporary folder and returns
    /// their paths.
    fn ensure_temp_files(&mut self, session: &Session) -> EngineResult<(PathBuf, PathBuf)> {
        if let Some((ref s, ref d)) = self.temp_files
            && s.exists()
            && d.exists()
        {
            return Ok((s.clone(), d.clone()));
        }
        let pair = session.export_r_to_temp(self.sheet)?;
        self.temp_files = Some(pair.clone());
        Ok(pair)
    }

    /// Launches `Rscript` on a background thread and wakes `ctx` once finished.
    fn start_run(&mut self, ctx: &egui::Context, session: &Session) {
        let Some(rscript) = self.rscript.clone() else {
            self.phase = RunPhase::Failed(
                tr("R (Rscript) was not found on this machine. Install R or set VARIANCE_RSCRIPT.")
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
            let result = run_r_script(&rscript, &script_path, &data_path)
                .map_err(|e| crate::i18n::tr_args("Could not start Rscript: {}", &[&e]));
            let _ = tx.send(result);
            repaint.request_repaint();
        });
        self.phase = RunPhase::Running(rx);
        self.feedback = None;
    }

    /// Polls the worker channel and transitions out of [`RunPhase::Running`] once complete.
    fn poll_run(&mut self, ctx: &egui::Context) {
        let finished = match &self.phase {
            RunPhase::Running(rx) => match rx.try_recv() {
                Ok(res) => Some(res),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(80));
                    None
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(tr("The background R verification thread stopped unexpectedly.")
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
                Err(msg) => {
                    self.phase = RunPhase::Failed(msg);
                }
            }
        }
    }
}

/// Renders the Check in R dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut CheckInRState) -> bool {
    st.poll_run(ctx);
    let mut open = true;
    let mut close = false;
    window("Check in R")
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
                    "In the browser, save the script and its data, then run them in R yourself. \
                     The desktop version of Variance does it for you: if R is installed, it runs \
                     the script in the background, without opening R, and shows the comparison in \
                     this window.",
                );
            } else if st.rscript.is_none() {
                ui.add_space(6.0);
                missing_r_banner(ui);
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

/// Top summary bar showing the active results sheet and whether R was detected.
fn header_bar(ui: &mut egui::Ui, st: &CheckInRState) {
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
            let (label, color, tip) = match &st.rscript {
                Some(path) => (
                    tr(&format!("R detected: {}", rscript_label(path))).into_owned(),
                    p.green,
                    path.display().to_string(),
                ),
                None => (
                    tr("R not detected").into_owned(),
                    p.warning,
                    tr("Install R or set the VARIANCE_RSCRIPT environment variable").into_owned(),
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

/// Row of the three verification workflows: run directly in R, open in R / `RStudio`, or save files.
fn action_bar(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut App, st: &mut CheckInRState) {
    if !RUNS_PROGRAMS {
        if crate::theme::primary_button(ui, "Save script & data…").clicked() {
            save_script_and_data(app, st);
        }
        return;
    }
    let running = matches!(st.phase, RunPhase::Running(_));
    let has_r = st.rscript.is_some();
    let run_label = if running {
        "Running in R…"
    } else if matches!(st.phase, RunPhase::Done(_)) {
        "Run in R again"
    } else {
        "Run in R now"
    };
    ui.horizontal_wrapped(|ui| {
        let run_resp = crate::theme::primary_button_enabled(ui, has_r && !running, run_label)
            .on_hover_text(tr(if has_r {
                "Write the script and CSV to a temporary folder, run Rscript in the background, \
                 and display the side-by-side comparison here"
            } else {
                "R (Rscript) was not found on this machine"
            }));
        if run_resp.clicked() {
            st.start_run(ctx, &app.session);
        }

        if crate::theme::secondary_button(ui, "Open in R / RStudio")
            .on_hover_text(tr(
                "Write the script and CSV to a temporary folder and open the .R file with your \
                 default application (RStudio, R, VS Code…)",
            ))
            .clicked()
        {
            open_in_external_app(app, st);
        }

        if crate::theme::secondary_button(ui, "Save script & data…")
            .on_hover_text(tr(
                "Save the commented .R script and companion .csv file to a folder of your choice \
                 (for archiving or supplementary materials)",
            ))
            .clicked()
        {
            save_script_and_data(app, st);
        }
    });
}

/// Changes the language for the preview and subsequent runs and exports.
fn script_language(ui: &mut egui::Ui, app: &mut App, st: &mut CheckInRState) {
    let current_french = app.session.prefs.r_script_french;
    let mut french = current_french;
    ui.add_enabled_ui(!matches!(st.phase, RunPhase::Running(_)), |ui| {
        ui.horizontal(|ui| {
            ui.label(tr("Script language").as_ref());
            egui::ComboBox::from_id_salt("check_in_r_script_language")
                .selected_text(if french { "Français" } else { "English" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut french, false, "English");
                    ui.selectable_value(&mut french, true, "Français");
                });
        });
    });
    if french != current_french {
        app.session.prefs.r_script_french = french;
        match app.session.prepare_r_export(st.sheet, &st.script_file) {
            Ok(export) => {
                st.script_preview = export.script;
                st.temp_files = None;
                st.phase = RunPhase::Idle;
                st.feedback = None;
                crate::prefs_store::save(&app.session.prefs);
            }
            Err(error) => {
                app.session.prefs.r_script_french = current_french;
                st.feedback = Some(error.to_string());
            }
        }
    }
}

/// Writes temp `.R` + `.csv` and opens the script with the OS default handler.
fn open_in_external_app(app: &mut App, st: &mut CheckInRState) {
    match st.ensure_temp_files(&app.session) {
        Ok((script_path, data_path)) => match open_path(&script_path) {
            Ok(()) => {
                let data_name =
                    data_path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into());
                let msg = crate::i18n::tr_args(
                    "Opened {} (companion data: {}).",
                    &[&script_path.display(), &data_name],
                );
                app.status(msg.clone());
                st.feedback = Some(msg);
            }
            Err(e) => {
                st.feedback = Some(crate::i18n::tr_args(
                    "Could not open {}: {}. Use \"Save script & data…\" to open it manually.",
                    &[&script_path.display(), &e],
                ));
            }
        },
        Err(e) => st.feedback = Some(e.to_string()),
    }
}

/// Prompts the user for a destination path and writes the `.R` script and `.csv` data file.
fn save_script_and_data(app: &mut App, st: &mut CheckInRState) {
    if let Some(p) = crate::app::file_dialog(&app.session.prefs.export_folder)
        .add_filter(tr("R script"), &["R"])
        .set_file_name(&st.script_file)
        .save_file()
    {
        match app.session.export_r(st.sheet, &p) {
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

/// Informational banner displayed when no `Rscript` binary could be found.
fn missing_r_banner(ui: &mut egui::Ui) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.faint)
        .stroke(egui::Stroke::new(1.0, p.warning.gamma_multiply(0.5)))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(tr(
                    "R (Rscript) was not found in PATH or standard installation folders. Install \
                     R from cran.r-project.org (or set the VARIANCE_RSCRIPT environment variable) \
                     to run checks directly here, or use \"Save script & data…\" to run the \
                     verification on another machine.",
                ))
                .size(12.0)
                .color(p.text),
            );
        });
}

/// Central content area: idle script preview, running spinner, error banner, or comparison results.
fn content_area(ctx: &egui::Context, ui: &mut egui::Ui, app: &App, st: &mut CheckInRState) {
    match &st.phase {
        RunPhase::Idle => {
            let p = crate::theme::ui_palette(ui);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(tr(if RUNS_PROGRAMS {
                        "Preview of the R verification script (click \"Run in R now\" to compare \
                         every value automatically):"
                    } else {
                        "Preview of the R verification script:"
                    }))
                    .size(12.0)
                    .color(p.text_weak),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::theme::secondary_button(ui, "Copy script").clicked() {
                        ctx.copy_text(clipboard_newlines(&st.script_preview));
                        st.feedback = Some(tr("R script copied to clipboard.").into_owned());
                    }
                });
            });
            ui.add_space(4.0);
            monospace_box(ui, "check_r_idle_script", &st.script_preview);
        }
        RunPhase::Running(_) => {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.spinner();
                ui.add_space(8.0);
                ui.label(tr("Running the independent verification script in R…").as_ref());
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
            let copied = done_view(ctx, ui, app, &run_clone, &mut st.tab, &st.script_preview);
            if let Some(msg) = copied {
                st.feedback = Some(msg);
            }
        }
    }
}

/// Renders the verdict banner, view tabs, and selected tab for a completed R run.
fn done_view(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app: &App,
    run: &RCheckRun,
    tab: &mut ViewTab,
    script_preview: &str,
) -> Option<String> {
    let mut feedback = verdict_banner(ctx, ui, run);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let cmp_lbl = crate::i18n::tr_args("Comparison ({})", &[&run.rows.len()]);
        ui.selectable_value(tab, ViewTab::Comparison, cmp_lbl);
        ui.selectable_value(tab, ViewTab::Output, tr("R output").as_ref());
        ui.selectable_value(tab, ViewTab::Script, tr("R script").as_ref());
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
        ViewTab::Output => monospace_box(ui, "check_r_output", &combined_output(run)),
        ViewTab::Script => monospace_box(ui, "check_r_script", script_preview),
    }
    feedback
}

/// Verdict banner summarizing agreement, discrepancies, or R runtime errors.
fn verdict_banner(ctx: &egui::Context, ui: &mut egui::Ui, run: &RCheckRun) -> Option<String> {
    let p = crate::theme::ui_palette(ui);
    let mut feedback = None;
    let (stroke_color, title, detail) = if run.all_agree() {
        (
            p.green,
            crate::i18n::tr_args(
                "R and Variance agree on every value compared ({} values).",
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
                "This analysis requires the R package '{}'. Install it once in R with: \
                 install.packages(\"{}\")",
                &[pkg, pkg],
            )
        });
        (
            p.red,
            crate::i18n::tr_args("R stopped with an error{}. See the \"R output\" tab.", &[&code]),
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
        (p.border_strong, tr("R finished without emitting comparison rows.").into_owned(), None)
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
                        && crate::theme::secondary_button(ui, "Copy install command").clicked()
                    {
                        let cmd = format!("install.packages(\"{pkg}\")");
                        ctx.copy_text(cmd.clone());
                        feedback = Some(crate::i18n::tr_args("Copied {} to clipboard.", &[&cmd]));
                    }
                });
            }
        });
    feedback
}

/// Side-by-side table of compared quantities.
fn comparison_table(ui: &mut egui::Ui, rows: &[RComparisonRow]) {
    let p = crate::theme::ui_palette(ui);
    if rows.is_empty() {
        ui.label(
            egui::RichText::new(tr(
                "No comparison table was produced. Check the \"R output\" tab.",
            ))
            .color(p.text_weak),
        );
        return;
    }
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, |ui| {
            TableBuilder::new(ui)
                .id_salt("check_r_cmp_table")
                .striped(true)
                .resizable(true)
                .max_scroll_height(300.0)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::remainder().at_least(220.0))
                .column(Column::initial(112.0).at_least(72.0))
                .column(Column::initial(112.0).at_least(72.0))
                .column(Column::initial(78.0).at_least(60.0))
                .header(24.0, |mut h| {
                    h.col(|ui| {
                        ui.add_space(6.0);
                        ui.strong(tr("Quantity"));
                    });
                    h.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.0);
                            ui.strong("Variance");
                        });
                    });
                    h.col(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.0);
                            ui.strong("R");
                        });
                    });
                    h.col(|ui| {
                        ui.centered_and_justified(|ui| {
                            ui.strong(tr("Agreement"));
                        });
                    });
                })
                .body(|body| {
                    body.rows(22.0, rows.len(), |mut row| {
                        let r = &rows[row.index()];
                        row.col(|ui| {
                            ui.add_space(6.0);
                            ui.label(&r.quantity);
                        });
                        row.col(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(&r.variance)
                                            .font(egui::FontId::monospace(12.0)),
                                    );
                                },
                            );
                        });
                        row.col(|ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(&r.r)
                                            .font(egui::FontId::monospace(12.0)),
                                    );
                                },
                            );
                        });
                        row.col(|ui| {
                            ui.centered_and_justified(|ui| {
                                let (txt, color) =
                                    if r.agree { (tr("yes"), p.green) } else { (tr("NO"), p.red) };
                                ui.label(
                                    egui::RichText::new(txt)
                                        .font(crate::theme::semibold(12.0))
                                        .color(color),
                                );
                            });
                        });
                    });
                });
        });
}

/// Combines captured `stdout` and `stderr` from an R run for display or copying.
fn combined_output(run: &RCheckRun) -> String {
    let mut out = String::new();
    if !run.stdout.trim().is_empty() {
        out.push_str(run.stdout.trim_end());
    }
    if !run.stderr.trim().is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n--- stderr ---\n");
        }
        out.push_str(run.stderr.trim_end());
    }
    if out.is_empty() {
        out.push_str("(no output)");
    }
    out
}

/// Scrollable read-only monospace text box used for the R script and raw console output.
fn monospace_box(ui: &mut egui::Ui, id: &str, text: &str) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            egui::ScrollArea::both()
                .id_salt(id)
                .max_height(300.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut buf = text;
                    ui.add(
                        egui::TextEdit::multiline(&mut buf)
                            .font(egui::FontId::monospace(11.5))
                            .frame(false)
                            .desired_width(f32::INFINITY),
                    );
                });
        });
}
