//! The legend of a graph: one entry per data set or curve, beside or inside the plot.

use super::{Ctx, LegendEntry};
use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::kinds;
use crate::metrics::text_width;

/// Draws the legend entries from (`x`, `y`): a symbol, line or color patch and the label of each,
/// in a row at the bottom of the graph (`horizontal`) or in a column.
pub(super) fn draw_legend(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    entries: &[LegendEntry],
    x: f32,
    y: f32,
    horizontal: bool,
) {
    let fs = ctx.spec.legend.font_size;
    let font = ctx.styled(fs, &ctx.spec.legend.font);
    let text_color = ctx.spec.legend.font.color.unwrap_or(ctx.spec.foreground);
    let mut cx = x;
    let mut cy = y;
    let start = (x, y);
    let mut max_x = x;
    for e in entries {
        // Every item of the legend belongs to the legend object (dragged as a whole);
        // an entry still tells which data set it stands for.
        let tag = match e.tag {
            Tag::DataSet(i) => Tag::LegendEntry(i),
            _ => Tag::Legend,
        };
        let e = &LegendEntry { tag, ..e.clone() };
        let mid = cy + fs * 0.6;
        if e.line {
            let (lc, lw) = e.line_style.unwrap_or((e.color, 1.5));
            dl.line((cx, mid), (cx + 18.0, mid), Stroke::solid(lc, lw.clamp(0.5, 3.0)), e.tag);
        }
        match e.symbol {
            Some(s) => {
                let (bc, bw) = e.border.unwrap_or((e.color, 1.0));
                kinds::symbol_with(dl, s, cx + 9.0, mid, 6.0, e.color, e.filled, bc, bw, e.tag);
            }
            // A line without symbol (e.g. survival curves) is drawn alone; a filled box
            // stands for bars and slices.
            None if e.line => {}
            None => dl.rect(
                cx + 3.0,
                mid - fs * 0.4,
                12.0,
                fs * 0.8,
                Some(e.color),
                Some(Stroke::solid(e.color, 0.5)),
                e.tag,
            ),
        }
        dl.text(
            cx + 22.0,
            mid,
            e.label.clone(),
            font.clone(),
            text_color,
            HAlign::Left,
            VAlign::Middle,
            0.0,
            e.tag,
        );
        let w = 22.0 + text_width(&e.label, &font) + 12.0;
        max_x = max_x.max(cx + w);
        if horizontal {
            cx += w;
        } else {
            cy += fs * 1.5;
        }
    }
    if ctx.spec.legend.border {
        let h = if horizontal { fs * 1.4 } else { cy - start.1 };
        dl.rect(
            start.0 - 4.0,
            start.1 - 3.0,
            max_x - start.0 + 4.0,
            h + 4.0,
            None,
            Some(Stroke::solid(ctx.spec.foreground, 0.5)),
            Tag::Legend,
        );
    }
}
