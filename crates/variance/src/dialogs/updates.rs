//! Opt-in "Check for Updates…" dialog querying GitHub Releases in the background.

use super::window;
use crate::app::App;
use eframe::egui;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;
use variance_engine::system::{ReleaseInfo, check_latest_github_release, is_newer_version};

/// GitHub repository checked when the user explicitly selects **Help › Check for Updates…**.
const REPO: &str = "maximedeprince/variance";
/// Fallback web URL opened if the user clicks "Releases page" while offline or rate-limited.
const RELEASES_URL: &str = "https://github.com/maximedeprince/variance/releases";

/// Current status of the opt-in update check.
enum CheckStatus {
    /// Background query in flight.
    Checking(Receiver<Result<ReleaseInfo, String>>),
    /// Latest release metadata fetched successfully.
    Done(ReleaseInfo),
    /// Network or API error.
    Error(String),
}

/// State of the **Help › Check for Updates…** dialog.
pub struct UpdatesState {
    status: CheckStatus,
}

impl UpdatesState {
    /// Starts an asynchronous GitHub Releases lookup on a background thread.
    #[must_use]
    pub fn start() -> Self {
        Self { status: spawn_check() }
    }
}

/// Spawns a detached worker thread querying the latest GitHub release without blocking the UI.
fn spawn_check() -> CheckStatus {
    let (tx, rx) = mpsc::channel();
    if cfg!(test) {
        // Keep headless unit and UI tests completely offline and deterministic.
        let _ = tx.send(Ok(ReleaseInfo {
            tag: format!("v{}", variance_engine::core::APP_VERSION),
            version: variance_engine::core::APP_VERSION.to_string(),
            url: RELEASES_URL.to_string(),
            notes: String::new(),
        }));
        return CheckStatus::Checking(rx);
    }
    let _ = std::thread::Builder::new().name("variance-update-check".into()).spawn(move || {
        let _ = tx.send(check_latest_github_release(REPO));
    });
    CheckStatus::Checking(rx)
}

/// Shows the Check for Updates dialog; returns `false` once closed.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut UpdatesState) -> bool {
    if let CheckStatus::Checking(rx) = &st.status {
        match rx.try_recv() {
            Ok(Ok(info)) => st.status = CheckStatus::Done(info),
            Ok(Err(err)) => st.status = CheckStatus::Error(err),
            Err(TryRecvError::Disconnected) => {
                st.status = CheckStatus::Error("Update check interrupted.".into());
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }

    let mut open = true;
    let mut close = false;
    let current = variance_engine::core::APP_VERSION;
    let fr = crate::i18n::is_french();
    window("Check for Updates").default_width(440.0).open(&mut open).show(ctx, |ui| {
        let p = crate::theme::ui_palette(ui);
        let installed_line = if fr {
            format!("Version installée : Variance v{current}")
        } else {
            format!("Installed version: Variance v{current}")
        };
        ui.label(egui::RichText::new(installed_line).size(12.5).color(p.text_weak));
        ui.add_space(6.0);

        match &st.status {
            CheckStatus::Checking(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(crate::i18n::tr("Checking GitHub Releases…").as_ref());
                });
            }
            CheckStatus::Done(info) => {
                if show_release_status(ui, app, p, current, info, fr) {
                    close = true;
                }
            }
            CheckStatus::Error(err) => {
                ui.colored_label(p.red, err);
                ui.add_space(6.0);
                if ui.button(crate::i18n::tr("Retry").as_ref()).clicked() {
                    st.status = spawn_check();
                }
            }
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.link(crate::i18n::tr("View all releases on GitHub").as_ref()).clicked()
                && let Err(e) = variance_engine::system::open(RELEASES_URL)
            {
                app.status(format!("Could not open browser: {e}"));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::theme::secondary_button(ui, "Close").clicked() {
                    close = true;
                }
            });
        });
    });
    open && !close
}

/// Renders the comparison between `current` and the fetched latest GitHub release; returns `true`
/// if the dialog should close (after launching the release page).
fn show_release_status(
    ui: &mut egui::Ui,
    app: &mut App,
    p: &'static crate::theme::Palette,
    current: &str,
    info: &ReleaseInfo,
    fr: bool,
) -> bool {
    if is_newer_version(current, &info.version) {
        let avail = if fr {
            format!("Une nouvelle version est disponible : Variance {}", info.tag)
        } else {
            format!("A newer version is available: Variance {}", info.tag)
        };
        ui.label(egui::RichText::new(avail).font(crate::theme::semibold(13.5)).color(p.accent));
        if !info.notes.is_empty() {
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                ui.label(egui::RichText::new(&info.notes).size(12.0));
            });
        }
        ui.add_space(8.0);
        let mut close = false;
        ui.horizontal(|ui| {
            if crate::theme::primary_button(ui, "Open Release Page").clicked() {
                if let Err(e) = variance_engine::system::open(&info.url) {
                    app.status(format!("Could not open browser: {e}"));
                } else {
                    close = true;
                }
            }
        });
        return close;
    }
    let up_to_date = if fr {
        format!("Variance v{current} est à jour.")
    } else {
        format!("Variance v{current} is up to date.")
    };
    let latest_line = if fr {
        format!("Dernière version publiée : {}", info.tag)
    } else {
        format!("Latest published release: {}", info.tag)
    };
    ui.label(egui::RichText::new(up_to_date).font(crate::theme::semibold(13.0)).color(p.green));
    ui.add_space(4.0);
    ui.label(egui::RichText::new(latest_line).size(12.0).color(p.text_weak));
    false
}
