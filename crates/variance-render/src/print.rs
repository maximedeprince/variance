//! Paginated rendering of any sheet, for printing and multi-page PDF documents: graphs are
//! scaled to fit an A4 page, layouts keep their own page, data tables, results and info
//! sheets become paginated tables with a header and page numbers.

use crate::display::{DisplayList, Font, HAlign, Stroke, Tag, VAlign};
use crate::graph::{RenderOptions, embedded_cells, render_graph};
use crate::metrics::text_width;
use crate::page::render_layout;
use variance_core::graph::TableSource;
use variance_core::style::Color;
use variance_core::{Project, SheetContent, SheetId};

/// A4 portrait, in points.
pub const A4: (f32, f32) = (595.0, 842.0);
/// Margin of the printed pages, in points.
const MARGIN: f32 = 40.0;
/// Font of the printed tables.
const FONT: &str = "Arial";

/// A new A4 page headed by `title`; returns it with the height where its content starts.
fn new_page(title: &str, landscape: bool) -> (DisplayList, f32) {
    let (w, h) = if landscape { (A4.1, A4.0) } else { A4 };
    let mut dl = DisplayList::new(w, h, Some(Color::WHITE));
    dl.text(
        MARGIN,
        MARGIN - 18.0,
        title,
        Font::new(FONT, 11.0).bold(),
        Color::BLACK,
        HAlign::Left,
        VAlign::Top,
        0.0,
        Tag::None,
    );
    dl.line(
        (MARGIN, MARGIN),
        (w - MARGIN, MARGIN),
        Stroke::solid(Color::rgb(160, 160, 160), 0.5),
        Tag::None,
    );
    (dl, MARGIN + 10.0)
}

/// Writes "page n of N" at the bottom of each page.
fn number_pages(pages: &mut [DisplayList]) {
    let n = pages.len();
    for (i, p) in pages.iter_mut().enumerate() {
        let (w, h) = (p.width, p.height);
        p.text(
            w / 2.0,
            h - MARGIN / 2.0,
            format!("Page {} of {n}", i + 1),
            Font::new(FONT, 8.0),
            Color::rgb(110, 110, 110),
            HAlign::Center,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
    }
}
/// Widths of the columns of `rows` written at `size` points: the widest cell, at most 260
/// points, plus a margin.
fn column_widths(rows: &[Vec<String>], ncols: usize, size: f32) -> Vec<f32> {
    let f = Font::new(FONT, size);
    (0..ncols)
        .map(|c| {
            rows.iter()
                .map(|r| r.get(c).map_or(0.0, |t| text_width(t, &f)))
                .fold(0.0, f32::max)
                .min(260.0)
                + size
        })
        .collect()
}

/// One row of a table, `rh` points high from `y`, in columns `w` wide: numbers are aligned
/// right, other cells left; `bold` for the header.
fn draw_table_row(
    dl: &mut DisplayList,
    (y, rh): (f32, f32),
    row: &[String],
    (w, size, bold): (&[f32], f32, bool),
) {
    let f = if bold { Font::new(FONT, size).bold() } else { Font::new(FONT, size) };
    let mut x = MARGIN;
    for (c, text) in row.iter().enumerate() {
        let cw = w.get(c).copied().unwrap_or(40.0);
        let numeric = !bold && c > 0 && variance_core::table::parse_number(text).is_some();
        let (tx, ha) = if numeric {
            (x + cw - size * 0.5, HAlign::Right)
        } else {
            (x + size * 0.5, HAlign::Left)
        };
        dl.text(
            tx,
            y + rh / 2.0,
            text.clone(),
            f.clone(),
            Color::BLACK,
            ha,
            VAlign::Middle,
            0.0,
            Tag::None,
        );
        x += cw;
    }
}

/// Lays out rows of text cells (first row = header, repeated on every page).
fn table_pages(title: &str, sections: &[(String, Vec<Vec<String>>)]) -> Vec<DisplayList> {
    let mut pages = Vec::new();
    let (mut page, mut y) = new_page(title, false);
    for (heading, rows) in sections {
        if rows.is_empty() {
            continue;
        }
        let ncols = rows.iter().map(Vec::len).max().unwrap_or(0);
        // Font size so that the table fits the page width (landscape for wide tables).
        let mut size: f32 = 8.0;
        let widths = |size: f32| column_widths(rows, ncols, size);
        let avail = page.width - 2.0 * MARGIN;
        let mut w = widths(size);
        let total: f32 = w.iter().sum();
        if total > avail {
            size = (size * avail / total).max(4.5);
            w = widths(size);
        }
        let rh = size * 1.5;
        let header = &rows[0];
        let draw_row = |dl: &mut DisplayList, y: f32, row: &[String], bold: bool| {
            draw_table_row(dl, (y, rh), row, (&w, size, bold));
        };
        let total_w: f32 = w.iter().sum();
        let start_section = |page: &mut DisplayList, y: &mut f32| {
            if !heading.is_empty() {
                page.text(
                    MARGIN,
                    *y,
                    heading.clone(),
                    Font::new(FONT, 10.0).bold(),
                    Color::BLACK,
                    HAlign::Left,
                    VAlign::Top,
                    0.0,
                    Tag::None,
                );
                *y += 16.0;
            }
            draw_row(page, *y, header, true);
            *y += rh;
            page.line(
                (MARGIN, *y),
                (MARGIN + total_w, *y),
                Stroke::solid(Color::rgb(90, 90, 90), 0.6),
                Tag::None,
            );
        };
        if y + 16.0 + 3.0 * rh > page.height - MARGIN {
            pages.push(page);
            (page, y) = new_page(title, false);
        }
        start_section(&mut page, &mut y);
        for (k, row) in rows.iter().enumerate().skip(1) {
            if y + rh > page.height - MARGIN {
                pages.push(page);
                (page, y) = new_page(title, false);
                start_section(&mut page, &mut y);
            }
            if k % 2 == 0 {
                page.rect(MARGIN, y, total_w, rh, Some(Color::rgb(246, 246, 246)), None, Tag::None);
            }
            draw_row(&mut page, y, row, false);
            y += rh;
        }
        y += 14.0;
    }
    pages.push(page);
    pages
}

/// Pages of one sheet.
pub fn sheet_pages(project: &Project, id: SheetId, opts: RenderOptions) -> Vec<DisplayList> {
    let Some(sheet) = project.sheet(id) else { return Vec::new() };
    let title = sheet.name.clone();
    let mut pages = match &sheet.content {
        SheetContent::Graph(_) => {
            let g = render_graph(project, id, opts);
            let landscape = g.width > g.height * 1.15;
            let (mut page, top) = new_page(&title, landscape);
            let (aw, ah) = (page.width - 2.0 * MARGIN, page.height - top - MARGIN);
            let s = (aw / g.width).min(ah / g.height).min(1.0);
            let x = MARGIN + (aw - g.width * s) / 2.0;
            page.append_transformed(&g, x, top, s, None);
            vec![page]
        }
        SheetContent::Layout(_) => vec![render_layout(project, id, opts)],
        SheetContent::Data(_) => table_pages(
            &title,
            &[(String::new(), embedded_cells(project, id, None, TableSource::Data, usize::MAX))],
        ),
        SheetContent::Results(r) => match &r.book {
            Some(book) => {
                let sections: Vec<(String, Vec<Vec<String>>)> = (0..book.tabs.len())
                    .map(|i| {
                        (
                            book.tabs[i].name.clone(),
                            embedded_cells(
                                project,
                                id,
                                None,
                                TableSource::ResultsTab(i),
                                usize::MAX,
                            ),
                        )
                    })
                    .collect();
                table_pages(&title, &sections)
            }
            None => table_pages(
                &title,
                &[(
                    r.error.clone().unwrap_or_else(|| "Not computed".into()),
                    vec![vec![String::new()]],
                )],
            ),
        },
        SheetContent::Info(info) => {
            let mut rows = vec![vec!["Constant".to_string(), "Value".to_string()]];
            rows.extend(info.constants.iter().map(|c| vec![c.name.clone(), c.value.clone()]));
            let mut pages = table_pages(&title, &[("Constants".into(), rows)]);
            if !info.notes.trim().is_empty() {
                // The notes keep their markup and format (indents, tabs, line spacing).
                let (mut page, mut y) = new_page(&title, false);
                page.text(
                    MARGIN,
                    y,
                    "Notes",
                    Font::new(FONT, 10.0).bold(),
                    Color::BLACK,
                    HAlign::Left,
                    VAlign::Top,
                    0.0,
                    Tag::None,
                );
                y += 18.0;
                for line in crate::notes::layout(&info.notes, &info.format, A4.0 - 2.0 * MARGIN) {
                    if y + line.height > A4.1 - MARGIN && y > MARGIN + 10.0 {
                        pages.push(page);
                        (page, y) = new_page(&title, false);
                    }
                    crate::notes::draw_line(&mut page, &line, MARGIN, y);
                    y += line.height;
                }
                pages.push(page);
            }
            pages
        }
    };
    if !matches!(sheet.content, SheetContent::Layout(_)) {
        number_pages(&mut pages);
    }
    pages
}

/// Pages of several sheets, in order.
pub fn document_pages(project: &Project, ids: &[SheetId], opts: RenderOptions) -> Vec<DisplayList> {
    ids.iter().flat_map(|&id| sheet_pages(project, id, opts)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_core::table::{DataTable, GridCol, TableKind, YFormat};

    #[test]
    fn long_tables_are_paginated() {
        let mut p = Project::new();
        let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 200);
        for r in 0..200 {
            t.set_number(GridCol::Y(0, 0), r, r as f64);
        }
        let id = p.add_sheet("Data 1", SheetContent::Data(t)).unwrap();
        let pages = sheet_pages(&p, id, RenderOptions::default());
        assert!(pages.len() >= 3, "{} pages", pages.len());
        assert!(pages.iter().all(|pg| (pg.width, pg.height) == A4));
        let pdf = crate::pdf::to_pdf_pages(&pages.iter().collect::<Vec<_>>());
        assert!(pdf.starts_with(b"%PDF"));
        let count = pdf.windows(9).filter(|w| w == b"/Type /Pa").count();
        assert!(count > pages.len(), "page objects missing");
    }
}
