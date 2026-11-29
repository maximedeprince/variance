//! Enhanced Metafile (EMF) export, the vector format of Microsoft Office.
//!
//! Logical units are 1/20 point in an anisotropic mapping, so the picture keeps its size
//! (in millimeters) whatever the reference device. Strokes use geometric pens (exact
//! widths and dash patterns), texts are written in UTF-16 with explicit character advances
//! taken from the layout metrics, and pictures become 24-bit DIBs. GDI has no
//! transparency: translucent colors are blended with white.

use crate::display::{DisplayList, Font, HAlign, Prim, Stroke, VAlign};
use crate::metrics::{baseline_offsets, char_advances};
use variance_core::style::Color;

// Record types of the enhanced metafile format, named as in its specification.
const EMR_HEADER: u32 = 1;
const EMR_POLYGON: u32 = 3;
const EMR_POLYLINE: u32 = 4;
const EMR_SETWINDOWEXTEX: u32 = 9;
const EMR_SETWINDOWORGEX: u32 = 10;
const EMR_SETVIEWPORTEXTEX: u32 = 11;
const EMR_SETVIEWPORTORGEX: u32 = 12;
const EMR_EOF: u32 = 14;
const EMR_SETMAPMODE: u32 = 17;
const EMR_SETBKMODE: u32 = 18;
const EMR_SETPOLYFILLMODE: u32 = 19;
const EMR_SETTEXTALIGN: u32 = 22;
const EMR_SETTEXTCOLOR: u32 = 24;
const EMR_SELECTOBJECT: u32 = 37;
const EMR_CREATEBRUSHINDIRECT: u32 = 39;
const EMR_DELETEOBJECT: u32 = 40;
const EMR_ELLIPSE: u32 = 42;
const EMR_RECTANGLE: u32 = 43;
const EMR_STRETCHDIBITS: u32 = 81;
const EMR_EXTCREATEFONTINDIRECTW: u32 = 82;
const EMR_EXTTEXTOUTW: u32 = 84;
const EMR_EXTCREATEPEN: u32 = 95;

const NULL_BRUSH: u32 = 0x8000_0005;
const NULL_PEN: u32 = 0x8000_0008;

/// Reference device: a 96 dpi screen of 1920 × 1080 pixels.
const DEVICE_PX: (i32, i32) = (1920, 1080);
/// Size of the reference device, in millimetres.
const DEVICE_MM: (i32, i32) = (508, 286);

/// Logical units per point.
const UNITS: f32 = 20.0;

/// A length in points converted to logical units.
fn l(v: f32) -> i32 {
    (v * UNITS).round() as i32
}

/// Color blended with white according to its alpha, as a GDI `COLORREF` (0x00BBGGRR).
fn colorref(c: Color) -> u32 {
    let a = u32::from(c.a);
    let mix = |v: u8| (u32::from(v) * a + 255 * (255 - a)) / 255;
    mix(c.r) | (mix(c.g) << 8) | (mix(c.b) << 16)
}

/// What tells two pens apart, so that a pen is created again only when it changes.
#[derive(Clone, PartialEq)]
struct PenKey {
    color: u32,
    width: i32,
    dash: Vec<u32>,
}

/// What tells two fonts apart, so that a font is created again only when it changes.
#[derive(Clone, PartialEq)]
struct FontKey {
    family: String,
    height: i32,
    bold: bool,
    italic: bool,
    escapement: i32,
}

/// An EMF file being written, with the objects (pen, brush, font) currently selected.
struct Writer {
    buf: Vec<u8>,
    records: u32,
    /// Object handles in use (index 0 is reserved by the format).
    used: Vec<bool>,
    pen: Option<(PenKey, u32)>,
    brush: Option<(u32, u32)>,
    font: Option<(FontKey, u32)>,
    text_color: Option<u32>,
}

/// Appends a little-endian `u32`.
fn put_u32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}

/// Appends a little-endian `i32`.
fn put_i32(b: &mut Vec<u8>, v: i32) {
    b.extend_from_slice(&v.to_le_bytes());
}

/// Appends a rectangle: left, top, right, bottom.
fn put_rect(b: &mut Vec<u8>, r: (i32, i32, i32, i32)) {
    put_i32(b, r.0);
    put_i32(b, r.1);
    put_i32(b, r.2);
    put_i32(b, r.3);
}

impl Writer {
    /// Appends a record of type `ty`, its payload padded to a multiple of four bytes.
    fn record(&mut self, ty: u32, payload: &[u8]) {
        let padded = payload.len().div_ceil(4) * 4;
        put_u32(&mut self.buf, ty);
        put_u32(&mut self.buf, (8 + padded) as u32);
        self.buf.extend_from_slice(payload);
        self.buf.resize(self.buf.len() + padded - payload.len(), 0);
        self.records += 1;
    }

    /// Appends a record whose payload is a list of `i32`.
    fn simple(&mut self, ty: u32, values: &[i32]) {
        let mut p = Vec::new();
        for v in values {
            put_i32(&mut p, *v);
        }
        self.record(ty, &p);
    }

    /// The lowest free object handle, now in use.
    fn handle(&mut self) -> u32 {
        if let Some(i) = self.used.iter().skip(1).position(|u| !u) {
            self.used[i + 1] = true;
            (i + 1) as u32
        } else {
            self.used.push(true);
            (self.used.len() - 1) as u32
        }
    }

    /// Deletes the object `h` and frees its handle.
    fn release(&mut self, h: u32) {
        self.record(EMR_DELETEOBJECT, &h.to_le_bytes());
        self.used[h as usize] = false;
    }

    /// Selects the object `h` (or a stock object) into the device context.
    fn select(&mut self, h: u32) {
        self.record(EMR_SELECTOBJECT, &h.to_le_bytes());
    }

    /// Selects a pen for `st` (the null pen for `None`), created only when it changes.
    fn set_pen(&mut self, st: Option<&Stroke>) {
        let Some(st) = st.filter(|s| s.width > 0.0 && s.color.a > 0) else {
            self.select(NULL_PEN);
            return;
        };
        let key = PenKey {
            color: colorref(st.color),
            width: l(st.width).max(1),
            dash: st.dash.iter().map(|d| l(*d).max(1) as u32).collect(),
        };
        if let Some((k, h)) = &self.pen
            && *k == key
        {
            let h = *h;
            self.select(h);
            return;
        }
        let h = self.handle();
        let mut p = Vec::new();
        put_u32(&mut p, h);
        for _ in 0..4 {
            put_u32(&mut p, 0); // no brush bitmap
        }
        // PS_GEOMETRIC | PS_ENDCAP_FLAT | PS_JOIN_ROUND, solid or user-defined dashes.
        let style = 0x0001_0000 | 0x0200 | if key.dash.is_empty() { 0 } else { 7 };
        put_u32(&mut p, style);
        put_u32(&mut p, key.width as u32);
        put_u32(&mut p, 0); // BS_SOLID
        put_u32(&mut p, key.color);
        put_u32(&mut p, 0);
        put_u32(&mut p, key.dash.len() as u32);
        for d in &key.dash {
            put_u32(&mut p, *d);
        }
        self.record(EMR_EXTCREATEPEN, &p);
        self.select(h);
        if let Some((_, old)) = self.pen.replace((key, h)) {
            self.release(old);
        }
    }

    /// Selects a solid brush of `fill` (the null brush for `None`), created only when it changes.
    fn set_brush(&mut self, fill: Option<Color>) {
        let Some(c) = fill.filter(|c| c.a > 0) else {
            self.select(NULL_BRUSH);
            return;
        };
        let color = colorref(c);
        if let Some((k, h)) = self.brush
            && k == color
        {
            self.select(h);
            return;
        }
        let h = self.handle();
        let mut p = Vec::new();
        put_u32(&mut p, h);
        put_u32(&mut p, 0); // BS_SOLID
        put_u32(&mut p, color);
        put_u32(&mut p, 0);
        self.record(EMR_CREATEBRUSHINDIRECT, &p);
        self.select(h);
        if let Some((_, old)) = self.brush.replace((color, h)) {
            self.release(old);
        }
    }

    /// Selects `font` rotated by `angle` degrees, created only when it changes.
    fn set_font(&mut self, font: &Font, angle: f32) {
        let key = FontKey {
            family: if font.family.is_empty() { "Arial".into() } else { font.family.clone() },
            height: -l(font.size).max(1),
            bold: font.bold,
            italic: font.italic,
            escapement: (angle * 10.0).round() as i32,
        };
        if let Some((k, h)) = &self.font
            && *k == key
        {
            let h = *h;
            self.select(h);
            return;
        }
        let h = self.handle();
        let mut p = Vec::new();
        put_u32(&mut p, h);
        put_i32(&mut p, key.height);
        put_i32(&mut p, 0);
        put_i32(&mut p, key.escapement);
        put_i32(&mut p, key.escapement);
        put_i32(&mut p, if key.bold { 700 } else { 400 });
        p.extend_from_slice(&[u8::from(key.italic), 0, 0, 1, 0, 0, 0, 0x22]);
        let mut face: Vec<u16> = key.family.encode_utf16().take(31).collect();
        face.resize(32, 0);
        for c in face {
            p.extend_from_slice(&c.to_le_bytes());
        }
        self.record(EMR_EXTCREATEFONTINDIRECTW, &p);
        self.select(h);
        if let Some((_, old)) = self.font.replace((key, h)) {
            self.release(old);
        }
    }

    /// A polyline or polygon record (`ty`) through `pts`.
    fn points(&mut self, ty: u32, pts: &[(f32, f32)]) {
        if pts.len() < 2 {
            return;
        }
        let lp: Vec<(i32, i32)> = pts.iter().map(|(x, y)| (l(*x), l(*y))).collect();
        let bounds = lp.iter().fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |b, p| {
            (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
        });
        let mut p = Vec::new();
        put_rect(&mut p, bounds);
        put_u32(&mut p, lp.len() as u32);
        for (x, y) in lp {
            put_i32(&mut p, x);
            put_i32(&mut p, y);
        }
        self.record(ty, &p);
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the fields of a text primitive: position, string, font, color, alignments and angle"
    )]
    /// A text record: the string in UTF-16 with the advance of each character, its baseline start
    /// computed from the alignment and the angle.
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
        let units: Vec<u16> = text
            .chars()
            .map(|c| if (c as u32) > 0xFFFF { '?' } else { c })
            .collect::<String>()
            .encode_utf16()
            .collect();
        if units.is_empty() {
            return;
        }
        self.set_font(font, angle);
        let tc = colorref(color);
        if self.text_color != Some(tc) {
            self.record(EMR_SETTEXTCOLOR, &tc.to_le_bytes());
            self.text_color = Some(tc);
        }
        let (ox, dy) = baseline_offsets(text, font, halign, valign);
        // Baseline start: along the rotated baseline (cos, −sin) and perpendicular to it
        // (sin, cos) in this Y-down space.
        let (s, c) = angle.to_radians().sin_cos();
        let (sx, sy) = (x + ox * c + dy * s, y - ox * s + dy * c);
        let advances = char_advances(text, font);
        let mut p = Vec::new();
        put_rect(&mut p, (0, 0, -1, -1));
        put_u32(&mut p, 1); // GM_COMPATIBLE
        p.extend_from_slice(&0f32.to_le_bytes());
        p.extend_from_slice(&0f32.to_le_bytes());
        put_i32(&mut p, l(sx));
        put_i32(&mut p, l(sy));
        put_u32(&mut p, units.len() as u32);
        let off_string = 76u32;
        let string_bytes = (units.len() * 2).div_ceil(4) * 4;
        put_u32(&mut p, off_string);
        put_u32(&mut p, 0); // options
        put_rect(&mut p, (0, 0, 0, 0));
        put_u32(&mut p, off_string + string_bytes as u32);
        for u in &units {
            p.extend_from_slice(&u.to_le_bytes());
        }
        p.resize(p.len() + string_bytes - units.len() * 2, 0);
        // One advance per UTF-16 unit (characters outside the BMP were replaced).
        for (i, _) in units.iter().enumerate() {
            put_u32(&mut p, l(advances.get(i).copied().unwrap_or(0.0)).max(0) as u32);
        }
        self.record(EMR_EXTTEXTOUTW, &p);
    }

    /// A picture stretched into the rectangle, as a device-independent bitmap.
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, data: &[u8]) {
        let Some((pw, ph, rgb)) = crate::picture::decode_rgb_on_white(data) else {
            self.set_pen(None);
            self.set_brush(Some(Color::rgb(225, 225, 225)));
            self.simple(EMR_RECTANGLE, &[l(x), l(y), l(x + w), l(y + h)]);
            return;
        };
        let row = (pw as usize * 3).div_ceil(4) * 4;
        let mut bits = vec![0u8; row * ph as usize];
        for yy in 0..ph as usize {
            let dst = (ph as usize - 1 - yy) * row; // bottom-up rows
            for xx in 0..pw as usize {
                let s = (yy * pw as usize + xx) * 3;
                bits[dst + xx * 3] = rgb[s + 2];
                bits[dst + xx * 3 + 1] = rgb[s + 1];
                bits[dst + xx * 3 + 2] = rgb[s];
            }
        }
        let mut p = Vec::new();
        put_rect(&mut p, (l(x), l(y), l(x + w), l(y + h)));
        for v in [l(x), l(y), 0, 0, pw as i32, ph as i32] {
            put_i32(&mut p, v);
        }
        put_u32(&mut p, 80); // offBmiSrc
        put_u32(&mut p, 40);
        put_u32(&mut p, 120); // offBitsSrc
        put_u32(&mut p, bits.len() as u32);
        put_u32(&mut p, 0); // DIB_RGB_COLORS
        put_u32(&mut p, 0x00CC_0020); // SRCCOPY
        put_i32(&mut p, l(w));
        put_i32(&mut p, l(h));
        // BITMAPINFOHEADER
        put_u32(&mut p, 40);
        put_i32(&mut p, pw as i32);
        put_i32(&mut p, ph as i32);
        p.extend_from_slice(&1u16.to_le_bytes());
        p.extend_from_slice(&24u16.to_le_bytes());
        for v in [0u32, bits.len() as u32, 0, 0, 0, 0] {
            put_u32(&mut p, v);
        }
        p.extend_from_slice(&bits);
        self.record(EMR_STRETCHDIBITS, &p);
    }
}

/// Converts a display list to an EMF file.
pub fn to_emf(dl: &DisplayList) -> Vec<u8> {
    let mut w = Writer {
        buf: Vec::new(),
        records: 0,
        used: vec![true],
        pen: None,
        brush: None,
        font: None,
        text_color: None,
    };
    w.header(dl);
    if let Some(bg) = dl.background.filter(|c| c.a > 0) {
        w.set_pen(None);
        w.set_brush(Some(bg));
        w.simple(EMR_RECTANGLE, &[0, 0, l(dl.width) + 1, l(dl.height) + 1]);
    }
    for it in &dl.items {
        match &it.prim {
            Prim::Line { points, stroke } => {
                w.set_pen(Some(stroke));
                w.points(EMR_POLYLINE, points);
            }
            Prim::Polygon { points, fill, stroke } => {
                w.set_pen(stroke.as_ref());
                w.set_brush(*fill);
                w.points(EMR_POLYGON, points);
            }
            Prim::Rect { x, y, w: rw, h, fill, stroke } => {
                if fill.is_none_or(|c| c.a == 0) && stroke.is_none() {
                    continue;
                }
                w.set_pen(stroke.as_ref());
                w.set_brush(*fill);
                w.simple(EMR_RECTANGLE, &[l(*x), l(*y), l(x + rw), l(y + h)]);
            }
            Prim::Circle { cx, cy, r, fill, stroke } => {
                w.set_pen(stroke.as_ref());
                w.set_brush(*fill);
                w.simple(EMR_ELLIPSE, &[l(cx - r), l(cy - r), l(cx + r), l(cy + r)]);
            }
            Prim::Text { x, y, text, font, color, halign, valign, angle } => {
                w.text(*x, *y, text, font, *color, *halign, *valign, *angle);
            }
            Prim::Image { x, y, w: iw, h, data } => w.image(*x, *y, *iw, *h, data),
        }
    }
    w.finish()
}

impl Writer {
    /// The header record (its sizes and counts are patched by [`Writer::finish`]) and the
    /// setup of the device: mapping mode, window and viewport, text alignment.
    fn header(&mut self, dl: &DisplayList) {
        let px = |pt: f32| (pt / 72.0 * 96.0).ceil() as i32;
        let (wpx, hpx) = (px(dl.width).max(1), px(dl.height).max(1));
        let description: Vec<u16> = "Variance\0Graph\0\0".encode_utf16().collect();
        // Header, completed at the end (sizes and counts).
        let mut hdr = Vec::new();
        put_rect(&mut hdr, (0, 0, wpx - 1, hpx - 1));
        let hmm = |pt: f32| (pt * 2540.0 / 72.0).round() as i32;
        put_rect(&mut hdr, (0, 0, hmm(dl.width), hmm(dl.height)));
        put_u32(&mut hdr, 0x464D_4520); // " EMF"
        put_u32(&mut hdr, 0x0001_0000);
        put_u32(&mut hdr, 0); // bytes (patched)
        put_u32(&mut hdr, 0); // records (patched)
        hdr.extend_from_slice(&0u16.to_le_bytes()); // handles (patched)
        hdr.extend_from_slice(&0u16.to_le_bytes());
        put_u32(&mut hdr, description.len() as u32);
        put_u32(&mut hdr, 108);
        put_u32(&mut hdr, 0);
        put_i32(&mut hdr, DEVICE_PX.0);
        put_i32(&mut hdr, DEVICE_PX.1);
        put_i32(&mut hdr, DEVICE_MM.0);
        put_i32(&mut hdr, DEVICE_MM.1);
        put_u32(&mut hdr, 0);
        put_u32(&mut hdr, 0);
        put_u32(&mut hdr, 0);
        put_u32(&mut hdr, (DEVICE_MM.0 * 1000) as u32);
        put_u32(&mut hdr, (DEVICE_MM.1 * 1000) as u32);
        for c in &description {
            hdr.extend_from_slice(&c.to_le_bytes());
        }
        self.record(EMR_HEADER, &hdr);
        self.simple(EMR_SETMAPMODE, &[8]); // MM_ANISOTROPIC
        self.simple(EMR_SETWINDOWORGEX, &[0, 0]);
        self.simple(EMR_SETWINDOWEXTEX, &[l(dl.width).max(1), l(dl.height).max(1)]);
        self.simple(EMR_SETVIEWPORTORGEX, &[0, 0]);
        self.simple(EMR_SETVIEWPORTEXTEX, &[wpx, hpx]);
        self.simple(EMR_SETBKMODE, &[1]); // TRANSPARENT
        self.simple(EMR_SETPOLYFILLMODE, &[2]); // WINDING
        self.simple(EMR_SETTEXTALIGN, &[24]); // TA_BASELINE | TA_LEFT
    }

    /// Releases the objects still selected, writes the end-of-file record and patches the
    /// header with the size of the file and the counts of records and handles.
    fn finish(mut self) -> Vec<u8> {
        self.select(NULL_PEN);
        self.select(NULL_BRUSH);
        self.select(0x8000_000D); // SYSTEM_FONT, so that our font can be deleted
        for h in [
            self.pen.take().map(|p| p.1),
            self.brush.take().map(|b| b.1),
            self.font.take().map(|f| f.1),
        ]
        .into_iter()
        .flatten()
        {
            self.release(h);
        }
        let mut eof = Vec::new();
        put_u32(&mut eof, 0);
        put_u32(&mut eof, 16);
        put_u32(&mut eof, 20);
        self.record(EMR_EOF, &eof);
        let total = self.buf.len() as u32;
        let (records, handles) = (self.records, self.used.len() as u16);
        self.buf[48..52].copy_from_slice(&total.to_le_bytes());
        self.buf[52..56].copy_from_slice(&records.to_le_bytes());
        self.buf[56..58].copy_from_slice(&handles.to_le_bytes());
        self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Tag;

    #[test]
    fn records_are_well_formed() {
        let mut dl = DisplayList::new(200.0, 100.0, Some(Color::WHITE));
        dl.line((10.0, 10.0), (190.0, 90.0), Stroke::solid(Color::BLACK, 1.0), Tag::None);
        dl.rect(20.0, 20.0, 50.0, 30.0, Some(Color::rgb(200, 0, 0)), None, Tag::None);
        dl.text(
            100.0,
            50.0,
            "α = 0.05",
            Font::new("Arial", 12.0),
            Color::BLACK,
            HAlign::Center,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
        let emf = to_emf(&dl);
        assert_eq!(u32::from_le_bytes(emf[0..4].try_into().unwrap()), EMR_HEADER);
        assert_eq!(&emf[40..44], &[0x20, 0x45, 0x4D, 0x46]);
        assert_eq!(u32::from_le_bytes(emf[48..52].try_into().unwrap()) as usize, emf.len());
        // Walk the records: sizes are multiples of 4 and the last one is EMR_EOF.
        let (mut pos, mut count, mut last) = (0usize, 0u32, 0u32);
        while pos < emf.len() {
            last = u32::from_le_bytes(emf[pos..pos + 4].try_into().unwrap());
            let size = u32::from_le_bytes(emf[pos + 4..pos + 8].try_into().unwrap()) as usize;
            assert!(size >= 8 && size.is_multiple_of(4));
            pos += size;
            count += 1;
        }
        assert_eq!(pos, emf.len());
        assert_eq!(last, EMR_EOF);
        assert_eq!(count, u32::from_le_bytes(emf[52..56].try_into().unwrap()));
    }
}
