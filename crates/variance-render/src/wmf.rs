//! Windows Metafile (WMF) export: the older 16-bit vector format, with an Aldus
//! "placeable" header giving its physical size.
//!
//! Coordinates are 16-bit: the resolution (units per inch) is lowered for very large
//! pictures so that every coordinate fits. Texts are written in Windows-1252, Greek letters
//! and mathematical signs with the Symbol font; pictures become 24-bit DIBs; translucent
//! colors are blended with white.

use crate::display::{DisplayList, Font, HAlign, Prim, Stroke, VAlign};
use crate::metrics::{baseline_offsets, char_advances, font_runs, symbol_code};
use variance_core::style::Color;

// Record types of the Windows metafile format, named as in its specification.
const META_SETBKMODE: u16 = 0x0102;
const META_SETMAPMODE: u16 = 0x0103;
const META_SETPOLYFILLMODE: u16 = 0x0106;
const META_SETTEXTALIGN: u16 = 0x012E;
const META_SETTEXTCOLOR: u16 = 0x0209;
const META_SETWINDOWORG: u16 = 0x020B;
const META_SETWINDOWEXT: u16 = 0x020C;
const META_SELECTOBJECT: u16 = 0x012D;
const META_DELETEOBJECT: u16 = 0x01F0;
const META_CREATEPENINDIRECT: u16 = 0x02FA;
const META_CREATEFONTINDIRECT: u16 = 0x02FB;
const META_CREATEBRUSHINDIRECT: u16 = 0x02FC;
const META_POLYGON: u16 = 0x0324;
const META_POLYLINE: u16 = 0x0325;
const META_ELLIPSE: u16 = 0x0418;
const META_RECTANGLE: u16 = 0x041B;
const META_EXTTEXTOUT: u16 = 0x0A32;
const META_STRETCHDIB: u16 = 0x0F43;

/// Object slots created once and never deleted: a null pen, a null brush and a default
/// font (selected before a temporary object is deleted: GDI refuses to delete selected
/// objects).
const NULL_PEN_SLOT: u16 = 0;
const NULL_BRUSH_SLOT: u16 = 1;
const DEFAULT_FONT_SLOT: u16 = 2;

/// Color blended with white according to its alpha, as a GDI `COLORREF` (0x00BBGGRR).
fn colorref(c: Color) -> u32 {
    let a = u32::from(c.a);
    let mix = |v: u8| (u32::from(v) * a + 255 * (255 - a)) / 255;
    mix(c.r) | (mix(c.g) << 8) | (mix(c.b) << 16)
}

/// Windows-1252 encoding (unsupported characters become '?').
fn ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            '−' | '⁻' => b'-',
            '€' => 0x80,
            '…' => 0x85,
            '–' => 0x96,
            '—' => 0x97,
            '•' => 0x95,
            c if (c as u32) < 0x80 => c as u8,
            c if (0xA0..=0xFF).contains(&(c as u32)) => c as u32 as u8,
            _ => b'?',
        })
        .collect()
}

/// A WMF file being written: its 16-bit words, the size of its largest record and its object table.
struct Writer {
    words: Vec<u16>,
    max_record: u32,
    scale: f32,
    /// Slots of the object table in use.
    slots: Vec<bool>,
    text_color: Option<u32>,
}

impl Writer {
    /// A coordinate in points converted to logical units, within the 16-bit range.
    fn c(&self, v: f32) -> i16 {
        (v * self.scale).round().clamp(-32767.0, 32767.0) as i16
    }

    /// Appends a record: its size in words, its function and its parameters.
    fn record(&mut self, function: u16, params: &[u16]) {
        let size = 3 + params.len() as u32;
        self.words.push((size & 0xFFFF) as u16);
        self.words.push((size >> 16) as u16);
        self.words.push(function);
        self.words.extend_from_slice(params);
        self.max_record = self.max_record.max(size);
    }

    /// Creates an object: it takes the lowest free slot of the object table.
    fn create(&mut self, function: u16, params: &[u16]) -> u16 {
        self.record(function, params);
        if let Some(i) = self.slots.iter().position(|u| !u) {
            self.slots[i] = true;
            i as u16
        } else {
            self.slots.push(true);
            (self.slots.len() - 1) as u16
        }
    }

    /// Deletes the object of `slot` and frees the slot.
    fn delete(&mut self, slot: u16) {
        self.record(META_DELETEOBJECT, &[slot]);
        self.slots[slot as usize] = false;
    }

    /// The parameters of a pen for `st`: style (solid, dashed, dotted), width and color; the null
    /// pen for `None`.
    fn pen_params(st: Option<&Stroke>, scale: f32) -> Vec<u16> {
        match st.filter(|s| s.width > 0.0 && s.color.a > 0) {
            Some(s) => {
                let style = if s.dash.is_empty() {
                    0
                } else if s.dash.first().copied().unwrap_or(0.0) <= s.width * 1.5 {
                    2 // PS_DOT
                } else if s.dash.len() > 2 {
                    3 // PS_DASHDOT
                } else {
                    1 // PS_DASH
                };
                let width = (s.width * scale).round().max(1.0) as u16;
                let c = colorref(s.color);
                vec![style, width, 0, (c & 0xFFFF) as u16, (c >> 16) as u16]
            }
            None => vec![5, 0, 0, 0, 0], // PS_NULL
        }
    }

    /// The parameters of a solid brush of `fill`; the null brush for `None`.
    fn brush_params(fill: Option<Color>) -> Vec<u16> {
        match fill.filter(|c| c.a > 0) {
            Some(f) => {
                let c = colorref(f);
                vec![0, (c & 0xFFFF) as u16, (c >> 16) as u16, 0] // BS_SOLID
            }
            None => vec![1, 0, 0, 0], // BS_NULL
        }
    }

    /// Draws with a temporary pen and brush, then frees them.
    fn with_tools(
        &mut self,
        stroke: Option<&Stroke>,
        fill: Option<Color>,
        draw: impl FnOnce(&mut Self),
    ) {
        let pen = stroke.map(|s| {
            let params = Self::pen_params(Some(s), self.scale);
            let slot = self.create(META_CREATEPENINDIRECT, &params);
            self.record(META_SELECTOBJECT, &[slot]);
            slot
        });
        if pen.is_none() {
            self.record(META_SELECTOBJECT, &[NULL_PEN_SLOT]);
        }
        let brush = fill.filter(|c| c.a > 0).map(|f| {
            let params = Self::brush_params(Some(f));
            let slot = self.create(META_CREATEBRUSHINDIRECT, &params);
            self.record(META_SELECTOBJECT, &[slot]);
            slot
        });
        if brush.is_none() {
            self.record(META_SELECTOBJECT, &[NULL_BRUSH_SLOT]);
        }
        draw(self);
        self.record(META_SELECTOBJECT, &[NULL_PEN_SLOT]);
        self.record(META_SELECTOBJECT, &[NULL_BRUSH_SLOT]);
        for slot in [pen, brush].into_iter().flatten() {
            self.delete(slot);
        }
    }

    /// A polyline or polygon record (`function`) through `pts`.
    fn poly(&mut self, function: u16, pts: &[(f32, f32)]) {
        if pts.len() < 2 {
            return;
        }
        let mut p = vec![pts.len().min(32000) as u16];
        for (x, y) in pts.iter().take(32000) {
            p.push(self.c(*x) as u16);
            p.push(self.c(*y) as u16);
        }
        self.record(function, &p);
    }

    /// A record of a shape inscribed in a rectangle (rectangle or ellipse).
    fn rect_like(&mut self, function: u16, x0: f32, y0: f32, x1: f32, y1: f32) {
        // Parameters in reverse order: bottom, right, top, left.
        let p = [self.c(y1) as u16, self.c(x1) as u16, self.c(y0) as u16, self.c(x0) as u16];
        self.record(function, &p);
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a text primitive: position, string, font, color, alignments and angle"
    )]
    /// Text run by run (the Symbol font for Greek letters and mathematical signs), each run with
    /// its own font and the advance of each character.
    fn text(
        &mut self,
        x: f32,
        y: f32,
        text: &str,
        font: &Font,
        color: Color,
        halign: HAlign,
        valign: VAlign,
        angle: f32,
    ) {
        if text.is_empty() {
            return;
        }
        let tc = colorref(color);
        if self.text_color != Some(tc) {
            self.record(META_SETTEXTCOLOR, &[(tc & 0xFFFF) as u16, (tc >> 16) as u16]);
            self.text_color = Some(tc);
        }
        let (ox, dy) = baseline_offsets(text, font, halign, valign);
        let (s, c) = angle.to_radians().sin_cos();
        let advances = char_advances(text, font);
        let mut along = ox; // distance along the baseline
        let mut index = 0;
        for (symbol, run) in font_runs(text) {
            let n = run.chars().count();
            let bytes: Vec<u8> =
                if symbol { run.chars().filter_map(symbol_code).collect() } else { ansi(&run) };
            let face = if symbol {
                "Symbol"
            } else if font.family.is_empty() {
                "Arial"
            } else {
                font.family.as_str()
            };
            let height = -((font.size * self.scale).round().max(1.0) as i16);
            let escapement = (angle * 10.0).round() as i16;
            let mut p = vec![
                height as u16,
                0,
                escapement as u16,
                escapement as u16,
                if font.bold { 700 } else { 400 },
                u16::from(font.italic), // italic, underline
                u16::from(if symbol { 2u8 } else { 0u8 }) << 8, // strikeout, charset
                0,                      // out and clip precision
                0x22 << 8,              // quality, pitch and family
            ];
            let mut name: Vec<u8> = face.bytes().take(31).collect();
            name.push(0);
            if name.len() % 2 == 1 {
                name.push(0);
            }
            p.extend(name.chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])));
            let slot = self.create(META_CREATEFONTINDIRECT, &p);
            self.record(META_SELECTOBJECT, &[slot]);
            let (sx, sy) = (x + along * c + dy * s, y - along * s + dy * c);
            let run_adv: Vec<f32> = advances[index..(index + n).min(advances.len())].to_vec();
            let mut q = vec![self.c(sy) as u16, self.c(sx) as u16, bytes.len() as u16, 0];
            let mut padded = bytes.clone();
            if padded.len() % 2 == 1 {
                padded.push(0);
            }
            q.extend(padded.chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])));
            q.extend(
                run_adv.iter().take(bytes.len()).map(|a| (a * self.scale).round() as i16 as u16),
            );
            self.record(META_EXTTEXTOUT, &q);
            self.record(META_SELECTOBJECT, &[DEFAULT_FONT_SLOT]);
            self.delete(slot);
            along += run_adv.iter().sum::<f32>();
            index += n;
        }
    }

    /// A picture stretched into the rectangle, as a device-independent bitmap.
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, data: &[u8]) {
        let Some((pw, ph, rgb)) = crate::picture::decode_rgb_on_white(data) else {
            self.with_tools(None, Some(Color::rgb(225, 225, 225)), |wr| {
                wr.rect_like(META_RECTANGLE, x, y, x + w, y + h);
            });
            return;
        };
        let row = (pw as usize * 3).div_ceil(4) * 4;
        let mut dib = Vec::with_capacity(40 + row * ph as usize);
        dib.extend_from_slice(&40u32.to_le_bytes());
        dib.extend_from_slice(&(pw as i32).to_le_bytes());
        dib.extend_from_slice(&(ph as i32).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&24u16.to_le_bytes());
        for v in [0u32, (row * ph as usize) as u32, 0, 0, 0, 0] {
            dib.extend_from_slice(&v.to_le_bytes());
        }
        for yy in (0..ph as usize).rev() {
            let start = dib.len();
            for xx in 0..pw as usize {
                let s = (yy * pw as usize + xx) * 3;
                dib.extend_from_slice(&[rgb[s + 2], rgb[s + 1], rgb[s]]);
            }
            dib.resize(start + row, 0);
        }
        let rop = 0x00CC_0020u32; // SRCCOPY
        let mut p = vec![(rop & 0xFFFF) as u16, (rop >> 16) as u16, 0];
        p.extend([ph as u16, pw as u16, 0, 0]);
        p.extend([self.c(h) as u16, self.c(w) as u16, self.c(y) as u16, self.c(x) as u16]);
        p.extend(dib.chunks(2).map(|b| u16::from_le_bytes([b[0], *b.get(1).unwrap_or(&0)])));
        self.record(META_STRETCHDIB, &p);
    }
}

/// Converts a display list to a placeable WMF file.
pub fn to_wmf(dl: &DisplayList) -> Vec<u8> {
    // Units per point: 20 (twips) unless the picture would overflow 16-bit coordinates.
    let scale = (32000.0 / dl.width.max(dl.height).max(1.0)).min(20.0);
    let inch = (scale * 72.0).floor().max(1.0) as u16;
    let scale = f32::from(inch) / 72.0;
    let mut w =
        Writer { words: Vec::new(), max_record: 0, scale, slots: Vec::new(), text_color: None };
    let (wx, wy) = (w.c(dl.width), w.c(dl.height));
    w.record(META_SETMAPMODE, &[8]); // MM_ANISOTROPIC
    w.record(META_SETWINDOWORG, &[0, 0]);
    w.record(META_SETWINDOWEXT, &[wy as u16, wx as u16]);
    w.record(META_SETBKMODE, &[1]);
    w.record(META_SETPOLYFILLMODE, &[2]);
    w.record(META_SETTEXTALIGN, &[24]); // TA_BASELINE
    let null_pen = Writer::pen_params(None, scale);
    w.create(META_CREATEPENINDIRECT, &null_pen);
    w.create(META_CREATEBRUSHINDIRECT, &Writer::brush_params(None));
    // Default font: Arial, 10 points.
    let mut font = vec![(-(10.0 * scale).round() as i16) as u16, 0, 0, 0, 400, 0, 0, 0, 0x22 << 8];
    font.extend(b"Arial\0".chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])));
    w.create(META_CREATEFONTINDIRECT, &font);
    if let Some(bg) = dl.background.filter(|c| c.a > 0) {
        w.with_tools(None, Some(bg), |wr| {
            wr.rect_like(META_RECTANGLE, 0.0, 0.0, dl.width + 0.1, dl.height + 0.1);
        });
    }
    for it in &dl.items {
        match &it.prim {
            Prim::Line { points, stroke } => {
                w.with_tools(Some(stroke), None, |wr| wr.poly(META_POLYLINE, points));
            }
            Prim::Polygon { points, fill, stroke } => {
                w.with_tools(stroke.as_ref(), *fill, |wr| wr.poly(META_POLYGON, points));
            }
            Prim::Rect { x, y, w: rw, h, fill, stroke } => {
                if fill.is_none_or(|c| c.a == 0) && stroke.is_none() {
                    continue;
                }
                w.with_tools(stroke.as_ref(), *fill, |wr| {
                    wr.rect_like(META_RECTANGLE, *x, *y, x + rw, y + h);
                });
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                w.with_tools(stroke.as_ref(), *fill, |wr| {
                    wr.rect_like(META_ELLIPSE, cx - r, cy - r, cx + r, cy + r);
                });
            }
            Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                w.text(*x, *y, text, font, *color, *halign, *valign, *angle);
            }
            Prim::Image { x, y, w: iw, h, data } => w.image(*x, *y, *iw, *h, data),
        }
    }
    w.record(0x0000, &[]); // META_EOF
    // Metafile header (9 words) followed by the records.
    let total_words = 9 + w.words.len() as u32;
    let mut out = Vec::with_capacity(22 + total_words as usize * 2);
    // Placeable header.
    let mut placeable: Vec<u16> = vec![0xCDD7, 0x9AC6, 0, 0, 0, wx as u16, wy as u16, inch, 0, 0];
    let checksum = placeable.iter().fold(0u16, |a, v| a ^ v);
    placeable.push(checksum);
    for v in placeable {
        out.extend_from_slice(&v.to_le_bytes());
    }
    let objects = w.slots.len() as u16;
    let header: [u16; 9] = [
        1,
        9,
        0x0300,
        (total_words & 0xFFFF) as u16,
        (total_words >> 16) as u16,
        objects,
        (w.max_record & 0xFFFF) as u16,
        (w.max_record >> 16) as u16,
        0,
    ];
    for v in header.iter().chain(&w.words) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Tag;

    #[test]
    fn placeable_header_and_records() {
        let mut dl = DisplayList::new(300.0, 200.0, Some(Color::WHITE));
        dl.line((0.0, 0.0), (300.0, 200.0), Stroke::solid(Color::BLACK, 1.0), Tag::None);
        dl.text(
            10.0,
            10.0,
            "β-blocker ≥ 2",
            Font::new("Arial", 10.0),
            Color::BLACK,
            HAlign::Left,
            VAlign::Top,
            0.0,
            Tag::None,
        );
        let wmf = to_wmf(&dl);
        assert_eq!(&wmf[0..4], &[0xD7, 0xCD, 0xC6, 0x9A]);
        // Checksum: XOR of the first ten words.
        let words: Vec<u16> =
            wmf[..22].chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        assert_eq!(words[..10].iter().fold(0, |a, v| a ^ v), words[10]);
        // The size in the metafile header matches the file.
        let size = u32::from(words.len() as u16); // placeable words
        let total = u32::from_le_bytes([wmf[28], wmf[29], wmf[30], wmf[31]]);
        assert_eq!((wmf.len() as u32 - size * 2) / 2, total);
        // Last record: META_EOF.
        assert_eq!(&wmf[wmf.len() - 6..], &[3, 0, 0, 0, 0, 0]);
    }
}
