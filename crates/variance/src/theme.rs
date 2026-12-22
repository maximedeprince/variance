//! Visual style of the application: light and dark palettes, fonts and spacing.
//!
//! Both themes share the same geometry; only the colors change. The style aims at a calm,
//! lightweight interface for scientific work: neutral surfaces, thin separators, one
//! accent color, and colors kept for data and icons. Custom widgets (ribbon, icons,
//! navigator) read the palette of the theme being displayed with [`palette`].

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Visuals,
};
use std::sync::Arc;
use variance_engine::core::prefs::Theme;

/// Colors of a theme.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Dark theme.
    pub dark: bool,
    /// Side panels and dialogs background.
    pub panel: Color32,
    /// Menu bar and ribbon.
    pub chrome: Color32,
    /// Sheets, text fields and lists.
    pub surface: Color32,
    /// Alternate rows and table headers.
    pub faint: Color32,
    /// Separators and borders.
    pub border: Color32,
    /// Borders of hovered controls.
    pub border_strong: Color32,
    /// Hovered controls.
    pub hover: Color32,
    /// Pressed controls.
    pub pressed: Color32,
    /// Text.
    pub text: Color32,
    /// Secondary text (labels, hints).
    pub text_weak: Color32,
    /// Accent: selection, focus, links, active borders.
    pub accent: Color32,
    /// Solid accent fill for primary action buttons (paired with white text in both themes).
    pub accent_solid: Color32,
    /// Background of selected items.
    pub selection: Color32,
    /// Outlines of the icons.
    pub ink: Color32,
    /// Fill of the "paper" parts of the icons (pages, labels).
    pub paper: Color32,
    /// Icon and status colors.
    pub blue: Color32,
    /// Icon and status colors.
    pub green: Color32,
    /// Icon and status colors.
    pub red: Color32,
    /// Icon and status colors.
    pub orange: Color32,
    /// Icon and status colors.
    pub yellow: Color32,
    /// Icon and status colors.
    pub purple: Color32,
    /// Warnings.
    pub warning: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Light theme ("day" mode): cool architectural neutrals with a deep petrol-teal accent.
pub const LIGHT: Palette = Palette {
    dark: false,
    panel: hex(0xF1F3F5),
    chrome: hex(0xF7F8FA),
    surface: hex(0xFFFFFF),
    faint: hex(0xF5F7F9),
    border: hex(0xDCE0E5),
    border_strong: hex(0xB5BEC8),
    hover: hex(0xE7ECEF),
    pressed: hex(0xDBE2E7),
    text: hex(0x161B20),
    text_weak: hex(0x555F6B),
    accent: hex(0x0F6B78),
    accent_solid: hex(0x0F6B78),
    selection: hex(0xDDEEF0),
    ink: hex(0x36404A),
    paper: hex(0xFFFFFF),
    blue: hex(0x285F9E),
    green: hex(0x247A52),
    red: hex(0xBD3A42),
    orange: hex(0xBD6B28),
    yellow: hex(0xB88B1E),
    purple: hex(0x644FA6),
    warning: hex(0x9E600A),
};

/// Dark theme ("night" mode): deep obsidian graphite with a refined cyan-teal accent.
pub const DARK: Palette = Palette {
    dark: true,
    panel: hex(0x181C21),
    chrome: hex(0x1D2228),
    surface: hex(0x13161A),
    faint: hex(0x1A1F25),
    border: hex(0x2C333D),
    border_strong: hex(0x4B5563),
    hover: hex(0x262D36),
    pressed: hex(0x303945),
    text: hex(0xE5E9EE),
    text_weak: hex(0x9AA5B2),
    accent: hex(0x45B5C4),
    accent_solid: hex(0x197886),
    selection: hex(0x193740),
    ink: hex(0xC3CCD6),
    paper: hex(0x242A32),
    blue: hex(0x5E98D6),
    green: hex(0x4CA87B),
    red: hex(0xDF666C),
    orange: hex(0xDC9052),
    yellow: hex(0xD9B555),
    purple: hex(0x9886D9),
    warning: hex(0xDDA244),
};

/// Palette of the theme being displayed.
pub fn palette(ctx: &egui::Context) -> &'static Palette {
    if ctx.style().visuals.dark_mode { &DARK } else { &LIGHT }
}

/// Palette of the theme of a `Ui` (the same as the context, unless the `Ui` overrides it).
pub fn ui_palette(ui: &egui::Ui) -> &'static Palette {
    if ui.visuals().dark_mode { &DARK } else { &LIGHT }
}

/// Builds an `egui::Visuals` theme configured from [`Palette`].
fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.panel;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.faint;
    v.code_bg_color = p.faint;
    v.text_edit_bg_color = Some(p.surface);
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.window_corner_radius = CornerRadius::same(4);
    v.menu_corner_radius = CornerRadius::same(3);
    v.window_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 110 } else { 24 }),
    };
    v.popup_shadow = Shadow {
        offset: [0, 3],
        blur: 10,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 96 } else { 20 }),
    };
    v.window_highlight_topmost = false;
    v.selection.bg_fill = p.selection;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.red;
    v.weak_text_color = Some(p.text_weak);
    v.text_cursor.stroke = Stroke::new(1.5, p.accent);
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = false;
    v.striped = false;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    let radius = CornerRadius::same(2);
    let w = &mut v.widgets;
    // Labels, frames and separators.
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;
    // Inputs, checkboxes, radios, combo boxes and secondary buttons: crisp 1px border on surface.
    w.inactive.bg_fill = p.surface;
    w.inactive.weak_bg_fill = p.surface;
    w.inactive.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;
    w.inactive.expansion = 0.0;
    w.hovered.bg_fill = p.hover;
    w.hovered.weak_bg_fill = p.hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.accent.gamma_multiply(0.8));
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = p.pressed;
    w.active.weak_bg_fill = p.pressed;
    w.active.bg_stroke = Stroke::new(1.2, p.accent);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;
    w.open.bg_fill = p.hover;
    w.open.weak_bg_fill = p.hover;
    w.open.bg_stroke = Stroke::new(1.0, p.accent);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = radius;
    v
}

/// Sizes of the text styles and spacing, shared by both themes.
fn style(s: &mut egui::Style) {
    let heading = FontFamily::Name(UI_SEMIBOLD.into());
    s.text_styles = [
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(15.5, heading)),
        (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
    ]
    .into();
    s.spacing.item_spacing = egui::vec2(8.0, 6.0);
    s.spacing.button_padding = egui::vec2(9.0, 4.0);
    s.spacing.interact_size = egui::vec2(36.0, 24.0);
    s.spacing.window_margin = Margin::same(16);
    s.spacing.menu_margin = Margin::symmetric(3, 4);
    s.spacing.indent = 14.0;
    s.spacing.icon_width = 14.0;
    s.spacing.icon_width_inner = 7.0;
    s.spacing.icon_spacing = 6.0;
    s.spacing.combo_height = 320.0;
    s.spacing.scroll = egui::style::ScrollStyle {
        floating: true,
        bar_width: 6.0,
        floating_width: 3.0,
        floating_allocated_width: 0.0,
        foreground_color: true,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.08,
        interact_background_opacity: 0.14,
        dormant_handle_opacity: 0.20,
        active_handle_opacity: 0.48,
        interact_handle_opacity: 0.72,
        ..egui::style::ScrollStyle::thin()
    };
    s.interaction.tooltip_delay = 0.35;
    s.interaction.selectable_labels = false;
}

/// Applies a theme preference: light, dark or the theme of the system.
pub fn apply(ctx: &egui::Context, theme: Theme) {
    ctx.set_visuals_of(egui::Theme::Light, visuals(&LIGHT));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&DARK));
    ctx.all_styles_mut(style);
    ctx.set_theme(match theme {
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::System => egui::ThemePreference::System,
    });
}

// ---------------------------------------------------------------------------- fonts

/// Family of the text of graphs and notes: Arial, metric-compatible with the Helvetica used
/// by the exports, so that the screen and the files agree.
pub const GRAPH: &str = "Graph";
/// Bold variant of [`GRAPH`].
pub const GRAPH_BOLD: &str = "Bold";
/// Fixed-width family of notes and graphs (Courier New).
pub const COURIER: &str = "Courier";
/// Bold variant of [`COURIER`].
pub const COURIER_BOLD: &str = "CourierBold";
/// Semibold interface font, for headings.
pub const UI_SEMIBOLD: &str = "UiSemibold";
/// Font built into the program (DejaVu Sans), the last one of every family.
const BUILT_IN: &str = "built-in";

/// Candidate font file paths per logical font name, ordered from Windows to macOS and Linux.
const SYSTEM_FONTS: [(&str, &[&str]); 7] = [
    (
        "ui",
        &[
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ],
    ),
    (
        "ui-semibold",
        &[
            "C:\\Windows\\Fonts\\seguisb.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-M.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ],
    ),
    (
        "arial",
        &[
            "C:\\Windows\\Fonts\\arial.ttf",
            "/Library/Fonts/Arial.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Arial.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ],
    ),
    (
        "arial-bold",
        &[
            "C:\\Windows\\Fonts\\arialbd.ttf",
            "/Library/Fonts/Arial Bold.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Arial_Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ],
    ),
    (
        "courier",
        &[
            "C:\\Windows\\Fonts\\cour.ttf",
            "/Library/Fonts/Courier New.ttf",
            "/System/Library/Fonts/Supplemental/Courier New.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Courier_New.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        ],
    ),
    (
        "courier-bold",
        &[
            "C:\\Windows\\Fonts\\courbd.ttf",
            "/Library/Fonts/Courier New Bold.ttf",
            "/System/Library/Fonts/Supplemental/Courier New Bold.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Courier_New_Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf",
        ],
    ),
    // Mathematical signs, arrows and modifier letters missing from the other fonts (guide
    // formulas: ∛, ∈, ⌊x⌋, 6ᵉ…).
    (
        "symbols",
        &[
            "C:\\Windows\\Fonts\\seguisym.ttf",
            "/System/Library/Fonts/Apple Symbols.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ],
    ),
];

/// Reads the first font file found among `candidates`.
fn system_font(candidates: &[&str]) -> Option<FontData> {
    candidates.iter().find_map(|p| std::fs::read(p).ok()).map(FontData::from_owned)
}

/// Builds a font fallback list starting with the present `first` names followed by `fallback`.
fn font_chain(first: &[Option<&String>], fallback: &[String]) -> Vec<String> {
    first.iter().flatten().copied().cloned().chain(fallback.iter().cloned()).collect()
}

/// Installs the fonts: the interface uses the font of the system (Segoe UI on Windows),
/// graphs and notes use Arial and Courier New. Every family is defined even when its font
/// file is missing (it then falls back on the default fonts), so text never fails to draw.
pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions(system_font));
}

/// Font families of the program, where `system` reads the first font file found among the
/// given paths. Each family ends with the font built into the program, which has the signs
/// that the others lack: a browser gives no access to the fonts of the system.
fn font_definitions(system: fn(&[&str]) -> Option<FontData>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let proportional = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let monospace = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let loaded: [Option<String>; 7] = SYSTEM_FONTS.map(|(name, candidates)| {
        let data = system(candidates)?;
        fonts.font_data.insert(name.into(), Arc::new(data));
        Some(name.to_string())
    });
    let [ui, ui_semibold, arial, arial_bold, courier, courier_bold, symbols] = &loaded;
    let graph = font_chain(&[arial.as_ref()], &proportional);
    let mut text = font_chain(&[ui.as_ref(), arial.as_ref()], &proportional);
    text.extend(symbols.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, text);
    // Code and formulas: the monospace font, then the interface font and the symbols for the
    // characters it lacks.
    let mut code = monospace.clone();
    code.extend(ui.iter().cloned());
    code.extend(symbols.iter().cloned());
    fonts.families.insert(FontFamily::Monospace, code);
    fonts.families.insert(FontFamily::Name(GRAPH.into()), graph.clone());
    fonts
        .families
        .insert(FontFamily::Name(GRAPH_BOLD.into()), font_chain(&[arial_bold.as_ref()], &graph));
    fonts
        .families
        .insert(FontFamily::Name(COURIER.into()), font_chain(&[courier.as_ref()], &monospace));
    fonts.families.insert(
        FontFamily::Name(COURIER_BOLD.into()),
        font_chain(&[courier_bold.as_ref(), courier.as_ref()], &monospace),
    );
    fonts.families.insert(
        FontFamily::Name(UI_SEMIBOLD.into()),
        font_chain(&[ui_semibold.as_ref(), arial_bold.as_ref(), ui.as_ref()], &proportional),
    );
    let extra = ExtraFonts { graph: &graph, monospace: &monospace, symbols: symbols.as_ref() };
    install_extra_graph_fonts(&mut fonts, system, &extra);
    let built_in = FontData::from_static(variance_engine::render::fonts::DEJAVU_SANS);
    fonts.font_data.insert(BUILT_IN.into(), Arc::new(built_in));
    for chain in fonts.families.values_mut() {
        chain.push(BUILT_IN.into());
    }
    fonts
}

/// Serif family of graphs (Times New Roman / Liberation Serif).
pub const SERIF: &str = "Serif";
/// Bold variant of [`SERIF`].
pub const SERIF_BOLD: &str = "SerifBold";
/// Georgia serif family.
pub const GEORGIA: &str = "Georgia";
/// Bold variant of [`GEORGIA`].
pub const GEORGIA_BOLD: &str = "GeorgiaBold";
/// Verdana sans-serif family.
pub const VERDANA: &str = "Verdana";
/// Bold variant of [`VERDANA`].
pub const VERDANA_BOLD: &str = "VerdanaBold";
/// Calibri sans-serif family.
pub const CALIBRI: &str = "Calibri";
/// Bold variant of [`CALIBRI`].
pub const CALIBRI_BOLD: &str = "CalibriBold";
/// Consolas monospace family.
pub const CONSOLAS: &str = "Consolas";
/// Bold variant of [`CONSOLAS`].
pub const CONSOLAS_BOLD: &str = "ConsolasBold";

/// Extra graph font families loaded when present on the system: `(family_name, is_mono, candidates)`.
const EXTRA_GRAPH_FONTS: &[(&str, &str, bool, &[&str])] = &[
    (
        SERIF,
        "times",
        false,
        &[
            "C:\\Windows\\Fonts\\times.ttf",
            "/Library/Fonts/Times New Roman.ttf",
            "/System/Library/Fonts/Supplemental/Times New Roman.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Times_New_Roman.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        ],
    ),
    (
        SERIF_BOLD,
        "times-bold",
        false,
        &[
            "C:\\Windows\\Fonts\\timesbd.ttf",
            "/Library/Fonts/Times New Roman Bold.ttf",
            "/System/Library/Fonts/Supplemental/Times New Roman Bold.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Times_New_Roman_Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
        ],
    ),
    (
        GEORGIA,
        "georgia",
        false,
        &[
            "C:\\Windows\\Fonts\\georgia.ttf",
            "/Library/Fonts/Georgia.ttf",
            "/System/Library/Fonts/Supplemental/Georgia.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Georgia.ttf",
        ],
    ),
    (
        GEORGIA_BOLD,
        "georgia-bold",
        false,
        &[
            "C:\\Windows\\Fonts\\georgiab.ttf",
            "/Library/Fonts/Georgia Bold.ttf",
            "/System/Library/Fonts/Supplemental/Georgia Bold.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Georgia_Bold.ttf",
        ],
    ),
    (
        VERDANA,
        "verdana",
        false,
        &[
            "C:\\Windows\\Fonts\\verdana.ttf",
            "/Library/Fonts/Verdana.ttf",
            "/System/Library/Fonts/Supplemental/Verdana.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Verdana.ttf",
        ],
    ),
    (
        VERDANA_BOLD,
        "verdana-bold",
        false,
        &[
            "C:\\Windows\\Fonts\\verdanab.ttf",
            "/Library/Fonts/Verdana Bold.ttf",
            "/System/Library/Fonts/Supplemental/Verdana Bold.ttf",
            "/usr/share/fonts/truetype/msttcorefonts/Verdana_Bold.ttf",
        ],
    ),
    (
        CALIBRI,
        "calibri",
        false,
        &[
            "C:\\Windows\\Fonts\\calibri.ttf",
            "/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf",
        ],
    ),
    (
        CALIBRI_BOLD,
        "calibri-bold",
        false,
        &[
            "C:\\Windows\\Fonts\\calibrib.ttf",
            "/usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf",
        ],
    ),
    (
        CONSOLAS,
        "consolas",
        true,
        &["C:\\Windows\\Fonts\\consola.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"],
    ),
    (
        CONSOLAS_BOLD,
        "consolas-bold",
        true,
        &[
            "C:\\Windows\\Fonts\\consolab.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        ],
    ),
];

/// Fonts completing the extra families of graphs.
struct ExtraFonts<'a> {
    /// Fallback of the proportional families.
    graph: &'a [String],
    /// Fallback of the fixed-width families.
    monospace: &'a [String],
    /// Symbol font of the system, when found.
    symbols: Option<&'a String>,
}

/// Registers optional extra graph font families (serif, additional sans, Consolas) when found.
fn install_extra_graph_fonts(
    fonts: &mut FontDefinitions,
    system: fn(&[&str]) -> Option<FontData>,
    fallback: &ExtraFonts<'_>,
) {
    for &(family_name, data_key, is_mono, candidates) in EXTRA_GRAPH_FONTS {
        let base = if is_mono { fallback.monospace } else { fallback.graph };
        let loaded = system(candidates).map(|data| {
            fonts.font_data.insert(data_key.into(), Arc::new(data));
            data_key.to_string()
        });
        let mut chain = font_chain(&[loaded.as_ref()], base);
        chain.extend(fallback.symbols.cloned());
        fonts.families.insert(FontFamily::Name(family_name.into()), chain);
    }
}

/// Resolves a graph font family name and weight into a registered `egui::FontFamily`.
pub fn graph_font_family(ctx: &egui::Context, name: &str, bold: bool) -> FontFamily {
    let lower = name.to_ascii_lowercase();
    let (target, fallback) = if lower.contains("consolas") {
        (if bold { CONSOLAS_BOLD } else { CONSOLAS }, FontFamily::Monospace)
    } else if variance_engine::render::metrics::is_monospace(name) {
        (if bold { COURIER_BOLD } else { COURIER }, FontFamily::Monospace)
    } else if lower.contains("georgia") {
        (if bold { GEORGIA_BOLD } else { GEORGIA }, FontFamily::Proportional)
    } else if variance_engine::render::metrics::is_serif(name) {
        (if bold { SERIF_BOLD } else { SERIF }, FontFamily::Proportional)
    } else if lower.contains("verdana") {
        (if bold { VERDANA_BOLD } else { VERDANA }, FontFamily::Proportional)
    } else if lower.contains("calibri") {
        (if bold { CALIBRI_BOLD } else { CALIBRI }, FontFamily::Proportional)
    } else if lower.contains("segoe") {
        return if bold {
            family(ctx, UI_SEMIBOLD, FontFamily::Proportional)
        } else {
            FontFamily::Proportional
        };
    } else {
        (if bold { GRAPH_BOLD } else { GRAPH }, FontFamily::Proportional)
    };
    family(ctx, target, fallback)
}

/// Semibold interface font (headings, section titles).
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(UI_SEMIBOLD.into()))
}

/// A named family when the fonts define it, `fallback` otherwise (fonts not installed yet).
pub fn family(ctx: &egui::Context, name: &str, fallback: FontFamily) -> FontFamily {
    let f = FontFamily::Name(name.into());
    if ctx.fonts(|fo| fo.families().contains(&f)) { f } else { fallback }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Relative luminance (WCAG).
    fn luminance(c: Color32) -> f64 {
        let ch = |v: u8| {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_is_readable_in_both_themes() {
        for p in [&LIGHT, &DARK] {
            for bg in [p.panel, p.chrome, p.surface, p.hover] {
                assert!(contrast(p.text, bg) >= 7.0, "text on {bg:?}");
                assert!(contrast(p.text_weak, bg) >= 4.5, "weak text on {bg:?}");
            }
            assert!(contrast(p.accent, p.surface) >= 4.0, "accent");
            assert!(contrast(Color32::WHITE, p.accent_solid) >= 4.5, "primary button text");
            assert!(contrast(p.text, p.selection) >= 7.0, "selected text");
        }
    }

    /// In a browser the program has no other fonts than its own: the guide, the interface and
    /// the character palette must not show empty squares.
    #[test]
    fn every_sign_is_drawn_without_the_fonts_of_the_system() {
        use crate::dialogs::CharSet;
        use std::collections::BTreeSet;
        let ctx = egui::Context::default();
        ctx.set_fonts(font_definitions(|_| None));
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let guide = crate::guide::chapters().iter().flat_map(|c| [c.fr, c.en]);
        let palette = [CharSet::Greek, CharSet::Math, CharSet::European, CharSet::Symbols]
            .map(CharSet::chars);
        let signs: BTreeSet<char> = guide
            .chain(crate::i18n::texts())
            .chain(palette)
            .flat_map(str::chars)
            .filter(|c| !c.is_control())
            .collect();
        for family in font_definitions(|_| None).families.into_keys() {
            let font = FontId::new(13.0, family);
            let missing: Vec<&char> =
                signs.iter().filter(|&&c| !ctx.fonts(|f| f.has_glyph(&font, c))).collect();
            assert!(missing.is_empty(), "{:?} lacks {missing:?}", font.family);
        }
    }
}

// ---------------------------------------------------------------------------- shared UI primitives

/// Primary solid accent action button (e.g. `OK`, `Create`, `Export…`).
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    primary_button_enabled(ui, true, label)
}

/// Conditionally enabled primary action button with consistent desktop sizing and contrast.
pub fn primary_button_enabled(ui: &mut egui::Ui, enabled: bool, label: &str) -> egui::Response {
    let p = ui_palette(ui);
    let fill = if enabled { p.accent_solid } else { p.hover };
    let text_col = if enabled { Color32::WHITE } else { p.text_weak };
    let label = crate::i18n::tr(label);
    let btn =
        egui::Button::new(egui::RichText::new(label.as_ref()).font(semibold(13.0)).color(text_col))
            .fill(fill)
            .stroke(if enabled {
                Stroke::new(1.0, p.accent_solid)
            } else {
                Stroke::new(1.0, p.border)
            })
            .corner_radius(2)
            .min_size(egui::vec2(84.0, 26.0));
    ui.add_enabled(enabled, btn)
}

/// Secondary dialog button (`Cancel`, `Apply`, `Defaults`) sized consistently with [`primary_button`].
pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let label = crate::i18n::tr(label);
    let btn = egui::Button::new(label.as_ref()).corner_radius(2).min_size(egui::vec2(78.0, 26.0));
    ui.add(btn)
}

/// Paints a crisp stroked downward chevron inside a [`egui::ComboBox`] button, replacing egui's
/// default filled triangle.
pub fn combo_chevron(
    ui: &egui::Ui,
    rect: egui::Rect,
    _visuals: &egui::style::WidgetVisuals,
    is_open: bool,
) {
    let p = ui_palette(ui);
    let color = if !ui.is_enabled() {
        p.text_weak.gamma_multiply(0.45)
    } else if is_open {
        p.accent
    } else {
        p.text_weak
    };
    let c = rect.center();
    let dy = if is_open { -2.0 } else { 2.0 };
    let pts = vec![
        egui::pos2(c.x - 3.5, c.y - dy * 0.65),
        egui::pos2(c.x, c.y + dy),
        egui::pos2(c.x + 3.5, c.y - dy * 0.65),
    ];
    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.3, color)));
}

/// Popup style applied to dropdown menus opened by [`combo_box`]: compact padding, sharp corners,
/// and borderless flat item highlights.
pub fn combo_popup_style(s: &mut egui::Style) {
    s.spacing.menu_margin = Margin::symmetric(3, 3);
    s.spacing.item_spacing = egui::vec2(6.0, 1.0);
    s.spacing.button_padding = egui::vec2(8.0, 4.0);
    s.visuals.menu_corner_radius = CornerRadius::same(3);
    let r = CornerRadius::same(2);
    let w = &mut s.visuals.widgets;
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.corner_radius = r;
    w.hovered.bg_stroke = Stroke::NONE;
    w.hovered.corner_radius = r;
    w.active.bg_stroke = Stroke::NONE;
    w.active.corner_radius = r;
}

/// Creates a crisp, desktop-styled [`egui::ComboBox`] with a stroked chevron and clean popup menu.
pub fn combo_box(id: impl std::hash::Hash) -> egui::ComboBox {
    egui::ComboBox::from_id_salt(id).icon(combo_chevron).popup_style(combo_popup_style.into())
}

/// Creates a labeled, desktop-styled [`egui::ComboBox`] with a stroked chevron and clean popup.
pub fn combo_box_label(label: impl Into<egui::WidgetText>) -> egui::ComboBox {
    egui::ComboBox::from_label(label).icon(combo_chevron).popup_style(combo_popup_style.into())
}

/// Configures a scrollable selection list so `selectable_label` rows render cleanly without boxed
/// borders around selected items.
pub fn clean_list_style(ui: &mut egui::Ui) {
    let r = CornerRadius::same(2);
    ui.spacing_mut().item_spacing.y = 1.0;
    ui.spacing_mut().button_padding = egui::vec2(6.0, 3.0);
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.corner_radius = r;
    w.hovered.bg_stroke = Stroke::NONE;
    w.hovered.corner_radius = r;
    w.active.bg_stroke = Stroke::NONE;
    w.active.corner_radius = r;
}

/// Compact native integer stepper (`[  3  ][ - | + ]`) matching desktop form field geometry.
pub fn int_stepper(
    ui: &mut egui::Ui,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
) -> bool {
    let p = ui_palette(ui);
    let min = *range.start();
    let max = *range.end();
    let mut changed = false;
    let h = ui.spacing().interact_size.y.max(24.0);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border_strong))
        .corner_radius(2)
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.horizontal(|ui| {
                // Borderless numeric field inside the unified stepper frame.
                let inner = ui
                    .scope(|ui| {
                        let w = &mut ui.visuals_mut().widgets;
                        w.inactive.bg_stroke = Stroke::NONE;
                        w.hovered.bg_stroke = Stroke::NONE;
                        w.active.bg_stroke = Stroke::NONE;
                        w.inactive.bg_fill = Color32::TRANSPARENT;
                        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                        ui.add_sized(
                            egui::vec2(44.0, h - 2.0),
                            egui::DragValue::new(value).range(min..=max),
                        )
                    })
                    .inner;
                if inner.changed() {
                    changed = true;
                }
                let step_btn = |ui: &mut egui::Ui, glyph: &str, enabled: bool| -> bool {
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(22.0, h - 2.0), egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if enabled && resp.is_pointer_button_down_on() {
                            painter.rect_filled(rect, 0.0, p.pressed);
                        } else if enabled && resp.hovered() {
                            painter.rect_filled(rect, 0.0, p.hover);
                        }
                        painter.line_segment(
                            [rect.left_top(), rect.left_bottom()],
                            Stroke::new(1.0, p.border),
                        );
                        let col = if enabled { p.text } else { p.text_weak.gamma_multiply(0.4) };
                        painter.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            glyph,
                            FontId::proportional(13.0),
                            col,
                        );
                    }
                    let resp = if enabled {
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                    } else {
                        resp
                    };
                    enabled && resp.clicked()
                };
                if step_btn(ui, "−", *value > min) {
                    *value = value.saturating_sub(1).max(min);
                    changed = true;
                }
                if step_btn(ui, "+", *value < max) {
                    *value = value.saturating_add(1).min(max);
                    changed = true;
                }
            });
        });
    changed
}

/// Color swatch picker with an explicit `1px` border so white or very light colors stay visible.
pub fn color_swatch(ui: &mut egui::Ui, c: &mut Color32) -> egui::Response {
    let p = ui_palette(ui);
    let resp = ui.color_edit_button_srgba(c);
    ui.painter().rect_stroke(
        resp.rect,
        2.0,
        Stroke::new(1.0, p.border_strong),
        egui::StrokeKind::Inside,
    );
    resp
}

/// Two-column aligned form row: fixed-width left-aligned label vertically centered beside `add`.
pub fn form_row(ui: &mut egui::Ui, label_w: f32, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    let p = ui_palette(ui);
    let row_h = ui.spacing().interact_size.y.max(24.0);
    let text = crate::i18n::tr(label);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(label_w, row_h),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_size(egui::vec2(label_w, row_h));
                ui.label(egui::RichText::new(text.as_ref()).color(p.text_weak));
            },
        );
        add(ui);
    });
}

/// Quiet uppercase section micro-label used above inspector and dialog groups.
pub fn section_label(ui: &mut egui::Ui, title: &str) {
    let p = ui_palette(ui);
    let title = crate::i18n::tr(title);
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &title.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: semibold(10.5),
            color: p.text_weak,
            extra_letter_spacing: 0.7,
            ..Default::default()
        },
    );
    ui.label(job);
}

/// Architectural horizontal underline tab strip for dialogs and sheets.
pub fn tab_bar<T: Copy + PartialEq>(ui: &mut egui::Ui, current: &mut T, tabs: &[(T, &str)]) {
    let mut idx = tabs.iter().position(|(t, _)| *t == *current).unwrap_or(0);
    let labels: Vec<&str> = tabs.iter().map(|(_, l)| *l).collect();
    if tab_bar_indexed(ui, &mut idx, &labels, |_, _| {})
        && let Some((t, _)) = tabs.get(idx)
    {
        *current = *t;
    }
}

/// Horizontal underline tab strip operating on a tab index, reporting each tab's screen rect.
/// Returns `true` when the active tab changed.
pub fn tab_bar_indexed(
    ui: &mut egui::Ui,
    current: &mut usize,
    labels: &[&str],
    mut on_rect: impl FnMut(usize, egui::Rect),
) -> bool {
    let p = ui_palette(ui);
    let mut changed = false;
    let bar = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (i, label) in labels.iter().enumerate() {
            let active = *current == i;
            let font = if active { semibold(12.5) } else { FontId::proportional(12.5) };
            let col = if active { p.text } else { p.text_weak };
            let translated = crate::i18n::tr(label);
            let galley = ui.painter().layout_no_wrap(translated.into_owned(), font, col);
            let size = egui::vec2(galley.size().x + 18.0, 28.0);
            let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
            on_rect(i, rect);
            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                if resp.hovered() && !active {
                    let bg = egui::Rect::from_min_max(
                        rect.min + egui::vec2(0.0, 2.0),
                        rect.max - egui::vec2(0.0, 2.0),
                    );
                    painter.rect_filled(bg, 3.0, p.hover);
                }
                let text_col = if active || resp.hovered() { p.text } else { p.text_weak };
                let pos = egui::pos2(
                    rect.center().x - galley.size().x / 2.0,
                    rect.center().y - galley.size().y / 2.0 - 0.5,
                );
                painter.galley(pos, galley, text_col);
                if active {
                    painter.rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(rect.left() + 2.0, rect.bottom() - 2.0),
                            egui::pos2(rect.right() - 2.0, rect.bottom()),
                        ),
                        1.0,
                        p.accent,
                    );
                }
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !active {
                *current = i;
                changed = true;
            }
        }
    });
    let r = bar.response.rect;
    let right = ui.max_rect().right().max(r.right());
    ui.painter().hline(r.left()..=right, r.bottom(), Stroke::new(1.0, p.border));
    changed
}

thread_local! {
    /// Window of the application at the last frame (dialogs open in its middle).
    static SCREEN: std::cell::Cell<egui::Rect> =
        std::cell::Cell::new(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)));
    /// Number of the dialog being shown: a dialog opened again gets a new number, so that it
    /// opens in the middle again instead of where it was left.
    static DIALOG_SERIAL: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Remembers the size of the window of the application (called at each frame).
pub fn remember_screen(ctx: &egui::Context) {
    SCREEN.with(|s| s.set(ctx.screen_rect()));
}

/// Sets the number of the dialog being shown (see [`dialog`]).
pub fn set_dialog_serial(serial: u64) {
    DIALOG_SERIAL.with(|s| s.set(serial));
}

/// A dialog window: it opens in the middle of the application window (each time it is
/// opened) and can then be moved.
pub fn dialog(title: impl Into<String>) -> egui::Window<'static> {
    let raw_title = title.into();
    let shown = crate::i18n::tr(&raw_title).into_owned();
    let center = SCREEN.with(std::cell::Cell::get).center();
    let serial = DIALOG_SERIAL.with(std::cell::Cell::get);
    egui::Window::new(shown)
        .id(egui::Id::new(("dialog", raw_title, serial)))
        .collapsible(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(center)
}
