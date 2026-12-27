//! Keyboard-first Command Palette (`Ctrl+K`) searching project sheets, statistical analyses,
//! and application commands with instant fuzzy matching. The analyses also answer to everyday
//! words ("compare 3 groups").

use super::everyday_words::{CALCULATORS, Search};
use super::window;
use crate::app::App;
use crate::commands::Cmd;
use crate::dialogs::Guide;
use crate::icons::{self, Icon};
use eframe::egui;
use variance_engine::analysis::registry;
use variance_engine::core::SheetKind;
use variance_engine::core::prefs::{Language, Theme};

/// State of the Command Palette dialog.
#[derive(Default)]
pub struct CommandPaletteState {
    /// Current search filter text.
    pub query: String,
    /// Currently highlighted result row index.
    pub selected: usize,
    /// Whether the search box still needs initial keyboard focus.
    focus_pending: bool,
}

impl CommandPaletteState {
    /// Opens an empty Command Palette ready to receive keystrokes immediately.
    #[must_use]
    pub fn open() -> Self {
        Self { query: String::new(), selected: 0, focus_pending: true }
    }
}

/// One actionable entry displayed in the Command Palette list.
struct PaletteItem {
    /// Leading vector icon.
    icon: Icon,
    /// Primary title displayed on the left.
    title: String,
    /// Whether `title` is a built-in UI label that should be localized (false for user sheet names).
    translate_title: bool,
    /// Secondary category or description badge.
    subtitle: String,
    /// Optional keyboard shortcut hint shown on the right.
    shortcut: &'static str,
    /// Command executed when chosen.
    cmd: Cmd,
    /// Base priority (lower values appear first when scores tie).
    priority: u8,
}

/// Shows the Command Palette window; returns `false` once closed or after executing an item.
pub(super) fn show(ctx: &egui::Context, app: &mut App, st: &mut CommandPaletteState) -> bool {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return false;
    }
    let items = collect_items(app);
    let matches = filter_items(&items, &st.query);
    if matches.is_empty() {
        st.selected = 0;
    } else if st.selected >= matches.len() {
        st.selected = matches.len() - 1;
    }

    let (move_up, move_down, execute_key) = ctx.input(|i| {
        (
            i.key_pressed(egui::Key::ArrowUp),
            i.key_pressed(egui::Key::ArrowDown),
            i.key_pressed(egui::Key::Enter),
        )
    });
    if !matches.is_empty() {
        if move_down {
            st.selected = (st.selected + 1) % matches.len();
        } else if move_up {
            st.selected = if st.selected == 0 { matches.len() - 1 } else { st.selected - 1 };
        }
    }

    let mut open = true;
    let mut chosen: Option<Cmd> = None;
    window("Command Palette")
        .collapsible(false)
        .default_width(540.0)
        .max_width(640.0)
        .open(&mut open)
        .show(ctx, |ui| {
            let edit = ui.add_sized(
                egui::vec2(ui.available_width(), 28.0),
                egui::TextEdit::singleline(&mut st.query).hint_text(
                    crate::i18n::tr("Type a command, sheet name, or statistical analysis…")
                        .as_ref(),
                ),
            );
            if st.focus_pending {
                edit.request_focus();
                st.focus_pending = false;
            }
            if edit.changed() {
                st.selected = 0;
            }
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(2.0);
            palette_list_and_footer(
                ui,
                &items,
                &matches,
                &mut st.selected,
                move_up || move_down,
                &mut chosen,
            );
        });

    if execute_key
        && chosen.is_none()
        && let Some(&idx) = matches.get(st.selected)
    {
        chosen = Some(items[idx].cmd.clone());
    }
    if let Some(cmd) = chosen {
        app.cmd(cmd);
        return false;
    }
    open
}

/// Renders the scrollable result rows and keyboard-navigation footer of the Command Palette.
fn palette_list_and_footer(
    ui: &mut egui::Ui,
    items: &[PaletteItem],
    matches: &[usize],
    selected_idx: &mut usize,
    navigated: bool,
    chosen: &mut Option<Cmd>,
) {
    let p = crate::theme::ui_palette(ui);
    let tr = crate::i18n::tr;
    if matches.is_empty() {
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(tr("No matching command or sheet.").as_ref())
                    .color(p.text_weak),
            );
        });
        ui.add_space(12.0);
    } else {
        egui::ScrollArea::vertical()
            .id_salt("cmd_palette_list")
            .max_height(340.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (pos, &idx) in matches.iter().enumerate() {
                    let item = &items[idx];
                    let selected = pos == *selected_idx;
                    let resp = draw_palette_row(ui, p, item, selected);
                    if selected && navigated {
                        resp.scroll_to_me(Some(egui::Align::Center));
                    }
                    if resp.clicked() {
                        *chosen = Some(item.cmd.clone());
                    } else if resp.hovered() {
                        *selected_idx = pos;
                    }
                }
            });
    }
    ui.add_space(4.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(tr("↑↓ Navigate   ·   Enter Run   ·   Esc Close").as_ref())
                .size(11.5)
                .color(p.text_weak),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let count = crate::i18n::tr_args("{} item(s)", &[&matches.len()]);
            ui.label(egui::RichText::new(count).size(11.5).color(p.text_weak));
        });
    });
}

/// Renders one row inside the Command Palette results list.
fn draw_palette_row(
    ui: &mut egui::Ui,
    p: &'static crate::theme::Palette,
    item: &PaletteItem,
    selected: bool,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 28.0), egui::Sense::click());
    let bg = if selected {
        ui.painter().rect_filled(rect, 4.0, p.selection);
        p.selection
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, p.hover);
        p.hover
    } else {
        p.surface
    };

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    item.icon.paint(ui.painter(), icon_rect, p, bg, true);

    let title_color = if selected { p.accent } else { p.text };
    let title_text = if item.translate_title {
        crate::i18n::tr(&item.title).into_owned()
    } else {
        item.title.clone()
    };
    let title_galley = ui.painter().layout_no_wrap(
        title_text,
        if selected { crate::theme::semibold(12.5) } else { egui::FontId::proportional(12.5) },
        title_color,
    );
    let title_pos = egui::pos2(rect.left() + 30.0, rect.center().y - title_galley.size().y / 2.0);
    let title_end = title_pos.x + title_galley.size().x;
    ui.painter().galley(title_pos, title_galley, title_color);

    let shortcut_str = crate::menus::widgets::platform_shortcut(item.shortcut);
    let mut right_edge = rect.right() - 8.0;
    if !shortcut_str.is_empty() {
        let sc_galley =
            ui.painter().layout_no_wrap(shortcut_str, egui::FontId::monospace(11.0), p.text_weak);
        let sc_x = right_edge - sc_galley.size().x;
        let sc_pos = egui::pos2(sc_x, rect.center().y - sc_galley.size().y / 2.0);
        ui.painter().galley(sc_pos, sc_galley, p.text_weak);
        right_edge = sc_x - 10.0;
    }

    if !item.subtitle.is_empty() && right_edge > title_end + 24.0 {
        let sub_text = crate::i18n::tr(&item.subtitle).into_owned();
        let sub_galley =
            ui.painter().layout_no_wrap(sub_text, egui::FontId::proportional(11.5), p.text_weak);
        let sub_x = (right_edge - sub_galley.size().x).max(title_end + 10.0);
        let sub_pos = egui::pos2(sub_x, rect.center().y - sub_galley.size().y / 2.0);
        ui.painter().galley(sub_pos, sub_galley, p.text_weak);
    }

    resp
}

/// Collects project sheets, core commands, and compatible analyses for the active context.
fn collect_items(app: &App) -> Vec<PaletteItem> {
    let mut items = Vec::new();
    let current = app.current();
    let kind = current.map(|(_, k)| k);

    // 1. Contextual & high-frequency commands.
    let dark = app.session.prefs.theme == Theme::Dark;
    let next_theme = if dark { Theme::Light } else { Theme::Dark };
    let next_theme_label = if dark { "Switch to Light Theme" } else { "Switch to Dark Theme" };
    let theme_icon = if dark { Icon::Sun } else { Icon::Moon };

    let mut add = |icon: Icon, title: &str, subtitle: &str, shortcut: &'static str, cmd: Cmd| {
        items.push(PaletteItem {
            icon,
            title: title.into(),
            translate_title: true,
            subtitle: subtitle.into(),
            shortcut,
            cmd,
            priority: 1,
        });
    };

    if kind == Some(SheetKind::Results) {
        add(Icon::File, "Copy Methods Paragraph", "Results", "", Cmd::CopyMethods);
        add(Icon::OpenLink, "Check in R…", "Results", "", Cmd::CheckInR);
        add(Icon::Script, "Check in Python…", "Results", "", Cmd::CheckInPython);
        add(Icon::Params, "Analysis Settings…", "Results", "Ctrl+Shift+A", Cmd::ChangeParams);
        add(Icon::Export, "Export Results Table…", "Results", "", Cmd::ExportTable);
    }
    if kind == Some(SheetKind::Graph) {
        add(Icon::FormatGraph, "Format Graph…", "Graph", "", Cmd::FormatGraph);
        add(Icon::Rulers, "Format Axes & Journal Presets…", "Graph", "", Cmd::FormatAxes(None));
        add(Icon::GraphType, "Change Graph Type…", "Graph", "", Cmd::ChangeGraphTypeDialog);
        add(Icon::Pairwise, "Significance Brackets…", "Graph", "", Cmd::Pairwise);
        add(Icon::MatchGraphs, "Match Graphs to an Example…", "Graph", "", Cmd::MatchGraphs);
    }
    if kind == Some(SheetKind::Layout) {
        add(Icon::Grid, "Arrange Graphs on Layout…", "Layout", "", Cmd::ArrangeLayoutDialog);
        add(Icon::PageSetup, "Page Size & Journal Presets…", "Layout", "", Cmd::PageSizeDialog);
        add(Icon::GraphSheet, "Add a Graph to Layout…", "Layout", "", Cmd::PlaceGraphDialog);
    }
    if kind == Some(SheetKind::Data) {
        add(Icon::Analyze, "Analyze Data…", "Analysis", "", Cmd::AnalyzeDialog);
        add(Icon::GraphSheet, "New Graph…", "Graph", "", Cmd::NewGraph);
        add(Icon::DataSheet, "Table Type and Format…", "Table", "", Cmd::FormatTable);
    }

    add(Icon::DataSheet, "New Table…", "File", "", Cmd::NewTableDialog);
    add(Icon::NewFile, "New Project", "File", "Ctrl+N", Cmd::NewProject);
    add(Icon::Open, "Open Project or Prism File…", "File", "Ctrl+O", Cmd::Open);
    add(Icon::Import, "Import Data (CSV / Excel)…", "File", "", Cmd::Import);
    add(Icon::NewSheet, "Add Sheets from a File…", "File", "", Cmd::Merge);
    add(Icon::Save, "Save Project", "File", "Ctrl+S", Cmd::Save);
    add(Icon::SaveAs, "Save Project As…", "File", "Ctrl+Shift+S", Cmd::SaveAs);
    add(Icon::Export, "Export Current Sheet…", "File", "Ctrl+Shift+E", Cmd::Export);
    add(Icon::GraphSheet, "Graphs for Tables…", "Sheet", "", Cmd::BatchGraphsDialog);
    add(Icon::LayoutSheet, "New Layout…", "Sheet", "", Cmd::NewLayoutDialog);
    add(Icon::InfoSheet, "New Notes Sheet", "Sheet", "", Cmd::NewInfo);
    add(Icon::Find, "Find in Project…", "Edit", "Ctrl+F", Cmd::Find);
    add(Icon::WhichTest, "Which Test?", "Analysis", "", Cmd::WhichTest);
    add(Icon::Recalc, "Recalculate All Analyses", "Analysis", "F9", Cmd::RecalcAll);
    add(Icon::Calculator, "Statistical Calculators…", "Tools", "", Cmd::Calculators);
    add(Icon::Equation, "Custom Equations…", "Analysis", "", Cmd::EquationsDialog);
    add(Icon::Script, "Script Editor…", "Tools", "", Cmd::ScriptEditor);
    add(Icon::Preferences, "Preferences…", "Tools", "", Cmd::Preferences);
    add(theme_icon, next_theme_label, "View", "", Cmd::SetTheme(next_theme));
    let (next_lang_label, next_lang) = if crate::i18n::is_french() {
        ("Switch Language to English", Language::English)
    } else {
        ("Switch Language to French", Language::French)
    };
    add(Icon::Info, next_lang_label, "View", "", Cmd::SetLanguage(next_lang));
    add(Icon::Params, "Toggle Inspector Panel", "View", "", Cmd::ToggleInspector);
    add(Icon::Gallery, "Toggle Gallery View", "View", "", Cmd::Gallery);
    add(Icon::Help, "User Guide", "Help", "F1", Cmd::Guide(Guide::User));
    add(Icon::BoxPlot, "Statistics Tutorial", "Help", "", Cmd::Guide(Guide::Statistics));
    add(Icon::Keyboard, "Keyboard Shortcuts", "Help", "", Cmd::Shortcuts);
    add(Icon::Demo, "Open Demo Project", "Help", "", Cmd::DemoProject);
    add(Icon::Recalc, "Check for Updates…", "Help", "", Cmd::CheckUpdates);
    add(Icon::InfoSheet, "About Variance", "Help", "", Cmd::About);
    append_sheets_and_analyses(app, &mut items);
    items
}

/// Appends project sheets and analyses compatible with the active table to the palette.
fn append_sheets_and_analyses(app: &App, items: &mut Vec<PaletteItem>) {
    for sheet in &app.session.project.sheets {
        let sk = sheet.kind();
        items.push(PaletteItem {
            icon: icons::sheet_icon(sk),
            title: sheet.name.clone(),
            translate_title: false,
            subtitle: format!("Go to {}", sk.section()),
            shortcut: "",
            cmd: Cmd::Goto(sheet.id),
            priority: 0,
        });
    }

    if let Some(tk) = app.active_table_kind() {
        for def in registry().iter().filter(|d| d.accepts(tk)) {
            items.push(PaletteItem {
                icon: crate::menus::family_icon(def.family),
                title: def.name.into(),
                translate_title: true,
                subtitle: format!("Analyze · {}", def.family.label()),
                shortcut: "",
                cmd: Cmd::RunAnalysis(def.id),
                priority: 2,
            });
        }
    }
}

/// Score of an entry found by its everyday words: after a match in a name, which reaches at
/// least 120, and before most of the matches of scattered letters.
const EVERYDAY_SCORE: i32 = 115;

/// Score of an entry whose everyday words answer the search.
fn everyday_score(search: &Search, cmd: &Cmd) -> Option<i32> {
    let found = match cmd {
        Cmd::RunAnalysis(id) => search.describes(id),
        Cmd::Calculators => search.describes(CALCULATORS),
        // After the analyses: it also answers when the active table suits none of them.
        Cmd::WhichTest => return search.describes_any().then_some(EVERYDAY_SCORE - 1),
        _ => false,
    };
    found.then_some(EVERYDAY_SCORE)
}

/// Filters and ranks palette items against `query` using case-insensitive fuzzy scoring.
fn filter_items(items: &[PaletteItem], query: &str) -> Vec<usize> {
    let q = query.trim();
    if q.is_empty() {
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|&i| (items[i].priority, i));
        order.truncate(40);
        return order;
    }
    let fr = crate::i18n::is_french();
    let search = Search::new(q);
    let mut scored: Vec<(i32, u8, usize)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| {
            let mut best =
                score_pair(q, &it.title, &it.subtitle).max(everyday_score(&search, &it.cmd));
            if fr {
                let tr_title = if it.translate_title {
                    crate::i18n::tr(&it.title)
                } else {
                    std::borrow::Cow::Borrowed(it.title.as_str())
                };
                let tr_sub = crate::i18n::tr(&it.subtitle);
                best = best.max(score_pair(q, tr_title.as_ref(), tr_sub.as_ref()));
            }
            Some((best?, it.priority, i))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2)));
    scored.truncate(40);
    scored.into_iter().map(|(_, _, i)| i).collect()
}

/// Scores a single `(title, subtitle)` pair against `query`.
fn score_pair(q: &str, title: &str, subtitle: &str) -> Option<i32> {
    let s_title = fuzzy_score(q, title).map(|s| s + 40);
    let combined = format!("{title} {subtitle}");
    let s_all = fuzzy_score(q, &combined);
    match (s_title, s_all) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

/// Case-insensitive fuzzy scorer: prefers prefix, word-boundary, and contiguous substring matches,
/// falling back to ordered subsequence matching.
pub(crate) fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    let q: Vec<char> = query.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if q.is_empty() {
        return Some(0);
    }
    let lower = candidate.to_lowercase();
    let q_plain = query.to_lowercase();
    if lower.starts_with(&q_plain) {
        return Some(200 - (candidate.len() as i32).min(80));
    }
    if let Some(pos) = lower.find(&q_plain) {
        let boundary_bonus = if pos == 0
            || lower
                .as_bytes()
                .get(pos.saturating_sub(1))
                .is_some_and(|b| !b.is_ascii_alphanumeric())
        {
            30
        } else {
            0
        };
        return Some(140 + boundary_bonus - (pos as i32).min(60));
    }

    let chars: Vec<char> = lower.chars().collect();
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut prev_match: Option<usize> = None;
    for (ci, &ch) in chars.iter().enumerate() {
        if qi < q.len() && ch == q[qi] {
            score += 10;
            if prev_match == Some(ci.saturating_sub(1)) {
                score += 8;
            }
            if ci == 0 || !chars[ci - 1].is_alphanumeric() {
                score += 6;
            }
            prev_match = Some(ci);
            qi += 1;
        }
    }
    (qi == q.len()).then_some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_matcher_ranks_prefix_above_substring_and_subsequence() {
        let prefix = fuzzy_score("anova", "ANOVA (One-Way)").unwrap();
        let substr = fuzzy_score("anova", "Nested One-Way ANOVA").unwrap();
        let subseq = fuzzy_score("anova", "Analyze Observations Via Axis").unwrap();
        assert!(prefix > substr);
        assert!(substr > subseq);
        assert!(fuzzy_score("zzz", "ANOVA").is_none());
    }

    #[test]
    fn user_sheet_names_are_not_translated_in_french_mode() {
        let sheet_item = PaletteItem {
            icon: Icon::ResultsSheet,
            title: "Results".into(),
            translate_title: false,
            subtitle: "Go to Results".into(),
            shortcut: "",
            cmd: Cmd::Goto(variance_engine::core::SheetId(1)),
            priority: 0,
        };
        let cmd_item = PaletteItem {
            icon: Icon::File,
            title: "Copy Methods Paragraph".into(),
            translate_title: true,
            subtitle: "Results".into(),
            shortcut: "",
            cmd: Cmd::CopyMethods,
            priority: 1,
        };
        let items = [sheet_item, cmd_item];
        crate::i18n::set_french(true);
        // Searching for the French command matches the command item, not by mangling the sheet name.
        let m = filter_items(&items, "paragraphe");
        assert_eq!(m, vec![1]);
        // Searching for the literal user sheet name finds the sheet.
        let s = filter_items(&items, "Results");
        assert_eq!(s[0], 0);
        crate::i18n::set_french(false);
    }

    #[test]
    fn everyday_words_find_analyses_and_calculators() {
        let item = |title: &str, cmd| PaletteItem {
            icon: Icon::Analyze,
            title: title.into(),
            translate_title: true,
            subtitle: String::new(),
            shortcut: "",
            cmd,
            priority: 2,
        };
        let items = [
            item("Which Test?", Cmd::WhichTest),
            item("Statistical Calculators…", Cmd::Calculators),
            item("Two-Group Comparisons", Cmd::RunAnalysis("ttest")),
            item("One-Way ANOVA", Cmd::RunAnalysis("anova1")),
        ];
        // The help follows the analyses.
        assert_eq!(filter_items(&items, "comparer 3 groupes"), vec![3, 0]);
        assert_eq!(filter_items(&items, "avant après"), vec![2, 0]);
        assert_eq!(filter_items(&items, "sample size"), vec![1, 0]);
        // It is alone when no analysis that suits the active table answers the search.
        assert_eq!(filter_items(&items, "courbe de survie"), vec![0]);
        assert_eq!(filter_items(&items, "help me choose"), vec![0]);
        // A part of the name comes first.
        assert_eq!(filter_items(&items, "two groups")[0], 2);
    }
}
