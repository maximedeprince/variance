//! Pure-Rust vector decoders for Windows Enhanced Metafiles (EMF) and Windows Metafiles
//! (WMF), translating GDI drawing records into a [`DisplayList`] (and SVG for lossless
//! vector embedding on graphs and layouts).

use crate::display::{DisplayList, Font, HAlign, Prim, Stroke, Tag, VAlign};
use std::collections::HashMap;
use variance_core::style::Color;

/// Converts a GDI `COLORREF` (`0x00BBGGRR`) to a [`Color`].
fn color_from_ref(c: u32) -> Color {
    Color::rgb((c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8)
}

/// Reads a little-endian `u16` at `off`.
fn u16_le(b: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}

/// Reads a little-endian `i16` at `off`.
fn i16_le(b: &[u8], off: usize) -> Option<i16> {
    Some(i16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}

/// Reads a little-endian `u32` at `off`.
fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

/// Reads a little-endian `i32` at `off`.
fn i32_le(b: &[u8], off: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

/// A GDI object stored in the metafile handle table.
#[derive(Clone)]
enum GdiObj {
    /// Pen (`None` = null pen).
    Pen(Option<Stroke>),
    /// Solid brush (`None` = null brush).
    Brush(Option<Color>),
    /// Font with its escapement rotation angle in degrees.
    Font { font: Font, angle: f32 },
}

/// Shared GDI playback state translating logical coordinates into page points.
struct GdiState {
    dl: DisplayList,
    /// Logical window origin `(wx, wy)` and extent `(wex, wey)`.
    win_org: (f32, f32),
    win_ext: (f32, f32),
    /// Scale from logical units to points `(sx, sy)`.
    scale: (f32, f32),
    /// Current pen, brush, font, text color, and cursor position.
    pen: Option<Stroke>,
    brush: Option<Color>,
    font: Font,
    font_angle: f32,
    text_color: Color,
    cursor: (f32, f32),
    objects: HashMap<u32, GdiObj>,
}

impl GdiState {
    /// Creates a new playback context for a picture of `(width, height)` points.
    fn new(width: f32, height: f32, scale: (f32, f32)) -> Self {
        Self {
            dl: DisplayList::new(width.max(1.0), height.max(1.0), None),
            win_org: (0.0, 0.0),
            win_ext: (width / scale.0.max(1e-6), height / scale.1.max(1e-6)),
            scale,
            pen: Some(Stroke::solid(Color::BLACK, 1.0)),
            brush: None,
            font: Font::new("Arial", 10.0),
            font_angle: 0.0,
            text_color: Color::BLACK,
            cursor: (0.0, 0.0),
            objects: HashMap::new(),
        }
    }

    /// Maps a logical coordinate `(x, y)` to page points.
    fn pt(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.win_org.0) * self.scale.0, (y - self.win_org.1) * self.scale.1)
    }

    /// Maps a logical length to points.
    fn len(&self, v: f32) -> f32 {
        (v * self.scale.0.abs()).max(0.0)
    }

    /// Updates the uniform logical-to-point scaling when `SetWindowExt` is seen.
    fn set_window_ext(&mut self, wex: f32, wey: f32) {
        if wex.abs() > 1e-6 && wey.abs() > 1e-6 {
            self.win_ext = (wex, wey);
            self.scale = (self.dl.width / wex, self.dl.height / wey);
        }
    }

    /// Selects a GDI object handle (including stock objects).
    fn select_object(&mut self, handle: u32) {
        match handle {
            0x8000_0000 => self.brush = Some(Color::WHITE),
            0x8000_0001 => self.brush = Some(Color::rgb(192, 192, 192)),
            0x8000_0002 => self.brush = Some(Color::rgb(128, 128, 128)),
            0x8000_0003 => self.brush = Some(Color::rgb(64, 64, 64)),
            0x8000_0004 => self.brush = Some(Color::BLACK),
            0x8000_0005 => self.brush = None, // NULL_BRUSH
            0x8000_0006 => self.pen = Some(Stroke::solid(Color::WHITE, 1.0)),
            0x8000_0007 => self.pen = Some(Stroke::solid(Color::BLACK, 1.0)),
            0x8000_0008 => self.pen = None, // NULL_PEN
            _ => {
                if let Some(obj) = self.objects.get(&handle).cloned() {
                    match obj {
                        GdiObj::Pen(p) => self.pen = p,
                        GdiObj::Brush(b) => self.brush = b,
                        GdiObj::Font { font, angle } => {
                            self.font = font;
                            self.font_angle = angle;
                        }
                    }
                }
            }
        }
    }

    /// Emits a rectangle in logical coordinates.
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        if self.brush.is_none() && self.pen.is_none() {
            return;
        }
        let (ax, ay) = self.pt(x0, y0);
        let (bx, by) = self.pt(x1, y1);
        self.dl.rect(
            ax.min(bx),
            ay.min(by),
            (bx - ax).abs(),
            (by - ay).abs(),
            self.brush,
            self.pen.clone(),
            Tag::None,
        );
    }

    /// Emits a circle or polygon-approximated ellipse in logical coordinates.
    fn ellipse(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        if self.brush.is_none() && self.pen.is_none() {
            return;
        }
        let (ax, ay) = self.pt(x0, y0);
        let (bx, by) = self.pt(x1, y1);
        let (cx, cy) = ((ax + bx) * 0.5, (ay + by) * 0.5);
        let (rx, ry) = ((bx - ax).abs() * 0.5, (by - ay).abs() * 0.5);
        if (rx - ry).abs() <= 0.25 {
            self.dl.push(
                Prim::Circle { cx, cy, r: rx, fill: self.brush, stroke: self.pen.clone() },
                Tag::None,
            );
        } else {
            let pts = (0..36)
                .map(|k| {
                    let a = std::f32::consts::TAU * k as f32 / 36.0;
                    (cx + rx * a.cos(), cy + ry * a.sin())
                })
                .collect();
            self.dl.push(
                Prim::Polygon { points: pts, fill: self.brush, stroke: self.pen.clone() },
                Tag::None,
            );
        }
    }

    /// Emits an open polyline.
    fn polyline(&mut self, pts: Vec<(f32, f32)>) {
        if let Some(st) = self.pen.clone() {
            self.dl.polyline(pts, st, Tag::None);
        }
    }

    /// Emits a closed polygon.
    fn polygon(&mut self, pts: Vec<(f32, f32)>) {
        if pts.len() >= 3 && (self.brush.is_some() || self.pen.is_some()) {
            self.dl.push(
                Prim::Polygon { points: pts, fill: self.brush, stroke: self.pen.clone() },
                Tag::None,
            );
        }
    }

    /// Emits a text primitive at logical `(x, y)` on the baseline.
    fn text(&mut self, x: f32, y: f32, content: String) {
        if content.is_empty() {
            return;
        }
        let (px, py) = self.pt(x, y);
        self.dl.text(
            px,
            py,
            content,
            self.font.clone(),
            self.text_color,
            HAlign::Left,
            VAlign::Baseline,
            self.font_angle,
            Tag::None,
        );
    }
}

/// Converts a standard GDI pen style (`PS_DASH`, `PS_DOT`, …) into a dash pattern in points.
fn gdi_dash(style: u32, width: f32) -> Vec<f32> {
    let w = width.max(1.0);
    match style & 0x0F {
        1 => vec![4.0 * w, 2.0 * w],                   // PS_DASH
        2 => vec![w, 2.0 * w],                         // PS_DOT
        3 => vec![4.0 * w, 2.0 * w, w, 2.0 * w],       // PS_DASHDOT
        4 => vec![4.0 * w, 2.0 * w, w, w, w, 2.0 * w], // PS_DASHDOTDOT
        _ => Vec::new(),
    }
}

/// Decodes a 24-bit uncompressed Windows DIB (`BITMAPINFOHEADER` + BGR rows) into PNG bytes.
fn decode_dib_to_png(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < 40 || u32_le(dib, 0)? < 40 {
        return None;
    }
    let hdr = u32_le(dib, 0)? as usize;
    let w = i32_le(dib, 4)?;
    let h_signed = i32_le(dib, 8)?;
    let bpp = u16_le(dib, 14)?;
    let compression = u32_le(dib, 16)?;
    if w <= 0 || h_signed == 0 || compression != 0 || (bpp != 24 && bpp != 32) {
        return None;
    }
    let (w, h) = (w as usize, h_signed.unsigned_abs() as usize);
    let bottom_up = h_signed > 0;
    let bpp_bytes = usize::from(bpp / 8);
    let stride = (w * bpp_bytes).div_ceil(4) * 4;
    let bits = dib.get(hdr..hdr.checked_add(stride.checked_mul(h)?)?)?;
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let src_y = if bottom_up { h - 1 - y } else { y };
        let row = &bits[src_y * stride..src_y * stride + w * bpp_bytes];
        for x in 0..w {
            let p = x * bpp_bytes;
            let a = if bpp == 32 { row[p + 3] } else { 255 };
            rgba.extend_from_slice(&[row[p + 2], row[p + 1], row[p], a]);
        }
    }
    crate::picture::encode_png_rgba(w as u32, h as u32, &rgba)
}

// ------------------------------------------------------------------ EMF decoder

/// Returns whether `data` starts with a valid Enhanced Metafile (`EMR_HEADER` + `" EMF"`).
pub fn is_emf(data: &[u8]) -> bool {
    data.len() >= 88 && u32_le(data, 0) == Some(1) && data.get(40..44) == Some(b" EMF")
}

/// Decodes an Enhanced Metafile (EMF) into a vector [`DisplayList`].
pub fn decode_emf(data: &[u8]) -> Option<DisplayList> {
    if !is_emf(data) {
        return None;
    }
    let hdr_size = u32_le(data, 4)? as usize;
    if hdr_size < 88 || hdr_size > data.len() {
        return None;
    }
    // Frame dimensions are stored in 0.01 mm units; convert to points (1 pt = 25.4 / 72 mm).
    let (fl, ft, fr, fb) =
        (i32_le(data, 24)?, i32_le(data, 28)?, i32_le(data, 32)?, i32_le(data, 36)?);
    let (bl, bt, br, bb) =
        (i32_le(data, 8)?, i32_le(data, 12)?, i32_le(data, 16)?, i32_le(data, 20)?);
    let width_pt =
        if fr > fl { (fr - fl) as f32 * 72.0 / 2540.0 } else { (br - bl).max(1) as f32 * 0.75 };
    let height_pt =
        if fb > ft { (fb - ft) as f32 * 72.0 / 2540.0 } else { (bb - bt).max(1) as f32 * 0.75 };
    let mut st = GdiState::new(width_pt, height_pt, (0.05, 0.05));
    let mut pos = hdr_size;
    while pos + 8 <= data.len() {
        let ty = u32_le(data, pos)?;
        let size = u32_le(data, pos + 4)? as usize;
        if size < 8 || pos + size > data.len() {
            break;
        }
        let rec = &data[pos..pos + size];
        if ty == 14 {
            break; // EMR_EOF
        }
        apply_emf_record(&mut st, ty, rec);
        pos += size;
    }
    (!st.dl.items.is_empty()).then_some(st.dl)
}

/// Applies one EMF record (`rec` includes the 8-byte `(type, size)` header).
fn apply_emf_record(st: &mut GdiState, ty: u32, rec: &[u8]) {
    let p = &rec[8..];
    match ty {
        9 => {
            // EMR_SETWINDOWEXTEX
            if let (Some(cx), Some(cy)) = (i32_le(p, 0), i32_le(p, 4)) {
                st.set_window_ext(cx as f32, cy as f32);
            }
        }
        10 => {
            // EMR_SETWINDOWORGEX
            if let (Some(x), Some(y)) = (i32_le(p, 0), i32_le(p, 4)) {
                st.win_org = (x as f32, y as f32);
            }
        }
        24 => {
            // EMR_SETTEXTCOLOR
            if let Some(c) = u32_le(p, 0) {
                st.text_color = color_from_ref(c);
            }
        }
        27 => {
            // EMR_MOVETOEX
            if let (Some(x), Some(y)) = (i32_le(p, 0), i32_le(p, 4)) {
                st.cursor = st.pt(x as f32, y as f32);
            }
        }
        54 => {
            // EMR_LINETO
            if let (Some(x), Some(y)) = (i32_le(p, 0), i32_le(p, 4)) {
                let next = st.pt(x as f32, y as f32);
                st.polyline(vec![st.cursor, next]);
                st.cursor = next;
            }
        }
        3 | 4 => emf_poly32(st, p, ty == 3),
        86 | 87 => emf_poly16(st, p, ty == 86),
        37 => {
            if let Some(h) = u32_le(p, 0) {
                st.select_object(h);
            }
        }
        38 => emf_create_pen(st, p),
        39 => emf_create_brush(st, p),
        40 => {
            if let Some(h) = u32_le(p, 0) {
                st.objects.remove(&h);
            }
        }
        42 | 43 => {
            if let (Some(l), Some(t), Some(r), Some(b)) =
                (i32_le(p, 0), i32_le(p, 4), i32_le(p, 8), i32_le(p, 12))
            {
                if ty == 42 {
                    st.ellipse(l as f32, t as f32, r as f32, b as f32);
                } else {
                    st.rect(l as f32, t as f32, r as f32, b as f32);
                }
            }
        }
        81 => emf_stretch_dib(st, rec),
        82 => emf_create_font(st, p),
        84 => emf_text_out_w(st, rec),
        95 => emf_ext_create_pen(st, p),
        _ => {}
    }
}

/// Reads a 32-bit `EMR_POLYGON` or `EMR_POLYLINE`.
fn emf_poly32(st: &mut GdiState, p: &[u8], closed: bool) {
    let Some(n) = u32_le(p, 16).map(|v| v as usize) else { return };
    if p.len() < 20 + n.saturating_mul(8) {
        return;
    }
    let pts: Vec<(f32, f32)> = (0..n)
        .filter_map(|i| Some(st.pt(i32_le(p, 20 + i * 8)? as f32, i32_le(p, 24 + i * 8)? as f32)))
        .collect();
    if closed { st.polygon(pts) } else { st.polyline(pts) }
}

/// Reads a 16-bit `EMR_POLYGON16` or `EMR_POLYLINE16`.
fn emf_poly16(st: &mut GdiState, p: &[u8], closed: bool) {
    let Some(n) = u32_le(p, 16).map(|v| v as usize) else { return };
    if p.len() < 20 + n.saturating_mul(4) {
        return;
    }
    let pts: Vec<(f32, f32)> = (0..n)
        .filter_map(|i| Some(st.pt(i16_le(p, 20 + i * 4)? as f32, i16_le(p, 22 + i * 4)? as f32)))
        .collect();
    if closed { st.polygon(pts) } else { st.polyline(pts) }
}

/// Handles `EMR_CREATEPEN`.
fn emf_create_pen(st: &mut GdiState, p: &[u8]) {
    let (Some(h), Some(style), Some(w), Some(c)) =
        (u32_le(p, 0), u32_le(p, 4), i32_le(p, 8), u32_le(p, 16))
    else {
        return;
    };
    let pen = if (style & 0x0F) == 5 {
        None
    } else {
        let width = st.len(w.max(1) as f32).max(0.5);
        Some(Stroke { color: color_from_ref(c), width, dash: gdi_dash(style, width) })
    };
    st.objects.insert(h, GdiObj::Pen(pen));
}

/// Handles `EMR_EXTCREATEPEN`.
fn emf_ext_create_pen(st: &mut GdiState, p: &[u8]) {
    let (Some(h), Some(style), Some(w), Some(c), Some(n_dash)) =
        (u32_le(p, 0), u32_le(p, 20), u32_le(p, 24), u32_le(p, 32), u32_le(p, 40))
    else {
        return;
    };
    let pen = if (style & 0x0F) == 5 {
        None
    } else {
        let width = st.len(w.max(1) as f32).max(0.5);
        let dash = if (style & 0x0F) == 7 && n_dash > 0 {
            (0..n_dash.min(32) as usize)
                .filter_map(|i| Some(st.len(u32_le(p, 44 + i * 4)? as f32)))
                .collect()
        } else {
            gdi_dash(style, width)
        };
        Some(Stroke { color: color_from_ref(c), width, dash })
    };
    st.objects.insert(h, GdiObj::Pen(pen));
}

/// Handles `EMR_CREATEBRUSHINDIRECT`.
fn emf_create_brush(st: &mut GdiState, p: &[u8]) {
    let (Some(h), Some(style), Some(c)) = (u32_le(p, 0), u32_le(p, 4), u32_le(p, 8)) else {
        return;
    };
    let brush = if style == 1 { None } else { Some(color_from_ref(c)) };
    st.objects.insert(h, GdiObj::Brush(brush));
}

/// Handles `EMR_EXTCREATEFONTINDIRECTW`.
fn emf_create_font(st: &mut GdiState, p: &[u8]) {
    let (Some(h), Some(height), Some(esc), Some(weight)) =
        (u32_le(p, 0), i32_le(p, 4), i32_le(p, 12), i32_le(p, 20))
    else {
        return;
    };
    let italic = p.get(24).copied().unwrap_or(0) != 0;
    let mut units = Vec::with_capacity(32);
    for i in 0..32 {
        let Some(u) = u16_le(p, 32 + i * 2) else { break };
        if u == 0 {
            break;
        }
        units.push(u);
    }
    let family = String::from_utf16_lossy(&units);
    let family = if family.trim().is_empty() { "Arial".to_string() } else { family };
    let size = st.len(height.unsigned_abs() as f32).max(4.0);
    st.objects.insert(
        h,
        GdiObj::Font {
            font: Font { family, size, bold: weight >= 600, italic },
            angle: esc as f32 / 10.0,
        },
    );
}

/// Handles `EMR_EXTTEXTOUTW`.
fn emf_text_out_w(st: &mut GdiState, rec: &[u8]) {
    let (Some(rx), Some(ry), Some(n), Some(off)) =
        (i32_le(rec, 36), i32_le(rec, 40), u32_le(rec, 44), u32_le(rec, 48))
    else {
        return;
    };
    let (n, off) = (n as usize, off as usize);
    if off + n.saturating_mul(2) > rec.len() {
        return;
    }
    let units: Vec<u16> = (0..n).filter_map(|i| u16_le(rec, off + i * 2)).collect();
    st.text(rx as f32, ry as f32, String::from_utf16_lossy(&units));
}

/// Handles `EMR_STRETCHDIBITS` (24/32-bit uncompressed DIBs).
fn emf_stretch_dib(st: &mut GdiState, rec: &[u8]) {
    let (
        Some(xd),
        Some(yd),
        Some(off_bmi),
        Some(cb_bmi),
        Some(off_bits),
        Some(cb_bits),
        Some(wd),
        Some(hd),
    ) = (
        i32_le(rec, 24),
        i32_le(rec, 28),
        u32_le(rec, 48),
        u32_le(rec, 52),
        u32_le(rec, 56),
        u32_le(rec, 60),
        i32_le(rec, 72),
        i32_le(rec, 76),
    )
    else {
        return;
    };
    let Some(bmi) = rec.get(off_bmi as usize..off_bmi as usize + cb_bmi as usize) else { return };
    let Some(bits) = rec.get(off_bits as usize..off_bits as usize + cb_bits as usize) else {
        return;
    };
    let mut dib = Vec::with_capacity(bmi.len() + bits.len());
    dib.extend_from_slice(bmi);
    dib.extend_from_slice(bits);
    if let Some(png) = decode_dib_to_png(&dib) {
        let (x, y) = st.pt(xd as f32, yd as f32);
        let (w, h) = (st.len(wd as f32), st.len(hd as f32));
        st.dl.image(x, y, w, h, std::sync::Arc::new(png), Tag::None);
    }
}

// ------------------------------------------------------------------ WMF decoder

/// Returns whether `data` starts with a placeable or standard Windows Metafile header.
pub fn is_wmf(data: &[u8]) -> bool {
    if data.len() >= 40 && u32_le(data, 0) == Some(0x9AC6_CDD7) {
        return true;
    }
    data.len() >= 18
        && matches!(u16_le(data, 0), Some(1 | 2))
        && u16_le(data, 2) == Some(9)
        && matches!(u16_le(data, 4), Some(0x0100 | 0x0300))
}

/// Decodes a Windows Metafile (WMF) into a vector [`DisplayList`].
pub fn decode_wmf(data: &[u8]) -> Option<DisplayList> {
    if !is_wmf(data) {
        return None;
    }
    let (mut pos, mut width, mut height, mut scale) = (0usize, 300.0f32, 200.0f32, 1.0 / 20.0);
    if u32_le(data, 0) == Some(0x9AC6_CDD7) {
        let (l, t, r, b) =
            (i16_le(data, 6)?, i16_le(data, 8)?, i16_le(data, 10)?, i16_le(data, 12)?);
        let inch = u16_le(data, 14)?.max(1);
        scale = 72.0 / f32::from(inch);
        width = ((r - l) as f32).abs() * scale;
        height = ((b - t) as f32).abs() * scale;
        pos = 22;
    }
    if pos + 18 > data.len() {
        return None;
    }
    pos += 18; // standard 9-word metafile header
    let mut st = GdiState::new(width, height, (scale, scale));
    let mut slots: Vec<bool> = Vec::new();
    while pos + 6 <= data.len() {
        let words = u32_le(data, pos)? as usize;
        let func = u16_le(data, pos + 4)?;
        let bytes = words.saturating_mul(2);
        if words < 3 || pos + bytes > data.len() {
            break;
        }
        if func == 0 {
            break; // META_EOF
        }
        apply_wmf_record(&mut st, &mut slots, func, &data[pos + 6..pos + bytes]);
        pos += bytes;
    }
    (!st.dl.items.is_empty()).then_some(st.dl)
}

/// Allocates the lowest free WMF object slot.
fn alloc_wmf_slot(slots: &mut Vec<bool>) -> u32 {
    if let Some(i) = slots.iter().position(|u| !u) {
        slots[i] = true;
        i as u32
    } else {
        slots.push(true);
        (slots.len() - 1) as u32
    }
}

/// Applies one WMF record (`p` is the parameter payload after `(size, function)`).
fn apply_wmf_record(st: &mut GdiState, slots: &mut Vec<bool>, func: u16, p: &[u8]) {
    match func {
        0x020B => {
            if let (Some(y), Some(x)) = (i16_le(p, 0), i16_le(p, 2)) {
                st.win_org = (f32::from(x), f32::from(y));
            }
        }
        0x020C => {
            if let (Some(cy), Some(cx)) = (i16_le(p, 0), i16_le(p, 2)) {
                st.set_window_ext(f32::from(cx), f32::from(cy));
            }
        }
        0x0209 => {
            if let Some(c) = u32_le(p, 0) {
                st.text_color = color_from_ref(c);
            }
        }
        0x0214 => {
            if let (Some(y), Some(x)) = (i16_le(p, 0), i16_le(p, 2)) {
                st.cursor = st.pt(f32::from(x), f32::from(y));
            }
        }
        0x0213 => {
            if let (Some(y), Some(x)) = (i16_le(p, 0), i16_le(p, 2)) {
                let next = st.pt(f32::from(x), f32::from(y));
                st.polyline(vec![st.cursor, next]);
                st.cursor = next;
            }
        }
        0x012D => {
            if let Some(h) = u16_le(p, 0) {
                st.select_object(u32::from(h));
            }
        }
        0x01F0 => {
            if let Some(h) = u16_le(p, 0) {
                if let Some(s) = slots.get_mut(usize::from(h)) {
                    *s = false;
                }
                st.objects.remove(&u32::from(h));
            }
        }
        0x02FA => wmf_create_pen(st, slots, p),
        0x02FC => wmf_create_brush(st, slots, p),
        0x02FB => wmf_create_font(st, slots, p),
        0x0324 | 0x0325 => wmf_poly(st, p, func == 0x0324),
        0x0418 | 0x041B => {
            if let (Some(b), Some(r), Some(t), Some(l)) =
                (i16_le(p, 0), i16_le(p, 2), i16_le(p, 4), i16_le(p, 6))
            {
                if func == 0x0418 {
                    st.ellipse(f32::from(l), f32::from(t), f32::from(r), f32::from(b));
                } else {
                    st.rect(f32::from(l), f32::from(t), f32::from(r), f32::from(b));
                }
            }
        }
        0x0A32 => wmf_ext_text_out(st, p),
        0x0521 => wmf_text_out(st, p),
        0x0F43 => wmf_stretch_dib(st, p),
        _ => {}
    }
}

/// Handles `META_CREATEPENINDIRECT`.
fn wmf_create_pen(st: &mut GdiState, slots: &mut Vec<bool>, p: &[u8]) {
    let (Some(style), Some(w), Some(c)) = (u16_le(p, 0), i16_le(p, 2), u32_le(p, 6)) else {
        return;
    };
    let pen = if (style & 0x0F) == 5 {
        None
    } else {
        let width = st.len(f32::from(w.max(1))).max(0.5);
        Some(Stroke { color: color_from_ref(c), width, dash: gdi_dash(u32::from(style), width) })
    };
    let h = alloc_wmf_slot(slots);
    st.objects.insert(h, GdiObj::Pen(pen));
}

/// Handles `META_CREATEBRUSHINDIRECT`.
fn wmf_create_brush(st: &mut GdiState, slots: &mut Vec<bool>, p: &[u8]) {
    let (Some(style), Some(c)) = (u16_le(p, 0), u32_le(p, 2)) else { return };
    let brush = if style == 1 { None } else { Some(color_from_ref(c)) };
    let h = alloc_wmf_slot(slots);
    st.objects.insert(h, GdiObj::Brush(brush));
}

/// Handles `META_CREATEFONTINDIRECT`.
fn wmf_create_font(st: &mut GdiState, slots: &mut Vec<bool>, p: &[u8]) {
    let (Some(height), Some(esc), Some(weight)) = (i16_le(p, 0), i16_le(p, 4), i16_le(p, 8)) else {
        return;
    };
    let italic = p.get(10).copied().unwrap_or(0) != 0;
    let face_bytes = p.get(18..).unwrap_or(&[]);
    let end = face_bytes.iter().position(|&b| b == 0).unwrap_or(face_bytes.len());
    let family = String::from_utf8_lossy(&face_bytes[..end]).into_owned();
    let family = if family.trim().is_empty() { "Arial".to_string() } else { family };
    let size = st.len(f32::from(height.unsigned_abs())).max(4.0);
    let h = alloc_wmf_slot(slots);
    st.objects.insert(
        h,
        GdiObj::Font {
            font: Font { family, size, bold: weight >= 600, italic },
            angle: f32::from(esc) / 10.0,
        },
    );
}

/// Handles `META_POLYGON` and `META_POLYLINE`.
fn wmf_poly(st: &mut GdiState, p: &[u8], closed: bool) {
    let Some(n) = u16_le(p, 0).map(usize::from) else { return };
    if p.len() < 2 + n.saturating_mul(4) {
        return;
    }
    let pts: Vec<(f32, f32)> = (0..n)
        .filter_map(|i| {
            Some(st.pt(f32::from(i16_le(p, 2 + i * 4)?), f32::from(i16_le(p, 4 + i * 4)?)))
        })
        .collect();
    if closed { st.polygon(pts) } else { st.polyline(pts) }
}

/// Decodes Windows-1252 or Symbol-encoded bytes into UTF-8 text.
fn decode_wmf_text(bytes: &[u8], family: &str) -> String {
    if family.eq_ignore_ascii_case("Symbol") {
        bytes
            .iter()
            .map(|&b| {
                // Reverse-map Symbol codes back to Greek/math Unicode characters when known.
                match b {
                    0x61 => 'α',
                    0x62 => 'β',
                    0x67 => 'γ',
                    0x64 => 'δ',
                    0x65 => 'ε',
                    0x6D => 'μ',
                    0x70 => 'π',
                    0x73 => 'σ',
                    0x44 => 'Δ',
                    0x53 => 'Σ',
                    0x57 => 'Ω',
                    0xA3 => '≤',
                    0xB3 => '≥',
                    0xB9 => '≠',
                    0xBB => '≈',
                    0xA5 => '∞',
                    0xD6 => '√',
                    _ => char::from(b),
                }
            })
            .collect()
    } else {
        bytes
            .iter()
            .map(|&b| match b {
                0x80 => '€',
                0x85 => '…',
                0x95 => '•',
                0x96 => '–',
                0x97 => '—',
                _ => char::from(b),
            })
            .collect()
    }
}

/// Handles `META_EXTTEXTOUT`.
fn wmf_ext_text_out(st: &mut GdiState, p: &[u8]) {
    let (Some(y), Some(x), Some(len), Some(opts)) =
        (i16_le(p, 0), i16_le(p, 2), u16_le(p, 4), u16_le(p, 6))
    else {
        return;
    };
    let off = if (opts & 0x0006) != 0 { 16 } else { 8 };
    let Some(bytes) = p.get(off..off + usize::from(len)) else { return };
    let text = decode_wmf_text(bytes, &st.font.family);
    st.text(f32::from(x), f32::from(y), text);
}

/// Handles `META_TEXTOUT`.
fn wmf_text_out(st: &mut GdiState, p: &[u8]) {
    let Some(len) = u16_le(p, 0).map(usize::from) else { return };
    let padded = len + (len % 2);
    let (Some(bytes), Some(y), Some(x)) =
        (p.get(2..2 + len), i16_le(p, 2 + padded), i16_le(p, 4 + padded))
    else {
        return;
    };
    let text = decode_wmf_text(bytes, &st.font.family);
    st.text(f32::from(x), f32::from(y), text);
}

/// Handles `META_STRETCHDIB`.
fn wmf_stretch_dib(st: &mut GdiState, p: &[u8]) {
    let (Some(hd), Some(wd), Some(yd), Some(xd)) =
        (i16_le(p, 14), i16_le(p, 16), i16_le(p, 18), i16_le(p, 20))
    else {
        return;
    };
    let Some(dib) = p.get(22..) else { return };
    if let Some(png) = decode_dib_to_png(dib) {
        let (x, y) = st.pt(f32::from(xd), f32::from(yd));
        let (w, h) = (st.len(f32::from(wd)), st.len(f32::from(hd)));
        st.dl.image(x, y, w, h, std::sync::Arc::new(png), Tag::None);
    }
}

/// Decodes an EMF or WMF metafile into UTF-8 SVG bytes for lossless vector embedding.
pub fn to_svg_bytes(data: &[u8]) -> Option<Vec<u8>> {
    let dl = if is_emf(data) {
        decode_emf(data)?
    } else if is_wmf(data) {
        decode_wmf(data)?
    } else {
        return None;
    };
    Some(crate::svg::to_svg(&dl).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_dl() -> DisplayList {
        let mut dl = DisplayList::new(160.0, 100.0, Some(Color::WHITE));
        dl.rect(
            10.0,
            10.0,
            60.0,
            40.0,
            Some(Color::rgb(220, 235, 250)),
            Some(Stroke::solid(Color::rgb(30, 80, 150), 1.5)),
            Tag::None,
        );
        dl.polyline(
            vec![(10.0, 80.0), (80.0, 60.0), (150.0, 90.0)],
            Stroke::solid(Color::BLACK, 1.0),
            Tag::None,
        );
        dl.push(
            Prim::Circle {
                cx: 120.0,
                cy: 35.0,
                r: 14.0,
                fill: Some(Color::rgb(200, 50, 50)),
                stroke: None,
            },
            Tag::None,
        );
        dl.text(
            20.0,
            30.0,
            "Vector OK",
            Font::new("Arial", 10.0).bold(),
            Color::BLACK,
            HAlign::Left,
            VAlign::Baseline,
            0.0,
            Tag::None,
        );
        dl
    }

    #[test]
    fn emf_and_wmf_round_trip_to_vector_svg() {
        let dl = sample_dl();

        let emf = crate::emf::to_emf(&dl);
        assert!(is_emf(&emf));
        let decoded_emf = decode_emf(&emf).expect("EMF decodes");
        assert!((decoded_emf.width - 160.0).abs() < 1.5);
        assert!((decoded_emf.height - 100.0).abs() < 1.5);
        let emf_svg = String::from_utf8(to_svg_bytes(&emf).expect("EMF to SVG")).unwrap();
        assert!(emf_svg.contains("<svg") && emf_svg.contains("Vector OK"));

        let wmf = crate::wmf::to_wmf(&dl);
        assert!(is_wmf(&wmf));
        let decoded_wmf = decode_wmf(&wmf).expect("WMF decodes");
        assert!((decoded_wmf.width - 160.0).abs() < 1.5);
        assert!((decoded_wmf.height - 100.0).abs() < 1.5);
        let wmf_svg = String::from_utf8(to_svg_bytes(&wmf).expect("WMF to SVG")).unwrap();
        assert!(wmf_svg.contains("<svg") && wmf_svg.contains("Vector OK"));
    }
}
