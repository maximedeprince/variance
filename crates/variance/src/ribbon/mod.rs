//! Ribbon: the main toolbar, in labeled groups (File, Sheet, Undo,
//! Clipboard, Analysis, Change, Import, Draw, Write, Text, Export, Print, Send).
//!
//! Every button sends a [`Cmd`], like the menus and the keyboard shortcuts, so the three
//! always behave the same. Buttons that do not apply to the active sheet are disabled;
//! a small chevron marks the buttons that open a menu.

mod annotate;
mod project;

use crate::app::App;
use crate::commands::Cmd;
use crate::icons::Icon;
use crate::theme::{self, Palette};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense};
use variance_engine::core::graph::Annotation;
use variance_engine::core::style::Color;
use variance_engine::core::table::TableKind;
use variance_engine::core::{SheetId, SheetKind};

/// Small button (icon 16 points).
const BUTTON: egui::Vec2 = egui::vec2(28.0, 24.0);
/// Extra width of a button opening a menu.
const CHEVRON: f32 = 9.0;
/// Large button (icon 30 points), as high as two rows of small buttons.
const LARGE: egui::Vec2 = egui::vec2(46.0, 50.0);
/// Height of the buttons area of a group.
const ROWS: f32 = 50.0;

/// Style and interaction flags for [`tool_on`].
#[derive(Clone, Copy)]
pub struct ToolButton {
    /// Whether the button accepts clicks.
    pub enabled: bool,
    /// Whether a dropdown chevron is drawn next to the icon.
    pub menu: bool,
    /// Whether the button is rendered in its active/toggled state.
    pub checked: bool,
    /// Idle background color painted behind the icon.
    pub idle: Color32,
}

impl ToolButton {
    /// Builds an enabled flat icon button on surface color `idle`.
    pub fn on(idle: Color32) -> Self {
        Self { enabled: true, menu: false, checked: false, idle }
    }

    /// Marks the button as opening a dropdown menu.
    pub fn with_menu(mut self) -> Self {
        self.menu = true;
        self
    }
}

/// What the active sheet allows.
pub(super) struct State {
    /// Active sheet identifier, if any.
    pub sheet: Option<SheetId>,
    /// Kind of the active sheet, if any.
    pub kind: Option<SheetKind>,
    /// Kind of the table an analysis would use (data table, results output, graph source).
    pub input: Option<TableKind>,
    /// Objects are selected on the graph or layout.
    pub objects: bool,
    /// Style of the first selected text object: size, bold, italic, underline.
    pub text: Option<(f32, bool, bool, bool)>,
    /// Whether the active sheet is locked.
    pub frozen: bool,
}

impl State {
    /// Captures the ribbon enablement state from the active sheet and selection.
    fn of(app: &App) -> Self {
        let current = app.current();
        let sheet = current.map(|(id, _)| id);
        let kind = current.map(|(_, k)| k);
        let input = current.and_then(|(id, k)| match k {
            SheetKind::Data => app.session.project.table(id, None).map(|t| t.kind),
            SheetKind::Results => app.session.project.table(id, Some(0)).map(|t| t.kind),
            SheetKind::Graph => {
                let g = app.session.project.sheet(id)?.as_graph()?;
                app.session.project.table(g.source, g.source_output).map(|t| t.kind)
            }
            _ => None,
        });
        let canvas = matches!(kind, Some(SheetKind::Graph | SheetKind::Layout));
        let selection = if canvas { crate::objects::selection(app) } else { Vec::new() };
        let annotations: &[Annotation] =
            match sheet.and_then(|id| app.session.project.sheet(id)).map(|s| &s.content) {
                Some(variance_engine::core::SheetContent::Graph(g)) => &g.annotations,
                Some(variance_engine::core::SheetContent::Layout(l)) => &l.annotations,
                _ => &[],
            };
        let text = selection.iter().find_map(|t| match t {
            variance_engine::render::Tag::Annotation(i) => match annotations.get(*i)? {
                Annotation::Text { size, bold, italic, underline, .. } => {
                    Some((*size, *bold, *italic, *underline))
                }
                _ => None,
            },
            _ => None,
        });
        Self {
            sheet,
            kind,
            input,
            // Objects that can be cut, aligned or grouped (not the axes or the legend).
            objects: selection.iter().any(|t| {
                matches!(
                    t,
                    variance_engine::render::Tag::Annotation(_)
                        | variance_engine::render::Tag::LayoutItem(_)
                )
            }),
            text,
            frozen: sheet.and_then(|id| app.session.project.sheet(id)).is_some_and(|s| s.frozen),
        }
    }

    /// Returns whether the active sheet has kind `k`.
    pub(super) fn is(&self, k: SheetKind) -> bool {
        self.kind == Some(k)
    }

    /// Returns whether the active sheet is a graph or layout canvas.
    pub(super) fn canvas(&self) -> bool {
        matches!(self.kind, Some(SheetKind::Graph | SheetKind::Layout))
    }

    /// Whether the analysis `id` accepts the table of the active sheet.
    pub(super) fn accepts(&self, id: &str) -> bool {
        self.input
            .is_some_and(|k| variance_engine::analysis::find(id).is_some_and(|d| d.accepts(k)))
    }
}

// ---------------------------------------------------------------------------- widgets

/// Background of a button; returns the color behind its icon (`idle` at rest).
fn button_bg(
    ui: &egui::Ui,
    rect: Rect,
    resp: &egui::Response,
    checked: bool,
    p: &Palette,
    idle: Color32,
) -> Color32 {
    let enabled = ui.is_enabled();
    let (fill, stroke) = if enabled && resp.is_pointer_button_down_on() {
        (p.pressed, None)
    } else if checked {
        (p.selection, Some(p.accent))
    } else if enabled && (resp.hovered() || resp.has_focus()) {
        (p.hover, None)
    } else {
        return idle;
    };
    ui.painter().rect_filled(rect, 2.0, fill);
    if let Some(s) = stroke {
        ui.painter().rect_stroke(rect, 2.0, egui::Stroke::new(1.0, s), egui::StrokeKind::Inside);
    }
    fill
}

/// Draws a crisp stroked downward dropdown chevron at `(x, y)`.
fn chevron(ui: &egui::Ui, x: f32, y: f32, p: &Palette) {
    let c = if ui.is_enabled() { p.text_weak } else { p.text_weak.gamma_multiply(0.4) };
    let pts =
        vec![egui::pos2(x - 2.6, y - 1.1), egui::pos2(x, y + 1.5), egui::pos2(x + 2.6, y - 1.1)];
    ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(1.15, c)));
}

/// Small icon button of the ribbon. `menu` adds a chevron (the caller opens the menu).
pub(super) fn tool(
    ui: &mut egui::Ui,
    icon: Icon,
    tip: &str,
    enabled: bool,
    menu: bool,
    checked: bool,
) -> egui::Response {
    let idle = theme::ui_palette(ui).chrome;
    tool_on(ui, icon, tip, ToolButton { enabled, menu, checked, idle })
}

/// Small flat icon button on a surface of color `opts.idle` (ribbon, sheet toolbars).
pub fn tool_on(ui: &mut egui::Ui, icon: Icon, tip: &str, opts: ToolButton) -> egui::Response {
    ui.add_enabled_ui(opts.enabled, |ui| {
        let size = if opts.menu { egui::vec2(BUTTON.x + CHEVRON - 4.0, BUTTON.y) } else { BUTTON };
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let p = theme::ui_palette(ui);
        let bg = button_bg(ui, rect, &resp, opts.checked, p, opts.idle);
        let icon_center = egui::pos2(
            rect.left() + (BUTTON.x - 4.0) / 2.0 + if opts.menu { 1.0 } else { 2.0 },
            rect.center().y,
        );
        icon.paint(
            ui.painter(),
            Rect::from_center_size(icon_center, egui::vec2(16.0, 16.0)),
            p,
            bg,
            ui.is_enabled(),
        );
        if opts.menu {
            chevron(ui, rect.right() - 6.0, rect.center().y, p);
        }
        let tip = crate::i18n::tr(tip);
        resp.on_hover_text(tip.as_ref()).on_disabled_hover_text(tip.as_ref())
    })
    .inner
}

/// Small button with an icon and a text label.
pub(super) fn labeled(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    tip: &str,
    enabled: bool,
) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let font = FontId::proportional(13.0);
        let label = crate::i18n::tr(label);
        let tip = crate::i18n::tr(tip);
        let text_w = ui.fonts(|f| {
            f.layout_no_wrap(label.as_ref().into(), font.clone(), Color32::WHITE).size().x
        });
        let (rect, resp) =
            ui.allocate_exact_size(egui::vec2(28.0 + text_w + 8.0, BUTTON.y), Sense::click());
        let p = theme::ui_palette(ui);
        let bg = button_bg(ui, rect, &resp, false, p, p.chrome);
        let icon_rect = Rect::from_center_size(
            egui::pos2(rect.left() + 14.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        );
        icon.paint(ui.painter(), icon_rect, p, bg, ui.is_enabled());
        let color = if ui.is_enabled() { p.text } else { p.text_weak };
        ui.painter().text(
            egui::pos2(rect.left() + 28.0, rect.center().y),
            Align2::LEFT_CENTER,
            label.as_ref(),
            font,
            color,
        );
        resp.on_hover_text(tip.as_ref()).on_disabled_hover_text(tip.as_ref())
    })
    .inner
}

/// Large icon button, as high as a group.
fn large(ui: &mut egui::Ui, icon: Icon, tip: &str, enabled: bool) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, resp) = ui.allocate_exact_size(LARGE, Sense::click());
        let p = theme::ui_palette(ui);
        let bg = button_bg(ui, rect, &resp, false, p, p.chrome);
        icon.paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), egui::vec2(30.0, 30.0)),
            p,
            bg,
            ui.is_enabled(),
        );
        let tip = crate::i18n::tr(tip);
        resp.on_hover_text(tip.as_ref()).on_disabled_hover_text(tip.as_ref())
    })
    .inner
}

/// Item of a ribbon menu: optional icon, label and shortcut. Returns `true` when chosen.
pub fn item(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> bool {
    crate::menus::widgets::style_menu(ui);
    let leading =
        icon.map_or(crate::menus::widgets::Leading::None, crate::menus::widgets::Leading::Icon);
    crate::menus::widgets::action_row(ui, enabled, leading, label, shortcut)
}

/// Color swatch of a ribbon menu; returns `true` when chosen.
pub fn swatch(ui: &mut egui::Ui, color: Color, label: &str) -> bool {
    swatch_opt(ui, Some(color), label)
}

/// Optional color swatch (`None` paints a crossed-out clear box); returns `true` when chosen.
pub(super) fn swatch_opt(ui: &mut egui::Ui, color: Option<Color>, label: &str) -> bool {
    crate::menus::widgets::style_menu(ui);
    let leading =
        crate::menus::widgets::Leading::Swatch(color.map(crate::menus::widgets::to_color32));
    crate::menus::widgets::action_row(ui, true, leading, label, "")
}

/// Palette preview row of a ribbon menu; returns `true` when chosen.
pub(super) fn palette_row(ui: &mut egui::Ui, colors: &[Color], label: &str) -> bool {
    crate::menus::widgets::style_menu(ui);
    crate::menus::widgets::action_row(
        ui,
        true,
        crate::menus::widgets::Leading::Palette(colors),
        label,
        "",
    )
}

/// Inset separator inside a ribbon dropdown menu.
pub(super) fn menu_sep(ui: &mut egui::Ui) {
    crate::menus::widgets::sep(ui);
}

/// A labeled group: the buttons (`add`, usually two rows) above a small caption.
fn group(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    let p = theme::ui_palette(ui);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(1.0, 2.0);
        let inner = ui.vertical(|ui| {
            ui.set_min_height(ROWS);
            add(ui);
        });
        let font = FontId::proportional(11.0);
        let label = crate::i18n::tr(label);
        let text_w = ui.fonts(|f| {
            f.layout_no_wrap(label.as_ref().into(), font.clone(), Color32::WHITE).size().x
        });
        let width = inner.response.rect.width().max(text_w + 4.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 15.0), Sense::hover());
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, label.as_ref(), font, p.text_weak);
    });
    // Separator between groups.
    let (rect, _) = ui.allocate_exact_size(egui::vec2(13.0, ROWS + 15.0), Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range().shrink(4.0),
        egui::Stroke::new(1.0, p.border),
    );
}

/// Compact horizontal row of ribbon controls.
pub(super) fn row(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        add(ui);
    });
}

/// Draws the ribbon: Project, Edit, Sheets, Analyses, Format, Annotate, Font, Output.
pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let st = State::of(app);
    egui::ScrollArea::horizontal().id_salt("ribbon").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            group(ui, "Project", |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| project::file(ui, app));
                    let tip = "Import data from a text file or a spreadsheet";
                    if large(ui, Icon::Import, tip, true).clicked() {
                        app.cmd(Cmd::Import);
                    }
                });
            });
            group(ui, "Edit", |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| project::undo(ui, app));
                    ui.vertical(|ui| project::clipboard(ui, app, &st));
                });
            });
            group(ui, "Sheets", |ui| project::sheet(ui, app, &st));
            group(ui, "Analyses", |ui| project::analysis(ui, app, &st));
            group(ui, "Format", |ui| project::change(ui, app, &st));
            group(ui, "Annotate", |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| annotate::draw(ui, app, &st));
                    ui.vertical(|ui| annotate::write(ui, app, &st));
                });
            });
            group(ui, "Font", |ui| annotate::text(ui, app, &st));
            group(ui, "Output", |ui| {
                ui.horizontal(|ui| {
                    let tip = "Export the sheet: graphs as PDF, SVG, EPS, EMF, PNG, TIFF…, tables as CSV or XML (Ctrl+Shift+E)";
                    if large(ui, Icon::Export, tip, st.sheet.is_some()).clicked() {
                        app.cmd(Cmd::Export);
                    }
                    ui.vertical(|ui| {
                        let has = st.sheet.is_some();
                        if tool(ui, Icon::Print, "Print the sheet (Ctrl+P)", has, false, false)
                            .clicked()
                        {
                            app.cmd(Cmd::Print);
                        }
                        if tool(ui, Icon::PageSetup, "Printer and page setup", true, false, false)
                            .clicked()
                        {
                            app.cmd(Cmd::PrinterSetup);
                        }
                    });
                    ui.vertical(|ui| annotate::send(ui, app, &st));
                });
            });
        });
    });
}

/// Icon buttons at the right of the menu bar: theme, gallery, help.
pub fn corner(ui: &mut egui::Ui, app: &mut App) {
    let dark = ui.visuals().dark_mode;
    let (icon, tip) = if dark {
        (Icon::Sun, "Switch to the light theme")
    } else {
        (Icon::Moon, "Switch to the dark theme")
    };
    if tool(ui, Icon::Help, "Guide: user guide and statistics tutorial (F1)", true, false, false)
        .clicked()
    {
        app.cmd(Cmd::Help);
    }
    if tool(ui, icon, tip, true, false, false).clicked() {
        app.cmd(Cmd::SetTheme(if dark {
            variance_engine::core::prefs::Theme::Light
        } else {
            variance_engine::core::prefs::Theme::Dark
        }));
    }
    if tool(
        ui,
        Icon::Params,
        "Show or hide the Inspector (properties of the selection)",
        true,
        false,
        app.ui.show_inspector,
    )
    .clicked()
    {
        app.cmd(Cmd::ToggleInspector);
    }
    if tool(
        ui,
        Icon::Gallery,
        "Gallery of the sheets of this section",
        app.session.current.is_some(),
        false,
        false,
    )
    .clicked()
    {
        app.cmd(Cmd::Gallery);
    }
}
