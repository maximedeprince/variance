//! Start / New Table dialog: table-type cards, format settings, live preview, and recent
//! projects/templates.

use crate::app::App;
use crate::commands::Cmd;
use crate::dialogs::{Guide, table_icons, window};
use crate::i18n::tr;
use crate::icons::{self, Icon};
use crate::thumbs;
use eframe::egui;
use std::path::PathBuf;
use variance_engine::NewTable;
use variance_engine::core::graph::GraphKind;
use variance_engine::core::prefs::Preferences;
use variance_engine::core::table::{XFormat, YFormat};
use variance_engine::core::{SheetKind, TableKind};
use variance_engine::samples::sample_names;

/// Order of the table types in the Start window: from comparing groups to describing
/// many variables.
const START_ORDER: [TableKind; 8] = [
    TableKind::Column,
    TableKind::Grouped,
    TableKind::Nested,
    TableKind::XY,
    TableKind::Survival,
    TableKind::Contingency,
    TableKind::PartsOfWhole,
    TableKind::MultipleVariables,
];

/// Entry formats of values computed elsewhere.
const SUMMARY_FORMATS: [YFormat; 8] = [
    YFormat::MeanSdN,
    YFormat::MeanSemN,
    YFormat::MeanCvN,
    YFormat::MeanSd,
    YFormat::MeanSem,
    YFormat::MeanCv,
    YFormat::MeanPlusMinus,
    YFormat::MeanUpperLower,
];

/// New table / Start window.
pub struct WelcomeState {
    /// Selected data table kind.
    pub(crate) kind: TableKind,
    /// Number of initial data sets to create in the new table.
    pub(crate) datasets: usize,
    /// Number of replicate subcolumns per data set.
    pub(crate) replicates: usize,
    /// X-column format (numbers, numbers with error, dates, elapsed time).
    pub(crate) x_format: XFormat,
    /// Populate the new table with built-in sample data instead of an empty grid.
    pub(crate) use_sample: bool,
    /// Index of the selected sample dataset for `kind`.
    pub(crate) sample: usize,
    /// Automatically create a linked graph alongside the new data table.
    pub(crate) with_graph: bool,
    /// How Y values are entered.
    pub(crate) y_choice: YChoice,
    /// Format of the values computed elsewhere.
    pub(crate) summary: YFormat,
    /// Unit of the times of survival tables.
    pub(crate) time_unit: &'static str,
    /// Survival tables: enter the start and end dates of each subject.
    pub(crate) survival_dates: bool,
    /// The default format of the table type has been applied.
    pub(crate) defaults_applied: bool,
}

/// How the Y values of a new table are entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YChoice {
    /// One value per point (or replicate values stacked into columns).
    Single,
    /// Replicate values in side-by-side subcolumns.
    Replicates,
    /// Mean and error values computed elsewhere.
    Summary,
    /// Paired or repeated measures: one subject per row (column tables).
    Paired,
}

impl WelcomeState {
    /// "New Table Without Graph".
    pub fn without_graph() -> Self {
        Self { with_graph: false, ..Self::default() }
    }

    /// Entry format and number of subcolumns of the table to create.
    pub fn table_format(&self) -> (YFormat, usize) {
        match self.kind {
            TableKind::Nested => (YFormat::Replicates, self.replicates.max(1)),
            TableKind::XY | TableKind::Grouped | TableKind::Column => match self.y_choice {
                YChoice::Replicates if self.kind != TableKind::Column => {
                    (YFormat::Replicates, self.replicates.max(2))
                }
                YChoice::Summary => (self.summary, 1),
                _ => (YFormat::Replicates, 1),
            },
            _ => (YFormat::Replicates, 1),
        }
    }

    /// Starts from the format chosen as the default for the new tables of this type
    /// ("Save as default" in Format Data Table).
    pub fn apply_default(&mut self, prefs: &Preferences) {
        use variance_engine::core::table::DateUnit;
        let Some(d) = prefs.table_default(self.kind) else { return };
        match self.kind {
            TableKind::XY | TableKind::Grouped | TableKind::Column => {
                if self.kind == TableKind::XY {
                    self.x_format = d.x_format;
                }
                if d.y_format != YFormat::Replicates {
                    self.y_choice = YChoice::Summary;
                    self.summary = d.y_format;
                } else if d.replicates >= 2 && self.kind != TableKind::Column {
                    self.y_choice = YChoice::Replicates;
                    self.replicates = d.replicates;
                } else {
                    self.y_choice = YChoice::Single;
                }
            }
            TableKind::Survival => {
                self.survival_dates = d.x_format == XFormat::StartEndDates;
                if self.survival_dates {
                    self.time_unit = match d.date_unit {
                        DateUnit::Days => "days",
                        DateUnit::Weeks => "weeks",
                        DateUnit::Months => "months",
                        DateUnit::Years => "years",
                    };
                }
            }
            TableKind::Nested => self.replicates = d.replicates.max(1),
            _ => {}
        }
    }

    /// Graph created with the table.
    pub fn graph_kind(&self, app: &App) -> GraphKind {
        if self.kind == TableKind::Column && self.y_choice == YChoice::Paired {
            return GraphKind::ColumnBeforeAfter;
        }
        app.session
            .prefs
            .default_graph(self.kind)
            .unwrap_or_else(|| GraphKind::for_table(self.kind)[0])
    }
}

impl Default for WelcomeState {
    fn default() -> Self {
        Self {
            kind: TableKind::XY,
            datasets: 3,
            replicates: 2,
            x_format: XFormat::Numbers,
            use_sample: false,
            sample: 0,
            with_graph: true,
            y_choice: YChoice::Single,
            summary: YFormat::MeanSdN,
            time_unit: "days",
            survival_dates: false,
            defaults_applied: false,
        }
    }
}

/// Shows the Start / New Table dialog; returns `false` once closed.
pub(super) fn welcome(ctx: &egui::Context, app: &mut App, st: &mut WelcomeState) -> bool {
    if !st.defaults_applied {
        st.apply_default(&app.session.prefs);
        st.defaults_applied = true;
    }
    let mut open = true;
    let mut close = false;
    window("Start").default_width(932.0).open(&mut open).show(ctx, |ui| {
        if welcome_header(ui, app) {
            close = true;
        }
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(10.0);
        if welcome_pane(ui, app, st) {
            close = true;
        }
    });
    open && !close
}

/// Top bar of the Start window with quiet utility shortcuts to Open, Recent, Demo project,
/// Guide, Tutorial, and quick theme/language options.
fn welcome_header(ui: &mut egui::Ui, app: &mut App) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr("New table").as_ref())
                .font(crate::theme::semibold(16.0)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let opts_btn = icons::icon_menu_button(ui, Icon::Preferences)
                .on_hover_text(tr("Theme and language"));
            egui::Popup::menu(&opts_btn)
                .align(egui::RectAlign::BOTTOM_END)
                .show(|ui| options_menu(ui, app));
            header_divider(ui);
            if icons::button(ui, Icon::Info, "Tutorial")
                .on_hover_text(tr("Complete statistics tutorial, in French and English"))
                .clicked()
            {
                app.cmd(Cmd::Guide(Guide::Statistics));
                close = true;
            }
            if icons::button(ui, Icon::Help, "Guide")
                .on_hover_text(
                    tr("The user guide and the statistics tutorial, in French and English (F1)"),
                )
                .clicked()
            {
                app.cmd(Cmd::Guide(Guide::User));
                close = true;
            }
            header_divider(ui);
            if icons::button(ui, Icon::Demo, "Demo project")
                .on_hover_text(
                    tr("A project with every table type, typical analyses, graphs and a layout"),
                )
                .clicked()
            {
                app.cmd(Cmd::DemoProject);
                close = true;
            }
            header_divider(ui);
            let recent_btn = icons::menu_button(ui, Icon::Recent, "Recent")
                .on_hover_text(tr("Open a recent file or user template"));
            egui::Popup::menu(&recent_btn).show(|ui| {
                if recent_menu(ui, app) {
                    close = true;
                }
            });
            if icons::button(ui, Icon::Open, "Open…")
                .on_hover_text(
                    tr("Open a Variance, Prism (.prism/.prismt/.pzfx), or XML file (Ctrl+O), or drop a file onto the window"),
                )
                .clicked()
            {
                app.cmd(Cmd::Open);
                close = true;
            }
        });
    });
    close
}

/// Subtle vertical divider separating logical button groups in the Start window header.
fn header_divider(ui: &mut egui::Ui) {
    let p = crate::theme::ui_palette(ui);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(7.0, 22.0), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().vline(
            rect.center().x,
            rect.y_range().shrink(3.0),
            egui::Stroke::new(1.0, p.border),
        );
    }
}

/// Quick appearance menu (theme and interface language) shown from the Start window header.
fn options_menu(ui: &mut egui::Ui, app: &mut App) {
    use crate::menus::widgets::{check, section_header, sep, style_menu};
    use variance_engine::core::prefs::{Language, Theme};

    style_menu(ui);
    section_header(ui, "Theme");
    let current_theme = app.session.prefs.theme;
    for (label, theme) in
        [("Light", Theme::Light), ("Dark", Theme::Dark), ("Same as System", Theme::System)]
    {
        check(ui, app, current_theme == theme, label, "", Cmd::SetTheme(theme));
    }
    sep(ui);
    section_header(ui, "Language");
    let current_lang = app.session.prefs.language;
    for (label, lang) in [
        ("System (auto)", Language::System),
        ("English", Language::English),
        ("Français", Language::French),
    ] {
        check(ui, app, current_lang == lang, label, "", Cmd::SetLanguage(lang));
    }
}

/// Dropdown menu contents for the Start window's Recent button: recent files and user templates.
fn recent_menu(ui: &mut egui::Ui, app: &mut App) -> bool {
    use crate::menus::widgets::{Leading, action_row_with_tip, empty_hint, sep, style_menu};

    let mut chosen = false;
    style_menu(ui);
    let recent = app.session.prefs.recent_files.clone();
    let examples = crate::commands::examples_folder(app);
    let mut templates: Vec<PathBuf> = std::fs::read_dir(&examples)
        .map(|d| {
            d.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "vart" || x == "var"))
                .collect()
        })
        .unwrap_or_default();
    templates.sort();

    if recent.is_empty() && templates.is_empty() {
        empty_hint(ui, "No recent files");
        return false;
    }

    let has_recent = !recent.is_empty();
    for f in recent.into_iter().take(10) {
        let label = compact_filename(std::path::Path::new(&f));
        if action_row_with_tip(ui, true, Leading::Icon(Icon::File), &label, "", &f) {
            app.cmd(Cmd::OpenPath(f.into()));
            chosen = true;
        }
    }
    if !templates.is_empty() {
        if has_recent {
            sep(ui);
        }
        for path in templates.into_iter().take(12) {
            let label = compact_filename(&path);
            let tip = path.display().to_string();
            if action_row_with_tip(
                ui,
                true,
                Leading::Icon(Icon::DataSheet),
                &label,
                "template",
                &tip,
            ) {
                app.cmd(Cmd::OpenPath(path));
                chosen = true;
            }
        }
    }
    chosen
}

/// Formats a file path as a concise filename for dropdown rows, keeping the extension visible.
fn compact_filename(path: &std::path::Path) -> String {
    let full = path
        .file_name()
        .map_or_else(|| path.display().to_string(), |s| s.to_string_lossy().to_string());
    if full.chars().count() <= 44 {
        return full;
    }
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let stem = path.file_stem().map_or_else(|| full.clone(), |s| s.to_string_lossy().to_string());
    let keep = 42usize.saturating_sub(ext.chars().count()).max(12);
    let head: String = stem.chars().take(keep).collect();
    format!("{head}…{ext}")
}

/// What a table type is for, in a few words (second line of its card).
fn purpose(kind: TableKind) -> &'static str {
    match kind {
        TableKind::Column => "compare groups",
        TableKind::Grouped => "groups across two factors",
        TableKind::Nested => "units measured several times",
        TableKind::XY => "curves and regression",
        TableKind::Survival => "time until an event",
        TableKind::Contingency => "counts in categories",
        TableKind::PartsOfWhole => "shares of a total",
        TableKind::MultipleVariables => "many variables per subject",
    }
}

/// A tile of the Start window: schematic diagram beside the table name and purpose.
fn card(ui: &mut egui::Ui, kind: TableKind, selected: bool, width: f32) -> egui::Response {
    let p = crate::theme::ui_palette(ui);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 56.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let (fill, stroke) = if selected {
            (p.selection, egui::Stroke::new(1.2, p.accent))
        } else if hovered {
            (p.hover, egui::Stroke::new(1.0, p.border_strong))
        } else {
            (if p.dark { p.panel } else { p.surface }, egui::Stroke::new(1.0, p.border))
        };
        let painter = ui.painter();
        painter.rect(rect, 3.0, fill, stroke, egui::StrokeKind::Inside);
        if selected {
            let rail = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 4.0),
                egui::pos2(rect.left() + 3.0, rect.bottom() - 4.0),
            );
            painter.rect_filled(rail, 0.5, p.accent);
        }

        let badge = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 11.0 + 17.0, rect.center().y),
            egui::vec2(34.0, 34.0),
        );
        table_icons::paint(painter, badge, kind, p, selected);

        let text_x = badge.right() + 10.0;
        let text_w = (rect.right() - text_x - 8.0).max(40.0);
        let title_col = p.text;
        let title = painter.layout(
            tr(kind.label()).into_owned(),
            crate::theme::semibold(13.0),
            title_col,
            text_w,
        );
        let sub = painter.layout(
            tr(purpose(kind)).into_owned(),
            egui::FontId::proportional(11.0),
            p.text_weak,
            text_w,
        );
        let total_h = title.size().y + 1.5 + sub.size().y;
        let y0 = rect.center().y - total_h / 2.0;
        painter.galley(egui::pos2(text_x, y0), title, title_col);
        painter.galley(egui::pos2(text_x, y0 + total_h - sub.size().y), sub, p.text_weak);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Quiet one-line description of the currently selected table type.
fn kind_caption(ui: &mut egui::Ui, description: &str) {
    let p = crate::theme::ui_palette(ui);
    ui.label(egui::RichText::new(tr(description)).size(12.5).color(p.text_weak));
}

/// Fixed label column width for settings rows in the Start window.
const SETTING_LABEL_W: f32 = 92.0;

/// Standard width for combo boxes in the Start window settings column.
const SETTING_COMBO_W: f32 = 252.0;

/// A setting of the left column: fixed-width left-aligned label, then its control,
/// both vertically centered on the row.
fn setting(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    crate::theme::form_row(ui, SETTING_LABEL_W, label, add);
}

/// Numeric stepper sized consistently with the Start window dropdown controls.
fn setting_number(ui: &mut egui::Ui, value: &mut usize, range: std::ops::RangeInclusive<usize>) {
    crate::theme::int_stepper(ui, value, range);
}

/// How the Y values of an XY or two-factor table are entered.
fn y_entry(ui: &mut egui::Ui, st: &mut WelcomeState) {
    let label = |c: YChoice| match c {
        YChoice::Replicates => tr("Replicates side by side"),
        YChoice::Summary => tr("Center and error, computed elsewhere"),
        _ => tr("One value per point"),
    };
    setting(ui, "Y values", |ui| {
        crate::theme::combo_box("start_y")
            .selected_text(label(st.y_choice).as_ref())
            .width(SETTING_COMBO_W)
            .show_ui(ui, |ui| {
                for c in [YChoice::Single, YChoice::Replicates, YChoice::Summary] {
                    ui.selectable_value(&mut st.y_choice, c, label(c).as_ref());
                }
            });
    });
    if st.y_choice == YChoice::Replicates {
        setting(ui, "Replicates", |ui| {
            setting_number(ui, &mut st.replicates, 2..=100);
        });
    }
    summary_entry(ui, st);
}

/// Format of the values computed elsewhere, when that entry is chosen.
fn summary_entry(ui: &mut egui::Ui, st: &mut WelcomeState) {
    if st.y_choice == YChoice::Summary {
        setting(ui, "Entered as", |ui| {
            crate::theme::combo_box("start_summary")
                .selected_text(tr(st.summary.label()))
                .width(SETTING_COMBO_W)
                .show_ui(ui, |ui| {
                    for f in SUMMARY_FORMATS {
                        ui.selectable_value(&mut st.summary, f, tr(f.label()));
                    }
                });
        });
    }
}

/// X-value format chooser for XY tables.
fn xy_settings(ui: &mut egui::Ui, st: &mut WelcomeState) {
    let label = |f: XFormat| match f {
        XFormat::NumbersWithError => tr("Numbers ± error (horizontal bars)"),
        XFormat::Dates => tr("Dates"),
        XFormat::ElapsedTime => tr("Elapsed times"),
        _ => tr("Numbers"),
    };
    setting(ui, "X values", |ui| {
        crate::theme::combo_box("start_x")
            .selected_text(label(st.x_format).as_ref())
            .width(SETTING_COMBO_W)
            .show_ui(ui, |ui| {
                for f in [
                    XFormat::Numbers,
                    XFormat::NumbersWithError,
                    XFormat::Dates,
                    XFormat::ElapsedTime,
                ] {
                    ui.selectable_value(&mut st.x_format, f, label(f).as_ref());
                }
            });
    });
    y_entry(ui, st);
}

/// Time format and unit controls for Survival tables.
fn survival_settings(ui: &mut egui::Ui, st: &mut WelcomeState) {
    let p = crate::theme::ui_palette(ui);
    setting(ui, "Times", |ui| {
        let text = if st.survival_dates { tr("Start and end dates") } else { tr("Elapsed times") };
        crate::theme::combo_box("start_survival")
            .selected_text(text.as_ref())
            .width(SETTING_COMBO_W)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut st.survival_dates, false, tr("Elapsed times").as_ref());
                ui.selectable_value(
                    &mut st.survival_dates,
                    true,
                    tr("Start and end dates").as_ref(),
                );
            });
    });
    setting(ui, "Unit", |ui| {
        crate::theme::combo_box("start_unit")
            .selected_text(tr(st.time_unit).as_ref())
            .width(SETTING_COMBO_W)
            .show_ui(ui, |ui| {
                for u in ["days", "weeks", "months", "years"] {
                    ui.selectable_value(&mut st.time_unit, u, tr(u).as_ref());
                }
            });
    });
    ui.label(
        egui::RichText::new(
            tr("Each subject is a row: its time, then 1 if the event happened or 0 if it was censored, in the column of its group.").as_ref(),
        )
        .color(p.text_weak),
    );
}

/// Settings of the chosen table type (left column of the Start window).
fn settings(ui: &mut egui::Ui, st: &mut WelcomeState) {
    let p = crate::theme::ui_palette(ui);
    crate::theme::section_label(ui, "Settings");
    ui.add_space(6.0);
    ui.add_enabled_ui(!st.use_sample, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        match st.kind {
            TableKind::XY => xy_settings(ui, st),
            TableKind::Column => {
                let label = |c: YChoice| match c {
                    YChoice::Paired => tr("Matched values, one subject per row"),
                    YChoice::Summary => tr("Center and error, computed elsewhere"),
                    _ => tr("Independent groups, values in columns"),
                };
                setting(ui, "Values", |ui| {
                    crate::theme::combo_box("start_column")
                        .selected_text(label(st.y_choice).as_ref())
                        .width(SETTING_COMBO_W)
                        .show_ui(ui, |ui| {
                            for c in [YChoice::Single, YChoice::Paired, YChoice::Summary] {
                                ui.selectable_value(&mut st.y_choice, c, label(c).as_ref());
                            }
                        });
                });
                summary_entry(ui, st);
            }
            TableKind::Grouped => y_entry(ui, st),
            TableKind::Survival => survival_settings(ui, st),
            TableKind::Nested => {
                setting(ui, "Units / group", |ui| {
                    setting_number(ui, &mut st.replicates, 1..=100);
                });
                ui.label(
                    egui::RichText::new(
                        tr("One subcolumn per experimental unit (an animal, a culture…); its rows hold the repeated measurements of that unit.").as_ref(),
                    )
                    .size(12.0)
                    .color(p.text_weak),
                );
            }
            _ => {
                ui.label(
                    egui::RichText::new(tr("Nothing to set: the table starts empty.").as_ref())
                        .size(12.5)
                        .color(p.text_weak),
                );
            }
        }
        if st.kind != TableKind::PartsOfWhole {
            let label = if st.kind == TableKind::MultipleVariables { "Variables" } else { "Series" };
            setting(ui, label, |ui| {
                setting_number(ui, &mut st.datasets, 1..=200);
            });
        }
    });
}

/// Selects a table type in the Start window, with the defaults of that type.
fn select_kind(app: &App, st: &mut WelcomeState, kind: TableKind) {
    st.kind = kind;
    let d = NewTable::of(kind);
    st.datasets = d.datasets;
    st.replicates = if kind == TableKind::Nested { d.replicates } else { 2 };
    st.y_choice = YChoice::Single;
    st.sample = 0;
    st.survival_dates = false;
    st.apply_default(&app.session.prefs);
}

/// Body of the Start window: the tiles of the table types, the settings of the chosen
/// one beside a preview of its table and graph, and how to start. Returns `true` when a
/// table was created.
fn welcome_pane(ui: &mut egui::Ui, app: &mut App, st: &mut WelcomeState) -> bool {
    let gap = 8.0;
    let total_w = ui.available_width().floor();
    let card_w = ((total_w - 3.0 * gap) / 4.0).floor().max(196.0);
    for row in START_ORDER.chunks(4) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &k in row {
                if card(ui, k, st.kind == k, card_w).clicked() && st.kind != k {
                    select_kind(app, st, k);
                }
            }
        });
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
    ui.add_space(4.0);
    kind_caption(ui, st.kind.description());
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(10.0);
    ui.columns(2, |cols| {
        settings(&mut cols[0], st);
        preview_column(&mut cols[1], app, st);
    });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(6.0);
    welcome_footer(ui, app, st)
}

/// Right column of the Start window: live table-format schematic and default graph preview.
fn preview_column(ui: &mut egui::Ui, app: &App, st: &WelcomeState) {
    let p = crate::theme::ui_palette(ui);
    crate::theme::section_label(ui, "Preview");
    ui.add_space(6.0);
    let inner_w = (ui.available_width().floor() - 24.0).max(180.0);
    egui::Frame::new()
        .fill(if p.dark { p.panel } else { p.surface })
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(3)
        .inner_margin(egui::Margin::same(11))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            let (y_format, replicates) = st.table_format();
            let graph = st.graph_kind(app);
            let side_by_side =
                replicates <= 1 && y_format == YFormat::Replicates && inner_w >= 390.0;
            if side_by_side {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    thumbs::table_format(ui, st.kind, st.x_format, y_format, replicates);
                    thumbs::graph_picture(ui, st.kind, graph, egui::vec2(162.0, 108.0));
                });
            } else {
                thumbs::table_format(ui, st.kind, st.x_format, y_format, replicates);
                ui.add_space(10.0);
                thumbs::graph_picture(ui, st.kind, graph, egui::vec2(174.0, 112.0));
            }
        });
}

/// Flush joined two-segment toggle choosing between an empty table and a built-in example dataset.
fn segmented_toggle(ui: &mut egui::Ui, use_sample: &mut bool) {
    let p = crate::theme::ui_palette(ui);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, p.border_strong))
        .corner_radius(2)
        .inner_margin(egui::Margin::ZERO)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.horizontal(|ui| {
                let items = [(false, "Empty table"), (true, "Example")];
                for (idx, (value, label)) in items.into_iter().enumerate() {
                    let active = *use_sample == value;
                    let font = if active {
                        crate::theme::semibold(12.5)
                    } else {
                        egui::FontId::proportional(12.5)
                    };
                    let col = if active { p.accent } else { p.text_weak };
                    let galley = ui.painter().layout_no_wrap(tr(label).into_owned(), font, col);
                    let size = egui::vec2(galley.size().x + 20.0, 24.0);
                    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if active {
                            painter.rect_filled(rect, 0.0, p.selection);
                        } else if resp.hovered() {
                            painter.rect_filled(rect, 0.0, p.hover);
                        }
                        if idx > 0 {
                            painter.line_segment(
                                [rect.left_top(), rect.left_bottom()],
                                egui::Stroke::new(1.0, p.border_strong),
                            );
                        }
                        let text_col = if active {
                            p.accent
                        } else if resp.hovered() {
                            p.text
                        } else {
                            p.text_weak
                        };
                        let pos = egui::pos2(
                            rect.center().x - galley.size().x / 2.0,
                            rect.center().y - galley.size().y / 2.0,
                        );
                        painter.galley(pos, galley, text_col);
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        *use_sample = value;
                    }
                }
            });
        });
}

/// Bottom action bar of the Start window: empty vs. example toggle, graph checkbox, Create button.
fn welcome_footer(ui: &mut egui::Ui, app: &mut App, st: &mut WelcomeState) -> bool {
    let p = crate::theme::ui_palette(ui);
    let mut created = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(tr("Start with").as_ref()).color(p.text_weak));
        segmented_toggle(ui, &mut st.use_sample);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::theme::primary_button(ui, "Create").clicked() {
                created = create_table(app, st);
            }
            ui.add_space(6.0);
            ui.checkbox(&mut st.with_graph, tr("Also draw its graph").as_ref());
            if st.use_sample {
                ui.add_space(6.0);
                // The list takes the space that is left, and shortens the names that exceed it.
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    sample_list(ui, st);
                });
            }
        });
    });
    created
}

/// List of the built-in examples of the selected type of table.
fn sample_list(ui: &mut egui::Ui, st: &mut WelcomeState) {
    let names = sample_names(st.kind);
    let current = names.get(st.sample).copied().unwrap_or_default();
    crate::theme::combo_box("start_sample").selected_text(tr(current).as_ref()).truncate().show_ui(
        ui,
        |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            for (i, n) in names.iter().enumerate() {
                ui.selectable_value(&mut st.sample, i, tr(n).as_ref());
            }
        },
    );
}

/// Creates the table chosen in the Start window.
fn create_table(app: &mut App, st: &WelcomeState) -> bool {
    let (y_format, replicates) = st.table_format();
    let opts = NewTable {
        kind: st.kind,
        y_format,
        replicates,
        x_format: match st.kind {
            TableKind::XY => st.x_format,
            TableKind::Survival if st.survival_dates => XFormat::StartEndDates,
            _ => XFormat::Numbers,
        },
        datasets: if st.kind == TableKind::PartsOfWhole { 1 } else { st.datasets },
        rows: 30,
        with_graph: st.with_graph,
        sample: st.use_sample.then_some(st.sample),
    };
    let n = app.session.sheets(SheetKind::Data).len() + 1;
    match app.session.new_table(&format!("Table {n}"), &opts) {
        Ok((t, g)) => {
            if !st.use_sample {
                if st.kind == TableKind::XY
                    && matches!(st.x_format, XFormat::Dates | XFormat::ElapsedTime)
                {
                    let title = if st.x_format == XFormat::Dates {
                        "Days (from the first date)"
                    } else {
                        "Hours"
                    };
                    let _ = app.session.edit_table(t, "X title", |tb| tb.x_title = title.into());
                }
                if st.kind == TableKind::Survival {
                    let title = format!(
                        "{}{} elapsed",
                        st.time_unit[..1].to_uppercase(),
                        &st.time_unit[1..]
                    );
                    let unit = match st.time_unit {
                        "weeks" => variance_engine::core::table::DateUnit::Weeks,
                        "months" => variance_engine::core::table::DateUnit::Months,
                        "years" => variance_engine::core::table::DateUnit::Years,
                        _ => variance_engine::core::table::DateUnit::Days,
                    };
                    let _ = app.session.edit_table(t, "Time unit", |tb| {
                        tb.x_title = title;
                        tb.date_unit = unit;
                    });
                }
                if let (Some(g), YChoice::Paired, TableKind::Column) = (g, st.y_choice, st.kind) {
                    let _ = app.session.edit_graph(g, "Graph type", |spec| {
                        spec.set_kind(GraphKind::ColumnBeforeAfter);
                    });
                }
                if st.kind == TableKind::Column && st.y_choice == YChoice::Paired {
                    let _ = app.session.edit_table(t, "Subjects", |tb| {
                        for (r, title) in tb.row_titles.iter_mut().enumerate().take(10) {
                            *title = format!("Subject {}", r + 1);
                        }
                    });
                }
            }
            // The creation is one step to undo.
            true
        }
        Err(e) => {
            app.status(e.to_string());
            false
        }
    }
}
