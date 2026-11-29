//! Pictures placed on graphs and layouts: format detection, size, decoding.
//!
//! Pictures are kept encoded (PNG, JPEG, or SVG) in the project and in display lists;
//! EMF and WMF vector metafiles are converted to lossless SVG on import. Each backend
//! embeds pictures in the most direct way (data URI in SVG, DCT stream for JPEG in PDF,
//! high-resolution rasterization or decoded pixels otherwise).

/// Encoding of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    /// Portable Network Graphics.
    Png,
    /// JPEG (JFIF/Exif).
    Jpeg,
    /// Scalable Vector Graphics (imported from `.svg`, `.emf`, or `.wmf`).
    Svg,
}

impl PictureKind {
    /// MIME type.
    pub fn mime(self) -> &'static str {
        match self {
            PictureKind::Png => "image/png",
            PictureKind::Jpeg => "image/jpeg",
            PictureKind::Svg => "image/svg+xml",
        }
    }
}

/// Detects the encoding from the first bytes.
pub fn kind(data: &[u8]) -> Option<PictureKind> {
    if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some(PictureKind::Png)
    } else if data.starts_with(&[0xFF, 0xD8]) {
        Some(PictureKind::Jpeg)
    } else if is_svg(data) {
        Some(PictureKind::Svg)
    } else {
        None
    }
}

/// Returns whether `data` is a UTF-8 SVG document (with or without an XML declaration).
fn is_svg(data: &[u8]) -> bool {
    let head = &data[..data.len().min(512)];
    let Ok(text) = std::str::from_utf8(head) else { return false };
    let trimmed = text.trim_start_matches('\u{feff}').trim_start();
    (trimmed.starts_with("<svg") || trimmed.starts_with("<?xml")) && trimmed.contains("<svg")
}

/// Reads the pixel size `(w, h)` of an SVG document.
fn svg_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    #[cfg(feature = "raster")]
    {
        let opt =
            resvg::usvg::Options { fontdb: crate::raster::font_database(), ..Default::default() };
        if let Ok(tree) = resvg::usvg::Tree::from_data(data, &opt) {
            let sz = tree.size();
            return Some((sz.width().round().max(1.0) as u32, sz.height().round().max(1.0) as u32));
        }
    }
    // Lightweight fallback parsing `viewBox="x y w h"` when `raster` is disabled.
    let text = std::str::from_utf8(data).ok()?;
    let idx = text.find("viewBox=")?;
    let rest = &text[idx + 8..];
    let q = rest.chars().next()?;
    let inner = rest.get(1..)?.split(q).next()?;
    let nums: Vec<f32> = inner
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    (nums.len() == 4 && nums[2] > 0.0 && nums[3] > 0.0)
        .then(|| (nums[2].round().max(1.0) as u32, nums[3].round().max(1.0) as u32))
}

/// Pixel size and, for JPEG, the number of color components, read from the header
/// without decoding the picture.
pub fn header(data: &[u8]) -> Option<(u32, u32, u8)> {
    match kind(data)? {
        PictureKind::Png => {
            // Signature (8) + IHDR length (4) + "IHDR" (4) + width (4) + height (4).
            let be =
                |i: usize| u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
            (data.len() >= 24 && &data[12..16] == b"IHDR").then(|| (be(16), be(20), 0))
        }
        PictureKind::Jpeg => {
            let mut i = 2;
            while i + 9 < data.len() {
                if data[i] != 0xFF {
                    i += 1;
                    continue;
                }
                let marker = data[i + 1];
                if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
                    i += 2;
                    continue;
                }
                let len = usize::from(u16::from_be_bytes([data[i + 2], data[i + 3]]));
                // Start-of-frame markers (baseline, extended, progressive, lossless…).
                if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
                    let h = u32::from(u16::from_be_bytes([data[i + 5], data[i + 6]]));
                    let w = u32::from(u16::from_be_bytes([data[i + 7], data[i + 8]]));
                    return Some((w, h, data[i + 9]));
                }
                i += 2 + len;
            }
            None
        }
        PictureKind::Svg => svg_dimensions(data).map(|(w, h)| (w, h, 4)),
    }
}

/// `data:` URI of a picture (SVG embedding).
pub fn data_uri(data: &[u8]) -> Option<String> {
    let k = kind(data)?;
    Some(format!("data:{};base64,{}", k.mime(), variance_core::base64::encode(data)))
}

/// Rasterizes an SVG document to crisp RGBA pixels (up to 3× scale, capped at 2048 px per side).
#[cfg(feature = "raster")]
fn decode_svg_rgba(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let opt = resvg::usvg::Options { fontdb: crate::raster::font_database(), ..Default::default() };
    let tree = resvg::usvg::Tree::from_data(data, &opt).ok()?;
    let sz = tree.size();
    let max_dim = sz.width().max(sz.height()).max(1.0);
    let scale = (3.0f32).min(2048.0 / max_dim).max(1.0);
    let w = (sz.width() * scale).ceil().clamp(1.0, 2048.0) as u32;
    let h = (sz.height() * scale).ceil().clamp(1.0, 2048.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    let tf = resvg::tiny_skia::Transform::from_scale(w as f32 / sz.width(), h as f32 / sz.height());
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some((w, h, rgba))
}

/// Decoded picture: width, height and RGBA pixels (row-major, not premultiplied).
#[cfg(feature = "raster")]
pub fn decode_rgba(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if kind(data) == Some(PictureKind::Svg) {
        return decode_svg_rgba(data);
    }
    let img = image::load_from_memory(data).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((w, h, img.into_raw()))
}

/// Without the `raster` feature pictures cannot be decoded.
#[cfg(not(feature = "raster"))]
pub fn decode_rgba(_data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    None
}

/// Picture converted to grayscale (or thresholded to black and white) and re-encoded as
/// PNG; `None` when the picture cannot be decoded.
#[cfg(feature = "raster")]
pub fn to_gray_png(data: &[u8], monochrome: bool) -> Option<Vec<u8>> {
    let img = if kind(data) == Some(PictureKind::Svg) {
        let (w, h, rgba) = decode_svg_rgba(data)?;
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w, h, rgba)?)
    } else {
        image::load_from_memory(data).ok()?
    };
    let mut gray = img.to_luma_alpha8();
    if monochrome {
        for p in gray.pixels_mut() {
            p.0[0] = if p.0[0] > 127 { 255 } else { 0 };
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLumaA8(gray).write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// RGBA pixels encoded as PNG.
#[cfg(feature = "raster")]
pub fn encode_png_rgba(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let img = image::RgbaImage::from_raw(w, h, rgba.to_vec())?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Without the `raster` feature pictures cannot be encoded.
#[cfg(not(feature = "raster"))]
pub fn encode_png_rgba(_w: u32, _h: u32, _rgba: &[u8]) -> Option<Vec<u8>> {
    None
}

/// Without the `raster` feature pictures cannot be converted.
#[cfg(not(feature = "raster"))]
pub fn to_gray_png(_data: &[u8], _monochrome: bool) -> Option<Vec<u8>> {
    None
}

/// Picture cropped (fractions cut off on the left, top, right and bottom) and turned by
/// `quarter_turns` clockwise quarter turns, re-encoded as PNG. The picture itself is
/// returned when nothing changes. Results are cached, since graphs are redrawn often.
#[cfg(feature = "raster")]
pub fn transformed(
    data: &[u8],
    crop: [f32; 4],
    quarter_turns: u8,
) -> Option<std::sync::Arc<Vec<u8>>> {
    use std::sync::{Arc, Mutex, OnceLock};
    type Key = (u64, [u32; 4], u8);
    /// Pictures already transformed, with the transformed bytes.
    type Cache = Vec<(Key, Arc<Vec<u8>>)>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let crop = crop.map(|c| if c.is_finite() { c.clamp(0.0, 0.45) } else { 0.0 });
    let turns = quarter_turns % 4;
    if turns == 0 && crop.iter().all(|c| *c == 0.0) {
        return Some(Arc::new(data.to_vec()));
    }
    // FNV-1a over the bytes identifies the picture.
    let hash = data
        .iter()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
    let key: Key = (hash ^ data.len() as u64, crop.map(f32::to_bits), turns);
    let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
    if let Some(hit) = cache.lock().ok()?.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone()) {
        return Some(hit);
    }
    let img = if kind(data) == Some(PictureKind::Svg) {
        let (sw, sh, rgba) = decode_svg_rgba(data)?;
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(sw, sh, rgba)?)
    } else {
        image::load_from_memory(data).ok().filter(|i| i.width() > 0 && i.height() > 0)?
    };
    let (w, h) = (img.width() as f32, img.height() as f32);
    let x0 = ((w * crop[0]).round() as u32).min(img.width().saturating_sub(1));
    let y0 = ((h * crop[1]).round() as u32).min(img.height().saturating_sub(1));
    let cw = ((w * (1.0 - crop[0] - crop[2])).round() as u32).clamp(1, img.width() - x0);
    let ch = ((h * (1.0 - crop[1] - crop[3])).round() as u32).clamp(1, img.height() - y0);
    let img = img.crop_imm(x0, y0, cw, ch);
    let img = match turns {
        1 => img.rotate90(),
        2 => img.rotate180(),
        3 => img.rotate270(),
        _ => img,
    };
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    let bytes = Arc::new(out.into_inner());
    if let Ok(mut c) = cache.lock() {
        if c.len() >= 16 {
            c.remove(0);
        }
        c.push((key, bytes.clone()));
    }
    Some(bytes)
}

/// Without the `raster` feature pictures are drawn without crop or rotation.
#[cfg(not(feature = "raster"))]
pub fn transformed(
    data: &[u8],
    _crop: [f32; 4],
    _quarter_turns: u8,
) -> Option<std::sync::Arc<Vec<u8>>> {
    Some(std::sync::Arc::new(data.to_vec()))
}

/// Crops `data` and rotates it counter-clockwise by an arbitrary `angle_deg` (degrees).
/// Exact multiples of 90° delegate to [`transformed`].
#[cfg(feature = "raster")]
pub fn transformed_angle(
    data: &[u8],
    crop: [f32; 4],
    angle_deg: f32,
) -> Option<std::sync::Arc<Vec<u8>>> {
    let rem = angle_deg.rem_euclid(90.0);
    if rem.min(90.0 - rem) < 0.01 {
        let turns = ((angle_deg / 90.0).round() as i32).rem_euclid(4) as u8;
        return transformed(data, crop, turns);
    }
    let cropped = transformed(data, crop, 0)?;
    let (sw, sh, src) = decode_rgba(&cropped)?;
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let dw = ((sw as f32 * cos.abs() + sh as f32 * sin.abs()).ceil() as u32).max(1);
    let dh = ((sw as f32 * sin.abs() + sh as f32 * cos.abs()).ceil() as u32).max(1);
    let (scx, scy) = (sw as f32 / 2.0, sh as f32 / 2.0);
    let (dcx, dcy) = (dw as f32 / 2.0, dh as f32 / 2.0);
    let mut dst = vec![0u8; (dw as usize) * (dh as usize) * 4];
    for y in 0..dh {
        let dy = y as f32 + 0.5 - dcy;
        for x in 0..dw {
            let dx = x as f32 + 0.5 - dcx;
            // Inverse CCW screen-Y rotation back into source pixel coordinates.
            let sx = scx + dx * cos - dy * sin - 0.5;
            let sy = scy + dx * sin + dy * cos - 0.5;
            let px = sample_bilinear(&src, sw, sh, sx, sy);
            let idx = ((y as usize) * (dw as usize) + x as usize) * 4;
            dst[idx..idx + 4].copy_from_slice(&px);
        }
    }
    encode_png_rgba(dw, dh, &dst).map(std::sync::Arc::new)
}

/// Samples an RGBA pixel at floating-point `(x, y)` with bilinear filtering (transparent outside).
#[cfg(feature = "raster")]
fn sample_bilinear(src: &[u8], w: u32, h: u32, x: f32, y: f32) -> [u8; 4] {
    if x < 0.0 || y < 0.0 || x > (w - 1) as f32 || y > (h - 1) as f32 {
        return [0, 0, 0, 0];
    }
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let at = |px: u32, py: u32| -> [f32; 4] {
        let i = ((py as usize) * (w as usize) + px as usize) * 4;
        [f32::from(src[i]), f32::from(src[i + 1]), f32::from(src[i + 2]), f32::from(src[i + 3])]
    };
    let (p00, p10, p01, p11) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    let mut out = [0u8; 4];
    for c in 0..4 {
        let top = p00[c] * (1.0 - fx) + p10[c] * fx;
        let bot = p01[c] * (1.0 - fx) + p11[c] * fx;
        out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Without the `raster` feature arbitrary-angle rotation returns the raw bytes unchanged.
#[cfg(not(feature = "raster"))]
pub fn transformed_angle(
    data: &[u8],
    _crop: [f32; 4],
    _angle_deg: f32,
) -> Option<std::sync::Arc<Vec<u8>>> {
    Some(std::sync::Arc::new(data.to_vec()))
}

/// Picture ready to be placed on a graph or layout: PNG, JPEG, and valid SVG files are kept
/// as they are; EMF and WMF vector metafiles are converted to lossless SVG; GIF, BMP, TIFF,
/// TGA, ICO, and PCX pictures are converted to PNG. Returns `None` for unsupported input.
pub fn embeddable(data: &[u8]) -> Option<Vec<u8>> {
    if let Some(k) = kind(data) {
        if k == PictureKind::Svg {
            // Confirm the SVG is parseable before embedding.
            svg_dimensions(data)?;
        }
        return Some(data.to_vec());
    }
    if let Some(svg) = crate::metafile::to_svg_bytes(data) {
        return Some(svg);
    }
    let (w, h, rgba) = decode_rgba(data).or_else(|| decode_pcx(data))?;
    encode_png_rgba(w, h, &rgba)
}

/// Decodes a PCX picture (8 bits per plane: 256-color palette or 24-bit RGB), the format
/// written by the PCX export: width, height and RGBA pixels.
pub fn decode_pcx(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if data.len() < 128 || data[0] != 0x0A || data[2] != 1 || data[3] != 8 {
        return None;
    }
    let le = |i: usize| usize::from(u16::from_le_bytes([data[i], data[i + 1]]));
    let (w, h) = (le(8).checked_sub(le(4))? + 1, le(10).checked_sub(le(6))? + 1);
    let planes = usize::from(data[65]);
    let per_line = le(66);
    if !(planes == 1 || planes == 3) || per_line < w || w * h > 100_000_000 {
        return None;
    }
    // Run-length decoding of all scan lines (each line holds `planes` plane lines).
    let total = per_line * planes * h;
    let mut raw = Vec::with_capacity(total);
    let mut i = 128;
    while raw.len() < total && i < data.len() {
        let b = data[i];
        i += 1;
        if b >= 0xC0 {
            let v = *data.get(i)?;
            i += 1;
            raw.extend(std::iter::repeat_n(v, usize::from(b & 0x3F)));
        } else {
            raw.push(b);
        }
    }
    raw.truncate(total);
    if raw.len() < total {
        return None;
    }
    let palette = (planes == 1)
        .then(|| {
            let p = data.len().checked_sub(769)?;
            (data[p] == 0x0C).then(|| &data[p + 1..])
        })
        .flatten();
    if planes == 1 && palette.is_none() {
        return None;
    }
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let line = &raw[y * per_line * planes..(y + 1) * per_line * planes];
        for x in 0..w {
            match palette {
                Some(pal) => {
                    let k = usize::from(line[x]) * 3;
                    rgba.extend_from_slice(&[pal[k], pal[k + 1], pal[k + 2], 255]);
                }
                None => rgba.extend_from_slice(&[
                    line[x],
                    line[per_line + x],
                    line[2 * per_line + x],
                    255,
                ]),
            }
        }
    }
    Some((w as u32, h as u32, rgba))
}

/// Decoded picture flattened onto white: width, height and RGB pixels.
pub fn decode_rgb_on_white(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h, rgba) = decode_rgba(data)?;
    let rgb = rgba
        .chunks_exact(4)
        .flat_map(|p| {
            let a = u16::from(p[3]);
            [0, 1, 2].map(|i| ((u16::from(p[i]) * a + 255 * (255 - a)) / 255) as u8)
        })
        .collect();
    Some((w, h, rgb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_are_read_without_decoding() {
        // Minimal PNG header: 3 × 2 pixels.
        let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&3u32.to_be_bytes());
        png.extend_from_slice(&2u32.to_be_bytes());
        assert_eq!(kind(&png), Some(PictureKind::Png));
        assert_eq!(header(&png), Some((3, 2, 0)));
        // Minimal JPEG: SOI, APP0 (length 4), SOF0 for 5 × 7 pixels, 3 components.
        let jpeg = [
            0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00,
            0x07, 0x00, 0x05, 0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        assert_eq!(kind(&jpeg), Some(PictureKind::Jpeg));
        assert_eq!(header(&jpeg), Some((5, 7, 3)));
        assert!(data_uri(&jpeg).unwrap().starts_with("data:image/jpeg;base64,"));
        assert_eq!(kind(b"GIF89a"), None);
    }

    #[test]
    fn vector_svg_emf_wmf_import_and_embed() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40" viewBox="0 0 80 40"><rect x="2" y="2" width="76" height="36" fill="#285F9E"/></svg>"##;
        assert_eq!(kind(svg), Some(PictureKind::Svg));
        assert_eq!(header(svg), Some((80, 40, 4)));
        assert!(data_uri(svg).unwrap().starts_with("data:image/svg+xml;base64,"));
        let emb = embeddable(svg).expect("SVG embeddable");
        assert_eq!(emb, svg);
        #[cfg(feature = "raster")]
        {
            let (w, h, rgba) = decode_rgba(&emb).expect("SVG rasterizes");
            assert!(w >= 80 && h >= 40 && rgba.len() == (w * h * 4) as usize);
            let turned = transformed(&emb, [0.0; 4], 1).expect("SVG rotates");
            assert_eq!(kind(&turned), Some(PictureKind::Png));
        }

        // EMF and WMF files convert to lossless SVG on import.
        let mut dl = crate::display::DisplayList::new(100.0, 60.0, None);
        dl.rect(
            5.0,
            5.0,
            90.0,
            50.0,
            Some(variance_core::style::Color::rgb(40, 95, 158)),
            None,
            crate::display::Tag::None,
        );
        let emf = crate::emf::to_emf(&dl);
        let emb_emf = embeddable(&emf).expect("EMF imports as vector SVG");
        assert_eq!(kind(&emb_emf), Some(PictureKind::Svg));

        let wmf = crate::wmf::to_wmf(&dl);
        let emb_wmf = embeddable(&wmf).expect("WMF imports as vector SVG");
        assert_eq!(kind(&emb_wmf), Some(PictureKind::Svg));
    }
}
