//! PDF export with the standard 14 fonts (Helvetica family, plus Symbol for Greek letters
//! and mathematical signs): no font embedding is needed. Pictures are embedded as image
//! XObjects (JPEG streams directly, other pictures as compressed RGB with a soft mask), and
//! content streams are compressed.

use crate::display::{DisplayList, HAlign, Prim, Stroke, VAlign};
use crate::metrics::{baseline_offsets, font_runs, symbol_code};
use crate::picture::{self, PictureKind};
use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str};
use variance_core::style::Color;

/// Encodes text in WinAnsi (Windows-1252), replacing unsupported characters.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            // Minus signs (the true one and the superscript one).
            '−' | '⁻' => b'-',
            '€' => 0x80,
            '…' => 0x85,
            '–' => 0x96,
            '—' => 0x97,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '⁰' => b'0',
            '⁴' => b'4',
            '⁵' => b'5',
            '⁶' => b'6',
            '⁷' => b'7',
            '⁸' => b'8',
            '⁹' => b'9',
            c if (c as u32) < 0x80 => c as u8,
            c if (0xA0..=0xFF).contains(&(c as u32)) => c as u32 as u8,
            _ => b'?',
        })
        .collect()
}

/// Compresses data with the zlib format used by PDF streams.
fn deflate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 6)
}

/// A picture to embed, with the XObject name used in the content stream.
struct Embedded {
    data: std::sync::Arc<Vec<u8>>,
}

/// The content stream of the page being written, with the transparencies and the pictures it uses.
struct Writer {
    c: Content,
    alphas: Vec<u8>,
    height: f32,
    images: Vec<Embedded>,
}

impl Writer {
    /// Sets the transparency `a` (a graphic state named after it).
    fn alpha(&mut self, a: u8) {
        if !self.alphas.contains(&a) {
            self.alphas.push(a);
        }
        let name = format!("GS{a}");
        self.c.set_parameters(Name(name.as_bytes()));
    }

    /// Sets the fill color and its transparency.
    fn fill_color(&mut self, col: Color) {
        self.alpha(col.a);
        self.c.set_fill_rgb(col.r as f32 / 255.0, col.g as f32 / 255.0, col.b as f32 / 255.0);
    }

    /// Sets the color, transparency, width and dash pattern of the lines.
    fn stroke(&mut self, st: &Stroke) {
        self.alpha(st.color.a);
        let col = st.color;
        self.c.set_stroke_rgb(col.r as f32 / 255.0, col.g as f32 / 255.0, col.b as f32 / 255.0);
        self.c.set_line_width(st.width);
        self.c.set_dash_pattern(st.dash.iter().copied(), 0.0);
    }

    /// A path through `pts`, closed when asked (the Y axis of PDF points up).
    fn path(&mut self, pts: &[(f32, f32)], close: bool) {
        for (i, (x, y)) in pts.iter().enumerate() {
            if i == 0 {
                self.c.move_to(*x, self.height - y);
            } else {
                self.c.line_to(*x, self.height - y);
            }
        }
        if close {
            self.c.close_path();
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a text primitive: position, string, font, color, alignments and angle"
    )]
    /// A text run by run (Helvetica or Courier, and Symbol for Greek letters and mathematical
    /// signs), placed from its alignment and angle.
    fn text(
        &mut self,
        x: f32,
        y: f32,
        text: &str,
        font: &crate::display::Font,
        color: Color,
        halign: HAlign,
        valign: VAlign,
        angle: f32,
    ) {
        // F1–F4: Helvetica, F5: Symbol, F6–F9: Courier, F10–F13: Times.
        let variant = match (font.bold, font.italic) {
            (true, true) => 3,
            (true, false) => 1,
            (false, true) => 2,
            _ => 0,
        };
        let first = match crate::metrics::font_category(&font.family) {
            crate::metrics::FontCategory::Sans => 1,
            crate::metrics::FontCategory::Mono => 6,
            crate::metrics::FontCategory::Serif => 10,
        };
        let fname = format!("F{}", first + variant);
        let fname = fname.as_bytes();
        let (ox, dy) = baseline_offsets(text, font, halign, valign);
        let oy = -dy;
        let (s, c) = angle.to_radians().sin_cos();
        let (px, py) = (x, self.height - y);
        let tx = px + ox * c - oy * s;
        let ty = py + ox * s + oy * c;
        self.fill_color(color);
        self.c.begin_text();
        self.c.set_text_matrix([c, s, -s, c, tx, ty]);
        // Runs alternate between Helvetica and Symbol; the text position advances by
        // itself after each run.
        for (symbol, run) in font_runs(text) {
            if symbol {
                self.c.set_font(Name(b"F5"), font.size);
                let bytes: Vec<u8> = run.chars().filter_map(symbol_code).collect();
                self.c.show(Str(&bytes));
            } else {
                self.c.set_font(Name(fname), font.size);
                self.c.show(Str(&win_ansi(&run)));
            }
        }
        self.c.end_text();
    }

    /// A picture stretched into the rectangle; it is embedded once, however often it is drawn.
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, data: &std::sync::Arc<Vec<u8>>) {
        let index = if let Some(i) =
            self.images.iter().position(|e| std::sync::Arc::ptr_eq(&e.data, data))
        {
            i
        } else {
            self.images.push(Embedded { data: data.clone() });
            self.images.len() - 1
        };
        self.c.save_state();
        self.c.transform([w, 0.0, 0.0, h, x, self.height - y - h]);
        let name = format!("Im{index}");
        self.c.x_object(Name(name.as_bytes()));
        self.c.restore_state();
    }
}

/// Image XObject samples ready to write.
enum Samples {
    /// JPEG stream copied as is.
    Jpeg { data: std::sync::Arc<Vec<u8>>, w: u32, h: u32, gray: bool },
    /// Decoded pixels: compressed RGB and, when not opaque, a compressed alpha mask.
    Pixels { rgb: Vec<u8>, alpha: Option<Vec<u8>>, w: u32, h: u32 },
    /// The picture could not be decoded: a light gray placeholder is drawn.
    Placeholder,
}

/// The samples of a picture as PDF embeds them: a JPEG stream as is, or decoded pixels.
fn samples(data: &std::sync::Arc<Vec<u8>>) -> Samples {
    if picture::kind(data) == Some(PictureKind::Jpeg)
        && let Some((w, h, components)) = picture::header(data)
        && (components == 1 || components == 3)
    {
        return Samples::Jpeg { data: data.clone(), w, h, gray: components == 1 };
    }
    match picture::decode_rgba(data) {
        Some((w, h, rgba)) => {
            let opaque = rgba.chunks_exact(4).all(|p| p[3] == 255);
            let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            let alpha = (!opaque)
                .then(|| deflate(&rgba.chunks_exact(4).map(|p| p[3]).collect::<Vec<u8>>()));
            Samples::Pixels { rgb: deflate(&rgb), alpha, w, h }
        }
        None => Samples::Placeholder,
    }
}

/// Converts a display list to a single-page PDF document.
pub fn to_pdf(dl: &DisplayList) -> Vec<u8> {
    to_pdf_pages(&[dl])
}

/// Writes the content stream of one page; pictures and transparency levels are collected
/// in `w` across pages.
fn draw_page(w: &mut Writer, dl: &DisplayList, decoded: &[(std::sync::Arc<Vec<u8>>, Samples)]) {
    if let Some(bg) = dl.background.filter(|c| c.a > 0) {
        w.fill_color(bg);
        w.c.rect(0.0, 0.0, dl.width, dl.height);
        w.c.fill_nonzero();
    }
    for it in &dl.items {
        match &it.prim {
            Prim::Line { points, stroke } => {
                w.stroke(stroke);
                w.path(points, false);
                w.c.stroke();
            }
            Prim::Polygon { points, fill, stroke } => {
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    w.fill_color(f);
                    w.path(points, true);
                    w.c.fill_nonzero();
                }
                if let Some(st) = stroke {
                    w.stroke(st);
                    w.path(points, true);
                    w.c.stroke();
                }
            }
            Prim::Rect { x, y, w: rw, h, fill, stroke } => {
                let py = w.height - y - h;
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    w.fill_color(f);
                    w.c.rect(*x, py, *rw, *h);
                    w.c.fill_nonzero();
                }
                if let Some(st) = stroke {
                    w.stroke(st);
                    w.c.rect(*x, py, *rw, *h);
                    w.c.stroke();
                }
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                // Four Bézier arcs.
                let k = 0.552_284_8 * r;
                let (x, y) = (*cx, w.height - cy);
                let draw = |c: &mut Content| {
                    c.move_to(x + r, y);
                    c.cubic_to(x + r, y + k, x + k, y + r, x, y + r);
                    c.cubic_to(x - k, y + r, x - r, y + k, x - r, y);
                    c.cubic_to(x - r, y - k, x - k, y - r, x, y - r);
                    c.cubic_to(x + k, y - r, x + r, y - k, x + r, y);
                    c.close_path();
                };
                if let Some(f) = fill.filter(|c| c.a > 0) {
                    w.fill_color(f);
                    draw(&mut w.c);
                    w.c.fill_nonzero();
                }
                if let Some(st) = stroke {
                    w.stroke(st);
                    draw(&mut w.c);
                    w.c.stroke();
                }
            }
            Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                w.text(*x, *y, text, font, *color, *halign, *valign, *angle);
            }
            Prim::Image { x, y, w: iw, h, data } => {
                let placeholder = decoded
                    .iter()
                    .find(|(d, _)| std::sync::Arc::ptr_eq(d, data))
                    .is_none_or(|(_, s)| matches!(s, Samples::Placeholder));
                if placeholder {
                    w.fill_color(Color::rgb(225, 225, 225));
                    w.c.rect(*x, w.height - y - h, *iw, *h);
                    w.c.fill_nonzero();
                } else {
                    w.image(*x, *y, *iw, *h, data);
                }
            }
        }
    }
}

/// Converts display lists to a PDF document with one page per list (each page keeps the
/// size of its list).
pub fn to_pdf_pages(pages: &[&DisplayList]) -> Vec<u8> {
    // Pictures are decoded once, before the content is written, so that undecodable
    // pictures become placeholders.
    let mut decoded: Vec<(std::sync::Arc<Vec<u8>>, Samples)> = Vec::new();
    for it in pages.iter().flat_map(|dl| dl.items.iter()) {
        if let Prim::Image { data, .. } = &it.prim
            && !decoded.iter().any(|(d, _)| std::sync::Arc::ptr_eq(d, data))
        {
            decoded.push((data.clone(), samples(data)));
        }
    }
    let mut w = Writer { c: Content::new(), alphas: Vec::new(), height: 0.0, images: Vec::new() };
    let mut contents = Vec::with_capacity(pages.len());
    for dl in pages {
        w.c = Content::new();
        w.height = dl.height;
        draw_page(&mut w, dl, &decoded);
        let c = std::mem::replace(&mut w.c, Content::new());
        contents.push(deflate(&c.finish()));
    }
    let mut pdf = Pdf::new();
    let catalog = Ref::new(1);
    let tree = Ref::new(2);
    let fonts: Vec<Ref> = (3..16).map(Ref::new).collect();
    let mut next = 16;
    let mut alloc = || {
        let r = Ref::new(next);
        next += 1;
        r
    };
    let page_refs: Vec<(Ref, Ref)> = pages.iter().map(|_| (alloc(), alloc())).collect();
    let gs_refs: Vec<(String, Ref)> =
        w.alphas.iter().map(|a| (format!("GS{a}"), alloc())).collect();
    let image_refs: Vec<(Ref, Ref)> = w.images.iter().map(|_| (alloc(), alloc())).collect();
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids(page_refs.iter().map(|p| p.0)).count(pages.len() as i32);
    let resources = Resources { fonts: &fonts, gs: &gs_refs, images: &image_refs };
    page_objects(&mut pdf, pages, (&page_refs, tree), &resources);
    font_objects(&mut pdf, &fonts);
    for ((_, r), a) in gs_refs.iter().zip(&w.alphas) {
        let alpha = *a as f32 / 255.0;
        pdf.ext_graphics(*r).non_stroking_alpha(alpha).stroking_alpha(alpha);
    }
    image_objects(&mut pdf, &w.images, &image_refs, &decoded);
    for (content, (_, content_id)) in contents.iter().zip(&page_refs) {
        pdf.stream(*content_id, content).filter(Filter::FlateDecode);
    }
    pdf.finish()
}

/// The objects every page refers to.
struct Resources<'a> {
    /// The standard fonts F1 to F9.
    fonts: &'a [Ref],
    /// The graphic states of the transparencies, by name.
    gs: &'a [(String, Ref)],
    /// The pictures and their transparency masks.
    images: &'a [(Ref, Ref)],
}

/// The page objects: size, content stream and resources (fonts, graphic states of the
/// transparencies, pictures) of each page.
fn page_objects(
    pdf: &mut Pdf,
    pages: &[&DisplayList],
    (page_refs, tree): (&[(Ref, Ref)], Ref),
    res_refs: &Resources<'_>,
) {
    let (fonts, gs_refs, image_refs) = (res_refs.fonts, res_refs.gs, res_refs.images);
    for (dl, (page, content_id)) in pages.iter().zip(page_refs) {
        let mut p = pdf.page(*page);
        p.media_box(Rect::new(0.0, 0.0, dl.width, dl.height));
        p.parent(tree);
        p.contents(*content_id);
        let mut res = p.resources();
        {
            let mut f = res.fonts();
            for (i, r) in fonts.iter().enumerate() {
                let name = format!("F{}", i + 1);
                f.pair(Name(name.as_bytes()), *r);
            }
        }
        {
            let mut g = res.ext_g_states();
            for (name, r) in gs_refs {
                g.pair(Name(name.as_bytes()), *r);
            }
        }
        if !image_refs.is_empty() {
            let mut x = res.x_objects();
            for (i, (r, _)) in image_refs.iter().enumerate() {
                let name = format!("Im{i}");
                x.pair(Name(name.as_bytes()), *r);
            }
        }
    }
}

/// The standard PDF Type 1 fonts: Helvetica, Courier, and Times with their bold and italic faces,
/// plus Symbol for Greek letters and mathematical signs.
fn font_objects(pdf: &mut Pdf, fonts: &[Ref]) {
    for (r, base) in fonts.iter().take(4).zip([
        "Helvetica",
        "Helvetica-Bold",
        "Helvetica-Oblique",
        "Helvetica-BoldOblique",
    ]) {
        pdf.type1_font(*r)
            .base_font(Name(base.as_bytes()))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    // Symbol uses its built-in encoding.
    pdf.type1_font(fonts[4]).base_font(Name(b"Symbol"));
    for (r, base) in fonts.iter().skip(5).take(4).zip([
        "Courier",
        "Courier-Bold",
        "Courier-Oblique",
        "Courier-BoldOblique",
    ]) {
        pdf.type1_font(*r)
            .base_font(Name(base.as_bytes()))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    for (r, base) in fonts.iter().skip(9).take(4).zip([
        "Times-Roman",
        "Times-Bold",
        "Times-Italic",
        "Times-BoldItalic",
    ]) {
        pdf.type1_font(*r)
            .base_font(Name(base.as_bytes()))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
}

/// The pictures, as JPEG data or deflated pixels with their transparency mask.
fn image_objects(
    pdf: &mut Pdf,
    images: &[Embedded],
    image_refs: &[(Ref, Ref)],
    decoded: &[(std::sync::Arc<Vec<u8>>, Samples)],
) {
    for (embedded, (r, mask_ref)) in images.iter().zip(image_refs) {
        let Some((_, s)) = decoded.iter().find(|(d, _)| std::sync::Arc::ptr_eq(d, &embedded.data))
        else {
            continue;
        };
        match s {
            Samples::Jpeg { data, w: iw, h: ih, gray } => {
                let mut img = pdf.image_xobject(*r, data);
                img.filter(Filter::DctDecode);
                img.width(*iw as i32).height(*ih as i32);
                img.bits_per_component(8);
                if *gray {
                    img.color_space().device_gray();
                } else {
                    img.color_space().device_rgb();
                }
            }
            Samples::Pixels { rgb, alpha, w: iw, h: ih } => {
                {
                    let mut img = pdf.image_xobject(*r, rgb);
                    img.filter(Filter::FlateDecode);
                    img.width(*iw as i32).height(*ih as i32);
                    img.bits_per_component(8);
                    img.color_space().device_rgb();
                    if alpha.is_some() {
                        img.s_mask(*mask_ref);
                    }
                }
                if let Some(a) = alpha {
                    let mut mask = pdf.image_xobject(*mask_ref, a);
                    mask.filter(Filter::FlateDecode);
                    mask.width(*iw as i32).height(*ih as i32);
                    mask.bits_per_component(8);
                    mask.color_space().device_gray();
                }
            }
            Samples::Placeholder => {}
        }
    }
}
