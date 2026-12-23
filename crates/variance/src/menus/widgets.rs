//! Custom menu primitives: icon-aligned rows, vector checkmarks, color swatches,
//! miniature palette strips, submenu chevrons, and inset separators.

use crate::app::App;
use crate::commands::Cmd;
use crate::icons::Icon;
use crate::theme::{self, Palette};
use eframe::egui::{
    self, Color32, CursorIcon, FontId, Rect, Sense, Shape, Stroke, StrokeKind, TextStyle, pos2,
    vec2,
};
use variance_engine::core::style::Color;

/// Standard height of a dropdown menu row in logical points.
const ROW_H: f32 = 22.0;
/// Left inset before the icon gutter.
const PAD_X: f32 = 7.0;
/// Fixed width reserved for the leading icon, checkmark, swatch, or palette strip.
const GUTTER: f32 = 18.0;
/// Horizontal gap between the icon gutter and the item label.
const ICON_GAP: f32 = 7.0;
/// Right inset after a shortcut label or submenu chevron.
const RIGHT_PAD: f32 = 8.0;
/// Minimum breathing room between a label and its right-aligned shortcut or chevron.
const TRAILING_GAP: f32 = 22.0;
/// Width reserved for a submenu right chevron.
const CHEVRON_W: f32 = 10.0;
/// Minimum row width so short menus stay balanced.
const MIN_ROW_W: f32 = 112.0;

/// Content painted inside the uniform left gutter of a menu row.
#[derive(Clone, Copy)]
pub(crate) enum Leading<'a> {
    /// Blank gutter that keeps labels aligned with icon rows.
    None,
    /// Vector icon from [`crate::icons::Icon`].
    Icon(Icon),
    /// Vector checkmark shown only when `true`.
    Check(bool),
    /// Rounded color swatch (`None` paints a crossed-out "no color" box).
    Swatch(Option<Color32>),
    /// Miniature multi-color strip previewing a graph palette.
    Palette(&'a [Color]),
}

/// Right-aligned trailing indicator on a menu row.
#[derive(Clone, Copy)]
enum Trailing<'a> {
    /// No trailing shortcut or submenu arrow.
    None,
    /// Keyboard shortcut hint (empty string omits it).
    Shortcut(&'a str),
    /// Vector chevron indicating a nested submenu.
    Submenu,
}

/// Converts an engine [`Color`] into an [`egui::Color32`].
pub(crate) fn to_color32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Configures a top-level [`egui::MenuBar`] with balanced button padding and crisp highlight states.
pub(crate) fn bar_style(s: &mut egui::Style) {
    egui::containers::menu::menu_style(s);
    s.spacing.button_padding = vec2(8.0, 3.0);
    s.spacing.item_spacing.x = 1.0;
    let r = egui::CornerRadius::same(2);
    s.visuals.widgets.hovered.corner_radius = r;
    s.visuals.widgets.open.corner_radius = r;
    s.visuals.widgets.active.corner_radius = r;
    s.visuals.widgets.open.weak_bg_fill = s.visuals.widgets.active.weak_bg_fill;
}

/// Applies tight vertical row spacing inside a popup or context menu.
pub(crate) fn style_menu(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = 1.0;
}

/// Opens a top-level menu button with tight vertical menu spacing.
pub(crate) fn top_menu(ui: &mut egui::Ui, label: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    let want_open = ui
        .ctx()
        .data(|d| d.get_temp::<String>(egui::Id::new("variance_screenshot_menu")))
        .is_some_and(|m| m.eq_ignore_ascii_case(label));
    let shown = crate::i18n::tr(label);
    let resp = ui
        .menu_button(shown.as_ref(), |ui| {
            style_menu(ui);
            add_contents(ui);
        })
        .response;
    if want_open {
        let popup_id = egui::Popup::default_response_id(&resp);
        egui::Popup::open_id(ui.ctx(), popup_id);
        ui.ctx().data_mut(|d| d.remove::<String>(egui::Id::new("variance_screenshot_menu")));
    }
}

/// Renders a full-width horizontal hairline separator between menu sections.
pub(crate) fn sep(ui: &mut egui::Ui) {
    let p = theme::ui_palette(ui);
    let (rect, _) = ui.allocate_at_least(vec2(24.0, 5.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let y = rect.center().y;
        ui.painter().line_segment(
            [pos2(rect.left() + 2.0, y), pos2(rect.right() - 2.0, y)],
            Stroke::new(1.0, p.border),
        );
    }
}

/// Renders an indented muted placeholder for an empty menu or submenu.
pub(crate) fn empty_hint(ui: &mut egui::Ui, text: &str) {
    let p = theme::ui_palette(ui);
    let font = FontId::proportional(12.5);
    let shown = crate::i18n::tr(text);
    let galley = ui.painter().layout_no_wrap(shown.into_owned(), font, p.text_weak);
    let w = (PAD_X + GUTTER + ICON_GAP + galley.size().x + RIGHT_PAD).max(MIN_ROW_W);
    let (rect, _) = ui.allocate_at_least(vec2(w, ROW_H), Sense::hover());
    if ui.is_rect_visible(rect) {
        let pos =
            pos2(rect.left() + PAD_X + GUTTER + ICON_GAP, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, p.text_weak);
    }
}

/// Renders a quiet uppercase section header inside a popup menu.
pub(crate) fn section_header(ui: &mut egui::Ui, text: &str) {
    let p = theme::ui_palette(ui);
    let shown = crate::i18n::tr(text).to_uppercase();
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &shown,
        0.0,
        egui::TextFormat {
            font_id: theme::semibold(10.0),
            color: p.text_weak,
            extra_letter_spacing: 0.7,
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    let w = (PAD_X + 2.0 + galley.size().x + RIGHT_PAD).max(MIN_ROW_W);
    let (rect, _) = ui.allocate_at_least(vec2(w, 18.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let pos = pos2(rect.left() + PAD_X + 2.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, p.text_weak);
    }
}

/// Renders an interactive menu row that closes the popup and returns `true` when clicked.
pub(crate) fn action_row(
    ui: &mut egui::Ui,
    enabled: bool,
    leading: Leading<'_>,
    label: &str,
    shortcut: &str,
) -> bool {
    let trailing = if shortcut.is_empty() { Trailing::None } else { Trailing::Shortcut(shortcut) };
    let clicked = menu_row(ui, enabled, leading, label, trailing, false).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Renders an interactive menu row with a hover tooltip, closing the popup when clicked.
pub(crate) fn action_row_with_tip(
    ui: &mut egui::Ui,
    enabled: bool,
    leading: Leading<'_>,
    label: &str,
    shortcut: &str,
    tip: &str,
) -> bool {
    let trailing = if shortcut.is_empty() { Trailing::None } else { Trailing::Shortcut(shortcut) };
    let clicked = menu_row(ui, enabled, leading, label, trailing, false)
        .on_hover_text(crate::i18n::tr(tip))
        .clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// Renders a menu item with custom [`Leading`] art and enablement, closing the menu on click.
pub(crate) fn item_row(
    ui: &mut egui::Ui,
    app: &mut App,
    enabled: bool,
    leading: Leading<'_>,
    label: &str,
    shortcut: &str,
    cmd: Cmd,
) {
    if action_row(ui, enabled, leading, label, shortcut) {
        app.cmd(cmd);
    }
}

/// Renders an enabled menu item with an icon and optional shortcut.
pub(crate) fn item(
    ui: &mut egui::Ui,
    app: &mut App,
    icon: Icon,
    label: &str,
    shortcut: &str,
    cmd: Cmd,
) {
    item_row(ui, app, true, Leading::Icon(icon), label, shortcut, cmd);
}

/// Renders an enabled menu item aligned to the icon gutter with no leading icon.
pub(crate) fn plain(ui: &mut egui::Ui, app: &mut App, label: &str, shortcut: &str, cmd: Cmd) {
    item_row(ui, app, true, Leading::None, label, shortcut, cmd);
}

/// Renders a conditionally enabled menu item with an icon.
pub(crate) fn item_if(
    ui: &mut egui::Ui,
    app: &mut App,
    enabled: bool,
    icon: Icon,
    label: &str,
    shortcut: &str,
    cmd: Cmd,
) {
    item_row(ui, app, enabled, Leading::Icon(icon), label, shortcut, cmd);
}

/// Renders a conditionally enabled menu item with no leading icon.
pub(crate) fn plain_if(
    ui: &mut egui::Ui,
    app: &mut App,
    enabled: bool,
    label: &str,
    shortcut: &str,
    cmd: Cmd,
) {
    item_row(ui, app, enabled, Leading::None, label, shortcut, cmd);
}

/// A command about the graph on screen, gray when the graph has nothing that it changes.
pub(crate) fn graph_item(
    ui: &mut egui::Ui,
    app: &mut App,
    icon: Option<Icon>,
    label: &str,
    cmd: Cmd,
) {
    let enabled = app.acts_on_graph(&cmd);
    item_row(ui, app, enabled, icon.map_or(Leading::None, Leading::Icon), label, "", cmd);
}

/// Renders a checkable menu item with a crisp vector checkmark when `on` is `true`.
pub(crate) fn check(
    ui: &mut egui::Ui,
    app: &mut App,
    on: bool,
    label: &str,
    shortcut: &str,
    cmd: Cmd,
) {
    item_row(ui, app, true, Leading::Check(on), label, shortcut, cmd);
}

/// Renders a menu item with a leading rounded color swatch.
pub(crate) fn swatch_item(
    ui: &mut egui::Ui,
    app: &mut App,
    color: Option<Color>,
    label: &str,
    cmd: Cmd,
) {
    item_row(ui, app, true, Leading::Swatch(color.map(to_color32)), label, "", cmd);
}

/// Renders a menu item with a leading miniature palette color strip.
pub(crate) fn palette_item(
    ui: &mut egui::Ui,
    app: &mut App,
    colors: &[Color],
    label: &str,
    cmd: Cmd,
) {
    item_row(ui, app, true, Leading::Palette(colors), label, "", cmd);
}

/// Renders an icon-aligned submenu trigger row and its nested popup menu.
pub(crate) fn submenu(
    ui: &mut egui::Ui,
    enabled: bool,
    leading: Leading<'_>,
    label: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let enabled = enabled && ui.is_enabled();
    let in_menu = egui::containers::menu::is_in_menu(ui);
    let next_id = ui.next_auto_id();
    let open = in_menu
        && egui::containers::menu::MenuState::from_ui(ui, |state, _| {
            state.open_item == Some(egui::containers::menu::SubMenu::id_from_widget_id(next_id))
        });
    let resp = menu_row(ui, enabled, leading, label, Trailing::Submenu, open);
    if enabled {
        if in_menu {
            egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
                style_menu(ui);
                add_contents(ui);
            });
        } else {
            egui::Popup::menu(&resp).show(|ui| {
                style_menu(ui);
                add_contents(ui);
            });
        }
    }
}

/// Names of the keys on a French keyboard, as in the list of the keyboard shortcuts.
const FRENCH_KEYS: [(&str, &str); 6] = [
    ("Shift", "Maj"),
    ("Space", "Espace"),
    ("Del", "Suppr"),
    ("Esc", "Échap"),
    ("PgUp", "Page préc."),
    ("PgDn", "Page suiv."),
];

/// Formats a keyboard shortcut label for the active OS (`⌘`/`⇧`/`⌥` on macOS) and language.
pub(crate) fn platform_shortcut(shortcut: &str) -> String {
    let mut shown = shortcut.to_string();
    if cfg!(target_os = "macos") {
        for (key, symbol) in [("Ctrl+", "⌘"), ("Shift+", "⇧"), ("Alt+", "⌥")] {
            shown = shown.replace(key, symbol);
        }
    }
    if crate::i18n::is_french() {
        for (key, french) in FRENCH_KEYS {
            shown = shown.replace(key, french);
        }
    }
    shown
}

/// Paints a single full-width interactive menu row and returns its [`egui::Response`].
fn menu_row(
    ui: &mut egui::Ui,
    enabled: bool,
    leading: Leading<'_>,
    label: &str,
    trailing: Trailing<'_>,
    open_highlight: bool,
) -> egui::Response {
    let enabled = enabled && ui.is_enabled();
    let p = theme::ui_palette(ui);
    let label_col = if enabled { p.text } else { p.text_weak.gamma_multiply(0.55) };
    let label_font = TextStyle::Button.resolve(ui.style());
    let shown = crate::i18n::tr(label);
    let label_galley = ui.painter().layout_no_wrap(shown.into_owned(), label_font, label_col);

    let sc_col = p.text_weak.gamma_multiply(if enabled { 0.85 } else { 0.45 });
    let sc_galley = match trailing {
        Trailing::Shortcut(sc) if !sc.is_empty() => Some(ui.painter().layout_no_wrap(
            platform_shortcut(sc),
            FontId::proportional(11.5),
            sc_col,
        )),
        _ => None,
    };

    let trailing_w = match trailing {
        Trailing::None => 6.0,
        Trailing::Shortcut(_) => sc_galley.as_ref().map_or(6.0, |g| TRAILING_GAP + g.size().x),
        Trailing::Submenu => TRAILING_GAP + CHEVRON_W,
    };
    let desired_w =
        (PAD_X + GUTTER + ICON_GAP + label_galley.size().x + trailing_w + RIGHT_PAD).max(MIN_ROW_W);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_at_least(vec2(desired_w, ROW_H), sense);

    if ui.is_rect_visible(rect) {
        let fill = if enabled && resp.is_pointer_button_down_on() {
            p.pressed
        } else if enabled && (resp.hovered() || open_highlight) {
            p.hover
        } else {
            Color32::TRANSPARENT
        };
        let painter = ui.painter();
        if fill != Color32::TRANSPARENT {
            painter.rect_filled(rect, 2.0, fill);
        }
        let bg = if fill == Color32::TRANSPARENT { p.surface } else { fill };
        let gutter = Rect::from_min_size(
            pos2(rect.left() + PAD_X, rect.center().y - GUTTER / 2.0),
            vec2(GUTTER, GUTTER),
        );
        paint_leading(painter, gutter, leading, p, bg, enabled);

        let text_pos = pos2(
            rect.left() + PAD_X + GUTTER + ICON_GAP,
            rect.center().y - label_galley.size().y / 2.0,
        );
        painter.galley(text_pos, label_galley, label_col);

        if let Some(sc) = sc_galley {
            let pos =
                pos2(rect.right() - RIGHT_PAD - sc.size().x, rect.center().y - sc.size().y / 2.0);
            painter.galley(pos, sc, sc_col);
        } else if matches!(trailing, Trailing::Submenu) {
            let cx = rect.right() - RIGHT_PAD - 3.0;
            let cy = rect.center().y;
            painter.add(Shape::line(
                vec![pos2(cx - 2.2, cy - 3.6), pos2(cx + 2.0, cy), pos2(cx - 2.2, cy + 3.6)],
                Stroke::new(1.3, sc_col),
            ));
        }
    }
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// Draws the leading glyph, checkmark, color swatch, or miniature palette strip inside `rect`.
fn paint_leading(
    painter: &egui::Painter,
    rect: Rect,
    leading: Leading<'_>,
    p: &'static Palette,
    bg: Color32,
    enabled: bool,
) {
    match leading {
        Leading::None | Leading::Check(false) => {}
        Leading::Icon(icon) => {
            let r = Rect::from_center_size(rect.center(), vec2(14.0, 14.0));
            icon.paint(painter, r, p, bg, enabled);
        }
        Leading::Check(true) => {
            let r = Rect::from_center_size(rect.center(), vec2(13.0, 13.0));
            Icon::Check.paint(painter, r, p, bg, enabled);
        }
        Leading::Swatch(Some(col)) => {
            let r = Rect::from_center_size(rect.center(), vec2(12.0, 12.0));
            let fill = if enabled { col } else { col.gamma_multiply(0.4) };
            painter.rect(
                r,
                2.0,
                fill,
                Stroke::new(1.0, p.border_strong.gamma_multiply(0.75)),
                StrokeKind::Inside,
            );
        }
        Leading::Swatch(None) => {
            let r = Rect::from_center_size(rect.center(), vec2(12.0, 12.0));
            painter.rect(r, 2.0, p.paper, Stroke::new(1.0, p.border_strong), StrokeKind::Inside);
            painter.line_segment(
                [pos2(r.left() + 2.2, r.bottom() - 2.2), pos2(r.right() - 2.2, r.top() + 2.2)],
                Stroke::new(1.15, p.red.gamma_multiply(0.85)),
            );
        }
        Leading::Palette(colors) => paint_palette_strip(painter, rect, colors, p),
    }
}

/// Draws a miniature four-stripe color preview bar centered inside `rect`.
fn paint_palette_strip(painter: &egui::Painter, rect: Rect, colors: &[Color], p: &'static Palette) {
    let strip = Rect::from_center_size(rect.center(), vec2(18.0, 10.0));
    let count = colors.len().clamp(1, 4);
    let step = strip.width() / count as f32;
    for i in 0..count {
        let x0 = strip.left() + step * i as f32;
        let x1 = if i + 1 == count { strip.right() } else { x0 + step };
        let seg = Rect::from_min_max(pos2(x0, strip.top()), pos2(x1, strip.bottom()));
        let col = colors.get(i).copied().map_or(p.accent, to_color32);
        painter.rect_filled(seg, 0.0, col);
    }
    painter.rect_stroke(
        strip,
        2.0,
        Stroke::new(1.0, p.border_strong.gamma_multiply(0.85)),
        StrokeKind::Outside,
    );
}
