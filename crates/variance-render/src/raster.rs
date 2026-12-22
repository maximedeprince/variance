//! Raster export (PNG, JPEG, TIFF, BMP, PCX) through resvg, in color, grayscale,
//! monochrome or CMYK (TIFF). The resolution is written in every file so that the
//! picture keeps its physical size when inserted in a document.

use crate::display::DisplayList;
use crate::{ColorMode, ExportError, ExportFormat, ExportSettings, TiffCompression};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, fontdb};
use std::io::Cursor;
use std::sync::{Arc, OnceLock};

/// Fonts of the text of the pictures, loaded once.
pub(crate) fn font_database() -> Arc<fontdb::Database> {
    static DB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        #[cfg(not(target_arch = "wasm32"))]
        db.load_system_fonts();
        // A browser gives no access to the fonts of the system: the pictures use those of the
        // interface.
        #[cfg(target_arch = "wasm32")]
        load_font(&mut db, epaint_default_fonts::UBUNTU_LIGHT);
        complete_fonts(&mut db);
        Arc::new(db)
    })
    .clone()
}

/// Adds a font built into the program.
fn load_font(db: &mut fontdb::Database, font: &'static [u8]) {
    db.load_font_source(fontdb::Source::Binary(Arc::new(font)));
}

/// Completes the fonts found in `db` with those built into the program, then gives each
/// generic family the first font present: Arial, Times New Roman and Courier New, or the
/// closest ones. A family without a font would leave its text out of the pictures.
fn complete_fonts(db: &mut fontdb::Database) {
    load_font(db, crate::fonts::DEJAVU_SANS);
    #[cfg(target_arch = "wasm32")]
    load_font(db, epaint_default_fonts::HACK_REGULAR);
    let first = |names: &[&str]| {
        let present = |name: &str| db.faces().any(|f| f.families.iter().any(|(n, _)| n == name));
        names.iter().find(|n| present(n)).map_or("DejaVu Sans", |n| *n).to_string()
    };
    let sans = first(&["Arial", "Liberation Sans", "Arimo", "Nimbus Sans", "Helvetica", "Ubuntu"]);
    let serif = first(&[
        "Times New Roman",
        "Liberation Serif",
        "Tinos",
        "Nimbus Roman",
        "DejaVu Serif",
        "Ubuntu",
    ]);
    let monospace = first(&[
        "Courier New",
        "Liberation Mono",
        "Cousine",
        "Nimbus Mono PS",
        "DejaVu Sans Mono",
        "Hack",
    ]);
    db.set_sans_serif_family(sans);
    db.set_serif_family(serif);
    db.set_monospace_family(monospace);
}

/// An encoding error with the message of `e`.
fn encode_err(e: impl std::fmt::Display) -> ExportError {
    ExportError::Encode(e.to_string())
}

/// Renders a display list to pixels at `dpi`.
///
/// # Errors
///
/// [`ExportError::Encode`] when the drawing cannot be rasterized or the image would be
/// too large.
pub fn to_pixmap(dl: &DisplayList, dpi: f32) -> Result<Pixmap, ExportError> {
    draw(dl, dpi, font_database())
}

/// Renders a display list with the given fonts.
fn draw(dl: &DisplayList, dpi: f32, fontdb: Arc<fontdb::Database>) -> Result<Pixmap, ExportError> {
    let svg = crate::svg::to_svg(dl);
    let opt = usvg::Options { fontdb, ..Default::default() };
    let tree = usvg::Tree::from_str(&svg, &opt).map_err(encode_err)?;
    let w = ((dl.width * dpi / 72.0).ceil() as u32).clamp(1, 30_000);
    let h = ((dl.height * dpi / 72.0).ceil() as u32).clamp(1, 30_000);
    let mut pixmap =
        Pixmap::new(w, h).ok_or_else(|| ExportError::Encode("image too large".into()))?;
    let size = tree.size();
    let transform = Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

/// Rendered picture as RGBA pixels (not premultiplied), flattened onto white when the
/// format or the color model cannot keep transparency, with the color model applied.
///
/// # Errors
///
/// As [`to_pixmap`].
pub fn to_rgba(
    dl: &DisplayList,
    format: ExportFormat,
    settings: ExportSettings,
) -> Result<image::RgbaImage, ExportError> {
    let pixmap = to_pixmap(dl, settings.dpi)?;
    let opaque = matches!(format, ExportFormat::Jpeg | ExportFormat::Bmp | ExportFormat::Pcx)
        || matches!(settings.color, ColorMode::Monochrome | ColorMode::Cmyk);
    let (w, h) = (pixmap.width(), pixmap.height());
    let mut rgba = image::RgbaImage::new(w, h);
    for (dst, src) in rgba.pixels_mut().zip(pixmap.pixels()) {
        let c = src.demultiply();
        let mut px = [c.red(), c.green(), c.blue(), c.alpha()];
        if opaque || dl.background.is_some() {
            let a = u16::from(px[3]);
            for v in &mut px[..3] {
                *v = ((u16::from(*v) * a + 255 * (255 - a)) / 255) as u8;
            }
            px[3] = 255;
        }
        match settings.color {
            ColorMode::Grayscale => {
                let g = ((u32::from(px[0]) * 299 + u32::from(px[1]) * 587 + u32::from(px[2]) * 114)
                    / 1000) as u8;
                px[..3].fill(g);
            }
            ColorMode::Monochrome => {
                let g = (u32::from(px[0]) * 299 + u32::from(px[1]) * 587 + u32::from(px[2]) * 114)
                    / 1000;
                px[..3].fill(if g > 127 { 255 } else { 0 });
            }
            _ => {}
        }
        *dst = image::Rgba(px);
    }
    Ok(rgba)
}

/// CRC-32 (ISO-HDLC) used by PNG chunks.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// Inserts a `pHYs` chunk (pixels per meter) right after `IHDR`.
fn png_with_dpi(png: Vec<u8>, dpi: f32) -> Vec<u8> {
    if png.len() < 33 || &png[12..16] != b"IHDR" {
        return png;
    }
    let ppm = (dpi / 0.0254).round() as u32;
    let mut chunk = Vec::with_capacity(21);
    chunk.extend_from_slice(&9u32.to_be_bytes());
    let mut body = b"pHYs".to_vec();
    body.extend_from_slice(&ppm.to_be_bytes());
    body.extend_from_slice(&ppm.to_be_bytes());
    body.push(1); // unit: meter
    chunk.extend_from_slice(&body);
    chunk.extend_from_slice(&crc32(&body).to_be_bytes());
    let mut out = png[..33].to_vec(); // signature (8) + IHDR chunk (25)
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&png[33..]);
    out
}

/// 24-bit PCX (three color planes, run-length encoded).
fn to_pcx(img: &image::RgbaImage, dpi: f32) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let bytes_per_line = (w as usize).div_ceil(2) * 2;
    let mut out = vec![0u8; 128];
    out[0] = 10; // ZSoft
    out[1] = 5; // version 3.0
    out[2] = 1; // RLE
    out[3] = 8; // bits per pixel and plane
    let put16 =
        |o: &mut Vec<u8>, at: usize, v: u16| o[at..at + 2].copy_from_slice(&v.to_le_bytes());
    put16(&mut out, 8, (w - 1).min(65535) as u16);
    put16(&mut out, 10, (h - 1).min(65535) as u16);
    put16(&mut out, 12, dpi.round() as u16);
    put16(&mut out, 14, dpi.round() as u16);
    out[65] = 3; // planes
    put16(&mut out, 66, bytes_per_line as u16);
    put16(&mut out, 68, 1); // color palette info
    let raw = img.as_raw();
    let mut line = vec![0u8; bytes_per_line];
    for y in 0..h as usize {
        for plane in 0..3 {
            for x in 0..w as usize {
                line[x] = raw[(y * w as usize + x) * 4 + plane];
            }
            let mut i = 0;
            while i < line.len() {
                let v = line[i];
                let mut run = 1;
                while i + run < line.len() && line[i + run] == v && run < 63 {
                    run += 1;
                }
                if run > 1 || v >= 0xC0 {
                    out.push(0xC0 | run as u8);
                }
                out.push(v);
                i += run;
            }
        }
    }
    out
}

/// Encodes a TIFF image with the compression and the color model of `settings` (CMYK included).
fn to_tiff(img: &image::RgbaImage, settings: ExportSettings) -> Result<Vec<u8>, ExportError> {
    use tiff::encoder::{Compression, Rational, TiffEncoder, colortype};
    use tiff::tags::ResolutionUnit;
    let (w, h) = img.dimensions();
    let compression = match settings.tiff_compression {
        TiffCompression::None => Compression::Uncompressed,
        TiffCompression::PackBits => Compression::Packbits,
        TiffCompression::Lzw => Compression::Lzw,
    };
    let mut buf = Cursor::new(Vec::new());
    let mut enc = TiffEncoder::new(&mut buf).map_err(encode_err)?.with_compression(compression);
    let dpi = Rational { n: settings.dpi.round().max(1.0) as u32, d: 1 };
    macro_rules! write_image {
        ($ct:ty, $data:expr) => {{
            let mut image = enc.new_image::<$ct>(w, h).map_err(encode_err)?;
            image.resolution(ResolutionUnit::Inch, dpi);
            image.write_data($data).map_err(encode_err)?;
        }};
    }
    let raw = img.as_raw();
    match settings.color {
        ColorMode::Cmyk => {
            // Naive conversion with full black generation.
            let cmyk: Vec<u8> = raw
                .chunks_exact(4)
                .flat_map(|p| {
                    let (r, g, b) =
                        (f32::from(p[0]) / 255.0, f32::from(p[1]) / 255.0, f32::from(p[2]) / 255.0);
                    let k = 1.0 - r.max(g).max(b);
                    let d = (1.0 - k).max(1e-6);
                    let ch = |v: f32| (((1.0 - v - k) / d).clamp(0.0, 1.0) * 255.0).round() as u8;
                    [ch(r), ch(g), ch(b), (k * 255.0).round() as u8]
                })
                .collect();
            write_image!(colortype::CMYK8, &cmyk);
        }
        ColorMode::Grayscale | ColorMode::Monochrome => {
            // The image has no alpha channel: transparent pixels are composited on white.
            let gray: Vec<u8> = raw
                .chunks_exact(4)
                .map(|p| {
                    let a = f32::from(p[3]) / 255.0;
                    (f32::from(p[0]) * a + 255.0 * (1.0 - a)).round() as u8
                })
                .collect();
            write_image!(colortype::Gray8, &gray);
        }
        ColorMode::Color => write_image!(colortype::RGBA8, raw),
    }
    Ok(buf.into_inner())
}

/// Encodes a display list as a raster image.
///
/// # Errors
///
/// [`ExportError::Encode`] when the drawing cannot be rasterized or the image cannot be
/// encoded.
pub fn to_raster(
    dl: &DisplayList,
    format: ExportFormat,
    settings: ExportSettings,
) -> Result<Vec<u8>, ExportError> {
    let img = to_rgba(dl, format, settings)?;
    let gray = matches!(settings.color, ColorMode::Grayscale | ColorMode::Monochrome);
    let mut buf = Cursor::new(Vec::new());
    match format {
        ExportFormat::Png => {
            let dynimg = if gray {
                image::DynamicImage::ImageLumaA8(
                    image::DynamicImage::ImageRgba8(img).to_luma_alpha8(),
                )
            } else {
                image::DynamicImage::ImageRgba8(img)
            };
            dynimg.write_to(&mut buf, image::ImageFormat::Png).map_err(encode_err)?;
            return Ok(png_with_dpi(buf.into_inner(), settings.dpi));
        }
        ExportFormat::Jpeg => {
            use image::codecs::jpeg::{JpegEncoder, PixelDensity};
            let mut enc = JpegEncoder::new_with_quality(&mut buf, 92);
            enc.set_pixel_density(PixelDensity::dpi(
                settings.dpi.round().clamp(1.0, 65535.0) as u16
            ));
            let dynimg = image::DynamicImage::ImageRgba8(img);
            if gray {
                enc.encode_image(&dynimg.to_luma8()).map_err(encode_err)?;
            } else {
                enc.encode_image(&dynimg.to_rgb8()).map_err(encode_err)?;
            }
        }
        ExportFormat::Tiff => return to_tiff(&img, settings),
        ExportFormat::Bmp => {
            image::DynamicImage::ImageRgba8(img)
                .to_rgb8()
                .write_to(&mut buf, image::ImageFormat::Bmp)
                .map_err(encode_err)?;
            let mut bytes = buf.into_inner();
            // biXPelsPerMeter / biYPelsPerMeter of the BITMAPINFOHEADER.
            if bytes.len() >= 46 {
                let ppm = ((settings.dpi / 0.0254).round() as i32).to_le_bytes();
                bytes[38..42].copy_from_slice(&ppm);
                bytes[42..46].copy_from_slice(&ppm);
            }
            return Ok(bytes);
        }
        ExportFormat::Pcx => return Ok(to_pcx(&img, settings.dpi)),
        other => return Err(ExportError::Unsupported(other)),
    }
    Ok(buf.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{Font, HAlign, Prim, Tag, VAlign};

    /// Number of pixels drawn by `text` in the font family `family`.
    fn ink(text: &str, family: &str, db: &Arc<fontdb::Database>) -> usize {
        let mut dl = DisplayList::new(200.0, 40.0, None);
        let font = Font::new(family, 14.0);
        let color = variance_core::style::Color::BLACK;
        let (halign, valign) = (HAlign::Left, VAlign::Middle);
        let text = text.to_string();
        dl.push(
            Prim::Text { x: 5.0, y: 20.0, text, font, color, halign, valign, angle: 0.0 },
            Tag::None,
        );
        let pixmap = draw(&dl, 72.0, db.clone()).unwrap();
        pixmap.pixels().iter().filter(|p| p.alpha() > 0).count()
    }

    #[test]
    fn text_is_drawn_with_or_without_the_fonts_of_the_system() {
        let mut embedded = fontdb::Database::new();
        complete_fonts(&mut embedded);
        for (fonts, db) in [("embedded", Arc::new(embedded)), ("system", font_database())] {
            for family in ["Arial", "Times New Roman", "Courier New", "Georgia", "Unknown"] {
                assert!(ink("Dose", family, &db) > 50, "{family}, {fonts} fonts");
            }
            for sign in ["\u{207B}", "\u{2099}", "\u{2191}", "\u{2208}", "\u{2713}", "\u{3B1}"] {
                assert!(ink(sign, "Arial", &db) > 3, "{sign}, {fonts} fonts");
            }
        }
    }

    #[test]
    fn png_resolution_chunk() {
        // The CRC of "IEND" is a well-known constant.
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&[0; 17]);
        png.extend_from_slice(b"rest");
        let out = png_with_dpi(png, 300.0);
        assert_eq!(&out[37..41], b"pHYs");
        assert_eq!(u32::from_be_bytes(out[41..45].try_into().unwrap()), 11811);
        assert!(out.ends_with(b"rest"));
    }

    #[test]
    fn pcx_round_trip_and_picture_import() {
        let mut img = image::RgbaImage::from_pixel(7, 3, image::Rgba([10, 120, 230, 255]));
        img.put_pixel(2, 1, image::Rgba([250, 0, 0, 255]));
        let pcx = to_pcx(&img, 96.0);
        let (w, h, rgba) = crate::picture::decode_pcx(&pcx).expect("PCX decodes");
        assert_eq!((w, h), (7, 3));
        assert_eq!(&rgba[(7 + 2) * 4..(7 + 2) * 4 + 4], &[250, 0, 0, 255]);
        assert_eq!(&rgba[..4], &[10, 120, 230, 255]);
        // Pictures of other formats are converted to PNG to be placed on graphs.
        let png = crate::picture::embeddable(&pcx).expect("PCX converted");
        assert_eq!(crate::picture::kind(&png), Some(crate::picture::PictureKind::Png));
        let mut gif = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut gif, image::ImageFormat::Gif).unwrap();
        assert!(crate::picture::embeddable(gif.get_ref()).is_some());
        assert!(crate::picture::embeddable(b"not a picture").is_none());
    }

    #[test]
    fn pictures_are_cropped_and_turned() {
        // 4 × 2 picture: left half red, right half blue.
        let img = image::RgbaImage::from_fn(4, 2, |x, _| {
            if x < 2 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 255, 255]) }
        });
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut png, image::ImageFormat::Png).unwrap();
        let png = png.into_inner();
        let same = crate::picture::transformed(&png, [0.0; 4], 0).unwrap();
        assert_eq!(*same, png);
        // Cropping the left half keeps the blue part only.
        let right = crate::picture::transformed(&png, [0.45, 0.0, 0.0, 0.0], 0).unwrap();
        let (w, h, px) = crate::picture::decode_rgba(&right).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(&px[..4], &[0, 0, 255, 255]);
        // A quarter turn swaps width and height; the cached result is reused.
        let turned = crate::picture::transformed(&png, [0.0; 4], 1).unwrap();
        assert_eq!(crate::picture::decode_rgba(&turned).unwrap().0, 2);
        let again = crate::picture::transformed(&png, [0.0; 4], 5).unwrap();
        assert!(Arc::ptr_eq(&turned, &again));
    }

    #[test]
    fn pcx_run_length_encoding() {
        let img = image::RgbaImage::from_pixel(5, 2, image::Rgba([200, 10, 10, 255]));
        let pcx = to_pcx(&img, 150.0);
        assert_eq!(&pcx[..4], &[10, 5, 1, 8]);
        assert_eq!(pcx[65], 3);
        // Each plane line (6 bytes) of a single color: one run of 5 + the padding byte.
        assert_eq!(&pcx[128..131], &[0xC5, 200, 0]);
    }
}
