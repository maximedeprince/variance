//! # variance-render
//!
//! Turns graph and layout sheets into backend-independent [`DisplayList`]s, then into
//! files:
//!
//! * vector: SVG ([`svg`]), PDF ([`pdf`], standard fonts, no embedding needed),
//!   EPS ([`eps`]), Windows metafiles EMF ([`emf`]) and WMF ([`wmf`]);
//! * raster (feature `raster`): PNG, JPEG, TIFF, BMP, PCX at any resolution, in color,
//!   grayscale, monochrome or CMYK (TIFF) ([`raster`]).
//!
//! The same display list is painted on screen by the user interface, so what is seen is
//! exactly what is exported.

pub mod display;
pub mod emf;
pub mod eps;
pub mod fonts;
pub mod graph;
pub mod kinds;
pub mod metafile;
pub mod metrics;
pub mod notes;
pub mod page;
pub mod pdf;
pub mod picture;
pub mod print;
#[cfg(feature = "raster")]
pub mod raster;
pub mod richtext;
pub mod scale;
pub mod series;
pub mod svg;
pub mod wmf;

pub use display::{DisplayList, Font, HAlign, Item, Prim, Stroke, Tag, VAlign};
pub use graph::{RenderOptions, render_graph, render_spec, resolve_hooks};
pub use page::render_layout;

use variance_core::{Project, SheetId, SheetKind};

/// Export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    /// Scalable Vector Graphics.
    Svg,
    /// Portable Document Format.
    Pdf,
    /// Encapsulated PostScript.
    Eps,
    /// Enhanced Metafile (Windows, Office).
    Emf,
    /// Windows Metafile (16-bit, placeable).
    Wmf,
    /// PNG raster.
    Png,
    /// JPEG raster.
    Jpeg,
    /// TIFF raster.
    Tiff,
    /// BMP raster.
    Bmp,
    /// PCX raster (ZSoft, 24-bit).
    Pcx,
}

impl ExportFormat {
    /// All formats.
    pub const ALL: [ExportFormat; 10] = [
        ExportFormat::Pdf,
        ExportFormat::Svg,
        ExportFormat::Eps,
        ExportFormat::Emf,
        ExportFormat::Wmf,
        ExportFormat::Png,
        ExportFormat::Tiff,
        ExportFormat::Jpeg,
        ExportFormat::Bmp,
        ExportFormat::Pcx,
    ];

    /// File extension.
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Svg => "svg",
            ExportFormat::Pdf => "pdf",
            ExportFormat::Eps => "eps",
            ExportFormat::Emf => "emf",
            ExportFormat::Wmf => "wmf",
            ExportFormat::Png => "png",
            ExportFormat::Jpeg => "jpg",
            ExportFormat::Tiff => "tif",
            ExportFormat::Bmp => "bmp",
            ExportFormat::Pcx => "pcx",
        }
    }

    /// Parses an extension or name.
    pub fn from_name(s: &str) -> Option<ExportFormat> {
        let s = s.trim_start_matches('.').to_ascii_lowercase();
        Some(match s.as_str() {
            "svg" => ExportFormat::Svg,
            "pdf" => ExportFormat::Pdf,
            "eps" | "ps" => ExportFormat::Eps,
            "emf" => ExportFormat::Emf,
            "wmf" => ExportFormat::Wmf,
            "pcx" => ExportFormat::Pcx,
            "png" => ExportFormat::Png,
            "jpg" | "jpeg" => ExportFormat::Jpeg,
            "tif" | "tiff" => ExportFormat::Tiff,
            "bmp" => ExportFormat::Bmp,
            _ => return None,
        })
    }

    /// Whether the format is a raster format.
    pub fn is_raster(self) -> bool {
        matches!(
            self,
            ExportFormat::Png
                | ExportFormat::Jpeg
                | ExportFormat::Tiff
                | ExportFormat::Bmp
                | ExportFormat::Pcx
        )
    }
}

/// Color model of an exported file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    /// Full color (RGB).
    #[default]
    Color,
    /// Shades of gray.
    Grayscale,
    /// Black and white only.
    Monochrome,
    /// Four-color process (TIFF; other formats are written in color).
    Cmyk,
}

impl ColorMode {
    /// All modes.
    pub const ALL: [ColorMode; 4] =
        [ColorMode::Color, ColorMode::Grayscale, ColorMode::Monochrome, ColorMode::Cmyk];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            ColorMode::Color => "Color (RGB)",
            ColorMode::Grayscale => "Grayscale",
            ColorMode::Monochrome => "Monochrome (black and white)",
            ColorMode::Cmyk => "CMYK (TIFF)",
        }
    }
}

/// Compression of TIFF files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TiffCompression {
    /// No compression.
    None,
    /// PackBits run-length encoding.
    PackBits,
    /// Lempel-Ziv-Welch (lossless, smallest).
    #[default]
    Lzw,
}

impl TiffCompression {
    /// All methods.
    pub const ALL: [TiffCompression; 3] =
        [TiffCompression::None, TiffCompression::PackBits, TiffCompression::Lzw];

    /// Display name.
    pub fn label(self) -> &'static str {
        match self {
            TiffCompression::None => "None",
            TiffCompression::PackBits => "PackBits",
            TiffCompression::Lzw => "LZW",
        }
    }
}

/// Export settings.
#[derive(Debug, Clone, Copy)]
pub struct ExportSettings {
    /// Resolution for raster formats (dots per inch).
    pub dpi: f32,
    /// Keep a transparent background (PNG, TIFF, SVG, PDF).
    pub transparent: bool,
    /// Color model.
    pub color: ColorMode,
    /// TIFF compression.
    pub tiff_compression: TiffCompression,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            dpi: 300.0,
            transparent: false,
            color: ColorMode::Color,
            tiff_compression: TiffCompression::Lzw,
        }
    }
}

/// Luma (ITU-R BT.601) of a color, 0–255.
pub fn luma(c: variance_core::style::Color) -> u8 {
    ((u32::from(c.r) * 299 + u32::from(c.g) * 587 + u32::from(c.b) * 114) / 1000) as u8
}

/// Applies a grayscale or monochrome color model to the colors of a display list (vector
/// formats; raster formats convert pixels instead).
pub fn apply_color_mode(dl: &mut DisplayList, mode: ColorMode) {
    use variance_core::style::Color;
    let map = |c: Color, fill: bool| -> Color {
        match mode {
            ColorMode::Grayscale => {
                let g = luma(c);
                Color { r: g, g, b: g, a: c.a }
            }
            ColorMode::Monochrome => {
                // Light fills stay white; everything else becomes black.
                let white = if fill { luma(c) > 200 || c.a < 60 } else { luma(c) > 245 };
                let v = if white { 255 } else { 0 };
                Color { r: v, g: v, b: v, a: if c.a == 0 { 0 } else { 255 } }
            }
            _ => c,
        }
    };
    if matches!(mode, ColorMode::Color | ColorMode::Cmyk) {
        return;
    }
    if let Some(bg) = dl.background.as_mut() {
        *bg = map(*bg, true);
    }
    for it in &mut dl.items {
        match &mut it.prim {
            Prim::Line { stroke, .. } => stroke.color = map(stroke.color, false),
            Prim::Polygon { fill, stroke, .. }
            | Prim::Rect { fill, stroke, .. }
            | Prim::Circle { fill, stroke, .. } => {
                if let Some(f) = fill.as_mut() {
                    *f = map(*f, true);
                }
                if let Some(s) = stroke.as_mut() {
                    s.color = map(s.color, false);
                }
            }
            Prim::Text { color, .. } => *color = map(*color, false),
            Prim::Image { data, .. } => {
                if let Some(gray) = picture::to_gray_png(data, mode == ColorMode::Monochrome) {
                    *data = std::sync::Arc::new(gray);
                }
            }
        }
    }
}

/// Export errors.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    /// The format is not available in this build.
    #[error("format not supported in this build: {0:?}")]
    Unsupported(ExportFormat),
    /// Encoding failure.
    #[error("export failed: {0}")]
    Encode(String),
}

/// Display list of any graph or layout sheet.
pub fn render_sheet(project: &Project, id: SheetId, opts: RenderOptions) -> Option<DisplayList> {
    match project.sheet(id)?.kind() {
        SheetKind::Graph => Some(render_graph(project, id, opts)),
        SheetKind::Layout => Some(render_layout(project, id, opts)),
        _ => None,
    }
}

/// Encodes a display list in the given format.
///
/// # Errors
///
/// [`ExportError::Unsupported`] for a raster format in a build without the `raster`
/// feature, and [`ExportError::Encode`] when a raster image cannot be produced.
pub fn export(
    dl: &DisplayList,
    format: ExportFormat,
    settings: ExportSettings,
) -> Result<Vec<u8>, ExportError> {
    let mut dl = dl.clone();
    if settings.transparent {
        dl.background = None;
    }
    if !format.is_raster() {
        apply_color_mode(&mut dl, settings.color);
    }
    match format {
        ExportFormat::Svg => Ok(svg::to_svg(&dl).into_bytes()),
        ExportFormat::Pdf => Ok(pdf::to_pdf(&dl)),
        ExportFormat::Eps => Ok(eps::to_eps(&dl).into_bytes()),
        ExportFormat::Emf => Ok(emf::to_emf(&dl)),
        ExportFormat::Wmf => Ok(wmf::to_wmf(&dl)),
        #[cfg(feature = "raster")]
        _ => raster::to_raster(&dl, format, settings),
        #[cfg(not(feature = "raster"))]
        f => Err(ExportError::Unsupported(f)),
    }
}

#[cfg(test)]
mod tests;
