//! Page layouts: several graphs, placeholders, snapshots, texts and drawings on a sheet of paper.

use crate::display::{DisplayList, Font, HAlign, Stroke, Tag, VAlign};
use crate::graph::{RenderOptions, draw_annotation, render_graph};
use variance_core::layout::LayoutItem;
use variance_core::style::{Color, LineDash};
use variance_core::{Project, SheetId};

/// Renders a layout sheet.
pub fn render_layout(project: &Project, id: SheetId, opts: RenderOptions) -> DisplayList {
    let Some(layout) = project.sheet(id).and_then(|s| s.as_layout()) else {
        return DisplayList::new(100.0, 100.0, Some(Color::WHITE));
    };
    let (w, h) = layout.dimensions();
    let mut dl = DisplayList::new(w, h, Some(layout.background));
    if !layout.title.is_empty() {
        dl.text(
            w / 2.0,
            24.0,
            layout.title.clone(),
            Font::new("Arial", 16.0).bold(),
            Color::BLACK,
            HAlign::Center,
            VAlign::Top,
            0.0,
            Tag::None,
        );
    }
    for (i, item) in layout.items.iter().enumerate() {
        render_layout_item(&mut dl, project, item, i, opts);
    }
    for (i, a) in layout.annotations.iter().enumerate() {
        draw_annotation(&mut dl, project, a, 0.0, 0.0, Tag::Annotation(i), "Arial");
    }
    dl
}

/// Renders one graph, snapshot, or placeholder frame onto `dl`.
fn render_layout_item(
    dl: &mut DisplayList,
    project: &Project,
    item: &LayoutItem,
    index: usize,
    opts: RenderOptions,
) {
    let tag = Tag::LayoutItem(index);
    // Invisible hit area for selection.
    dl.rect(item.x, item.y, item.w, item.h, Some(Color::TRANSPARENT), None, tag);
    if item.placeholder {
        render_placeholder(dl, item, tag);
    } else if let Some(png) = &item.snapshot {
        render_snapshot(dl, item, png, tag);
    } else {
        render_linked_graph(dl, project, item, opts, tag);
    }
    if item.border {
        dl.rect(item.x, item.y, item.w, item.h, None, Some(Stroke::solid(Color::BLACK, 0.75)), tag);
    }
}

/// Draws an empty dashed layout placeholder waiting for a graph assignment.
fn render_placeholder(dl: &mut DisplayList, item: &LayoutItem, tag: Tag) {
    let border = Stroke::dashed(Color::rgb(130, 145, 155), 1.0, LineDash::Dash);
    dl.rect(item.x, item.y, item.w, item.h, Some(Color::rgb(248, 250, 251)), Some(border), tag);
    let cx = item.x + item.w / 2.0;
    let cy = item.y + item.h / 2.0;
    dl.text(
        cx,
        cy - 6.0,
        "Graph placeholder",
        Font::new("Arial", 11.0).bold(),
        Color::rgb(90, 104, 114),
        HAlign::Center,
        VAlign::Middle,
        0.0,
        tag,
    );
    dl.text(
        cx,
        cy + 10.0,
        "Double-click to assign a graph",
        Font::new("Arial", 9.0),
        Color::rgb(120, 134, 144),
        HAlign::Center,
        VAlign::Middle,
        0.0,
        tag,
    );
}

/// Draws a detached frozen PNG snapshot with optional crop, scale, and free rotation.
fn render_snapshot(dl: &mut DisplayList, item: &LayoutItem, png: &[u8], tag: Tag) {
    let bytes = crate::picture::transformed_angle(png, item.crop, item.rotation)
        .unwrap_or_else(|| std::sync::Arc::new(png.to_vec()));
    let (iw, ih) = crate::picture::header(&bytes).map_or((item.w, item.h), |(pw, ph, _)| {
        (pw as f32 * 72.0 / 300.0, ph as f32 * 72.0 / 300.0)
    });
    let s = item.scale_pct.map_or_else(
        || (item.w / iw.max(1.0)).min(item.h / ih.max(1.0)),
        |p| (p / 100.0).clamp(0.05, 5.0),
    );
    let (dw, dh) = (iw * s, ih * s);
    let dx = item.x + (item.w - dw) / 2.0;
    let dy = item.y + (item.h - dh) / 2.0;
    dl.image(dx, dy, dw, dh, bytes, tag);
}

/// Draws a live linked graph with optional crop, explicit scale, and quarter-turn or free rotation.
fn render_linked_graph(
    dl: &mut DisplayList,
    project: &Project,
    item: &LayoutItem,
    opts: RenderOptions,
    tag: Tag,
) {
    let raw = render_graph(project, item.graph, opts);
    if raw.width <= 0.0 || raw.height <= 0.0 {
        return;
    }
    let g = raw.crop(item.crop);
    if item.is_quarter_turn() {
        let turns = item.quarter_turns();
        let (gw, gh) = if turns % 2 == 1 { (g.height, g.width) } else { (g.width, g.height) };
        let s = item
            .scale_pct
            .map_or_else(|| (item.w / gw).min(item.h / gh), |pct| (pct / 100.0).clamp(0.05, 5.0));
        let dx = item.x + (item.w - gw * s) / 2.0;
        let dy = item.y + (item.h - gh * s) / 2.0;
        dl.append_rotated(&g, dx, dy, s, turns, Some(tag));
    } else {
        let (sin, cos) = item.rotation.to_radians().sin_cos();
        let bw = g.width * cos.abs() + g.height * sin.abs();
        let bh = g.width * sin.abs() + g.height * cos.abs();
        let s = item.scale_pct.map_or_else(
            || (item.w / bw.max(1.0)).min(item.h / bh.max(1.0)),
            |pct| (pct / 100.0).clamp(0.05, 5.0),
        );
        dl.append_angle(
            &g,
            (item.x + item.w / 2.0, item.y + item.h / 2.0),
            s,
            item.rotation,
            Some(tag),
        );
    }
}
