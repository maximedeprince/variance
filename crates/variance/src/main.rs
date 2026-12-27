//! Variance desktop application, also built for the browser (`target_arch = "wasm32"`).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
#[cfg(not(target_arch = "wasm32"))]
mod audio;
mod commands;
mod dialogs;
mod format;
mod guide;
mod i18n;
mod icons;
mod inspector;
mod menus;
mod navigator;
mod objects;
mod paint;
mod prefs_store;
mod ribbon;
mod theme;
mod thumbs;
mod views;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
use web::audio;

use eframe::egui;

/// Command-line options: an optional project file, and the options of a screenshot of the
/// window (documentation and visual checks): `--screenshot out.png [--theme light|dark]
/// [--lang en|fr] [--demo] [--sheet "Name"] [--size 1360x860] [--zoom 1.5] [--dialog guide:en:17]`.
#[derive(Default)]
struct Options {
    /// Optional project file passed as a positional argument.
    file: Option<std::path::PathBuf>,
    /// Output PNG path when running in headless screenshot capture mode.
    screenshot: Option<std::path::PathBuf>,
    /// Theme override (`light`, `dark`, or `system`).
    theme: Option<variance_engine::core::prefs::Theme>,
    /// Interface language override (`en` or `fr`).
    language: Option<variance_engine::core::prefs::Language>,
    /// Whether to load the built-in demonstration project at startup.
    demo: bool,
    /// Sheet to select at startup (`"Name"` or `"Kind:Name"`).
    sheet: Option<String>,
    /// Initial window inner size `[width, height]` in logical points.
    size: Option<[f32; 2]>,
    /// Interface zoom factor, as with `Ctrl+=` (sharper screenshots: `--size 1920x1200
    /// --zoom 1.5` lays the interface out on 1280 × 800 points drawn at 1.5 pixels each).
    zoom: Option<f32>,
    /// Dialog opened at start (screenshots): `"new-graph"`, `"graph-type"`, `"format-axes"`.
    dialog: Option<String>,
    /// Open the right-hand Inspector panel at startup (screenshots).
    inspector: bool,
}

/// Parses command-line arguments (without the program name) into [`Options`].
fn options(mut args: impl Iterator<Item = String>) -> Options {
    use variance_engine::core::prefs::{Language, Theme};
    let mut o = Options::default();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => o.screenshot = args.next().map(Into::into),
            "--theme" => {
                o.theme = args.next().and_then(|t| match t.as_str() {
                    "light" => Some(Theme::Light),
                    "dark" => Some(Theme::Dark),
                    "system" => Some(Theme::System),
                    _ => None,
                });
            }
            "--lang" => {
                o.language = args.next().and_then(|l| match l.as_str() {
                    "en" => Some(Language::English),
                    "fr" => Some(Language::French),
                    _ => None,
                });
            }
            "--demo" => o.demo = true,
            "--inspector" => o.inspector = true,
            "--sheet" => o.sheet = args.next(),
            "--dialog" => o.dialog = args.next(),
            "--size" => {
                o.size = args.next().and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some([w.parse().ok()?, h.parse().ok()?])
                });
            }
            "--zoom" => {
                o.zoom =
                    args.next().and_then(|z| z.parse().ok()).filter(|z| (0.5..=4.0).contains(z));
            }
            _ if o.file.is_none() && !a.starts_with("--") => o.file = Some(a.into()),
            _ => {}
        }
    }
    o
}

/// The saved preferences, with the theme and the language asked for at startup.
fn startup_preferences(opts: &Options) -> variance_engine::core::prefs::Preferences {
    use variance_engine::core::prefs::Language;
    let mut prefs = prefs_store::load();
    if let Some(theme) = opts.theme {
        prefs.theme = theme;
    }
    if let Some(language) = opts.language {
        prefs.language = language;
        prefs.guide_english = language == Language::English;
    }
    prefs
}

/// Applies `--demo`, `--sheet`, `--dialog`, and `--screenshot` flags after creating [`app::App`].
fn apply_startup_options(ctx: &egui::Context, app: &mut app::App, opts: &Options) {
    if let Some(zoom) = opts.zoom {
        ctx.set_zoom_factor(zoom);
    }
    if let (Some(f), Some(_)) = (&opts.file, &opts.screenshot) {
        let _ = app.session.open(f);
    }
    if opts.demo {
        let _ = app.session.load_demo();
        app.session.dirty = false;
        app.ui.dialog = dialogs::Dialog::None;
    }
    if let Some(name) = &opts.sheet {
        select_startup_sheet(app, name);
    }
    if opts.inspector {
        app.ui.show_inspector = true;
    }
    if let Some(dialog) = opts.dialog.as_deref() {
        apply_startup_dialog(ctx, app, dialog);
    }
    if let Some(path) = opts.screenshot.clone() {
        app.capture = Some(app::Capture { path, frames: 0, requested: false });
    }
}

/// Navigates to the sheet named by `--sheet` (`"Name"` or `"Kind:Name"`).
fn select_startup_sheet(app: &mut app::App, spec: &str) {
    // "Name", or "Kind:Name" (Data, Info, Results, Graph, Layout) when names repeat.
    let (kind, name) = match spec.split_once(':') {
        Some((k, n)) => (Some(k.to_ascii_lowercase()), n),
        None => (None, spec),
    };
    let matches = |s: &&variance_engine::core::Sheet| {
        s.name.eq_ignore_ascii_case(name)
            && kind.as_ref().is_none_or(|k| format!("{:?}", s.kind()).to_ascii_lowercase() == *k)
    };
    if let Some(s) = app.session.project.sheets.iter().find(matches) {
        app.session.current = Some(s.id);
        app.ui.dialog = dialogs::Dialog::None;
    }
}

/// Opens the dialog or results tab requested by `--dialog`.
fn apply_startup_dialog(ctx: &egui::Context, app: &mut app::App, dialog: &str) {
    match dialog {
        "new-graph" => app.cmd(commands::Cmd::NewGraph),
        "graph-type" => app.cmd(commands::Cmd::ChangeGraphTypeDialog),
        "format-axes" => app.cmd(commands::Cmd::FormatAxes(None)),
        d if d.starts_with("format-axes:") => {
            use format::axes::AxesTab;
            let tab = match &d["format-axes:".len()..] {
                "x" => AxesTab::X,
                "y" => AxesTab::Y,
                "y2" => AxesTab::Y2,
                "titles" => AxesTab::Titles,
                _ => AxesTab::Frame,
            };
            app.cmd(commands::Cmd::FormatAxes(Some(tab)));
        }
        "format-graph" => app.cmd(commands::Cmd::FormatGraph),
        "format-table" => app.cmd(commands::Cmd::FormatTable),
        "analyze" => app.cmd(commands::Cmd::AnalyzeDialog),
        // "which-test" opens the questions, "which-test:1,2,1" with answers already given.
        d if d.starts_with("which-test") => {
            app.ui.which_test = dialogs::WhichTest::from_spec(d.trim_start_matches("which-test:"));
            app.ui.dialog = dialogs::Dialog::WhichTest;
        }
        "guide" => app.cmd(commands::Cmd::Guide(dialogs::Guide::User)),
        "stats-guide" => app.cmd(commands::Cmd::Guide(dialogs::Guide::Statistics)),
        "equations" => app.cmd(commands::Cmd::EquationsDialog),
        "repeat" => app.cmd(commands::Cmd::RepeatOnTable),
        "check-in-r" => app.cmd(commands::Cmd::CheckInR),
        "check-in-python" => app.cmd(commands::Cmd::CheckInPython),
        "page-size" => app.cmd(commands::Cmd::PageSizeDialog),
        // "palette" opens the Command Palette, "palette:text" with a search already typed.
        d if d == "palette" || d.starts_with("palette:") => {
            let mut st = dialogs::CommandPaletteState::open();
            st.query = d.strip_prefix("palette:").unwrap_or_default().to_string();
            app.ui.dialog = dialogs::Dialog::CommandPalette(Box::new(st));
        }
        // A tab of the results sheet shown, by name ("tab:Narrative results").
        d if d.starts_with("tab:") => {
            let name = &d["tab:".len()..];
            if let Some(i) = app
                .session
                .current
                .and_then(|id| app.session.project.sheet(id))
                .and_then(|s| s.as_results())
                .and_then(|r| r.book.as_ref())
                .and_then(|b| b.tabs.iter().position(|t| t.name.eq_ignore_ascii_case(name)))
            {
                app.ui.results_tab = i;
            }
        }
        "attachments" => {
            app.ui.dialog = dialogs::Dialog::Attachments;
        }
        // "params:multiple_linear" opens the parameters of a new analysis of the sheet;
        // "welcome:survival" the Start window on a table type.
        // "params:<analysis>" or "params:<analysis>:<tab>".
        d if d.starts_with("params:") => {
            let (id, tab) = match d["params:".len()..].split_once(':') {
                Some((id, tab)) => (id, tab),
                None => (&d["params:".len()..], ""),
            };
            if let (Some(def), Some(sheet)) =
                (variance_engine::analysis::find(id), app.session.current)
            {
                let mut st = dialogs::ParamsState::new_analysis(&app.session, def.id, sheet, None);
                st.tab = tab.to_string();
                app.ui.dialog = dialogs::Dialog::Params(Box::new(st));
            }
        }
        d if d.starts_with("welcome:") => {
            let mut st = dialogs::WelcomeState::default();
            if let Some(k) = variance_engine::core::TableKind::ALL
                .into_iter()
                .find(|k| format!("{k:?}").eq_ignore_ascii_case(&d["welcome:".len()..]))
            {
                st.kind = k;
            }
            app.ui.dialog = dialogs::Dialog::Welcome(Box::new(st));
        }
        // "guide:en:17" opens a chapter, "guide:?text" a search.
        d if d.starts_with("guide:") => {
            let lang =
                if app.session.prefs.guide_english { guide::Lang::En } else { guide::Lang::Fr };
            let st = guide::GuideState::from_spec(lang, &d["guide:".len()..]);
            app.ui.dialog = dialogs::Dialog::Manual(Box::new(st));
        }
        "format-curve" => {
            app.cmd(commands::Cmd::FormatGraphAt(views::graph::FormatFocus::Curve(0)));
        }
        "font" => {
            if let Some(st) = app.session.current.and_then(|g| {
                format::axes::FormatAxesState::new(app, g, format::axes::AxesTab::Titles)
            }) {
                app.ui.dialog = dialogs::Dialog::FormatAxes(Box::new(st.with_title_font()));
            }
        }
        d if d.starts_with("menu:") => {
            app.ui.dialog = dialogs::Dialog::None;
            ctx.data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("variance_screenshot_menu"),
                    d["menu:".len()..].to_string(),
                );
            });
        }
        _ => {}
    }
}

/// Starts the application in the web page (see [`web::start`]).
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

/// Launches the desktop application window.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let opts = options(std::env::args().skip(1));
    let prefs = startup_preferences(&opts);
    // Screenshots open the file at once, so that --sheet and --dialog apply to it.
    let file_arg = if opts.screenshot.is_some() { None } else { opts.file.clone() };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Variance")
            .with_app_id("variance")
            .with_inner_size(opts.size.unwrap_or([1360.0, 860.0]))
            .with_min_inner_size([800.0, 500.0])
            // Icon of the window and of the task bar (the executable has it as well).
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/variance.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Variance",
        options,
        Box::new(move |cc| {
            let mut app = app::App::new(&cc.egui_ctx, prefs, file_arg);
            apply_startup_options(&cc.egui_ctx, &mut app, &opts);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod i18n_coverage;
#[cfg(test)]
mod ui_tests;
