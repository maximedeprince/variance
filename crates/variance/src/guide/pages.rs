//! Guide window layout: chapter pages, home cards, search results, sidebar TOC, and top bar.

use super::blocks::{
    Glyph, Reading, glyph, highlight_job, icon_button, kicker, meta_line, reading_time,
    show_blocks, strong,
};
use super::markdown::{Block, parse, plain, title_of};
use super::{GuideState, Hit, Lang, Meta, chapters, is_contents, metas, part_blurb, part_name, tr};
use crate::app::App;
use crate::theme::{Palette, primary_button, secondary_button, semibold};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Galley, Margin, Rect, RichText, Sense, Stroke,
    StrokeKind, pos2, text::LayoutJob, vec2,
};
use std::sync::Arc;

/// Header of a chapter: quiet editorial kicker, clean semibold title, metadata, and bottom rule.
fn chapter_header(ui: &mut egui::Ui, p: &Palette, lang: Lang, m: &Meta) {
    let width = ui.available_width();
    let chapter = match lang {
        Lang::Fr => format!("{} · chapitre {:02}", part_name(lang, m.part), m.number),
        Lang::En => format!("{} · chapter {:02}", part_name(lang, m.part), m.number),
    };
    ui.label(kicker(&chapter, 10.5, p.accent));
    ui.add_space(4.0);
    let g = ui.painter().layout(m.title.clone(), semibold(26.0), strong(p), width);
    let (at, _) = ui.allocate_exact_size(g.size(), Sense::hover());
    ui.painter().galley(at.min, g, strong(p));
    ui.add_space(6.0);
    let count = format!("{} sections", m.sections.len());
    meta_line(ui, p, &[reading_time(lang, m.minutes), count]);
    ui.add_space(12.0);
    let r = ui.available_rect_before_wrap();
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, p.border));
    ui.add_space(14.0);
}

/// Editorial reference index of chapters for one part; returns the chapter clicked.
fn card_grid(ui: &mut egui::Ui, p: &Palette, metas: &[Meta], members: &[usize]) -> Option<usize> {
    let width = ui.available_width();
    let gap = 10.0;
    let cols = if width >= 540.0 { 2 } else { 1 };
    let card_w = ((width - gap * (cols - 1) as f32) / cols as f32).floor();
    let pad = 12.0;
    let num_w = 26.0;
    let text_w = (card_w - 2.0 * pad - num_w - 8.0).max(100.0);
    let mut clicked = None;
    for row in members.chunks(cols) {
        let laid: Vec<(usize, Arc<Galley>, Arc<Galley>)> = row
            .iter()
            .map(|&i| {
                let m = &metas[i];
                let title =
                    ui.painter().layout(m.title.clone(), semibold(13.5), strong(p), text_w - 46.0);
                let mut job = LayoutJob::simple(
                    m.summary.clone(),
                    FontId::proportional(12.0),
                    p.text_weak,
                    text_w,
                );
                job.wrap.max_rows = 2;
                job.wrap.overflow_character = Some('…');
                (i, title, ui.painter().layout_job(job))
            })
            .collect();
        let h = laid
            .iter()
            .map(|(_, t, s)| pad + t.size().y + 4.0 + s.size().y + pad)
            .fold(0.0, f32::max);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (i, title, summary) in laid {
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, h), Sense::click());
                let hovered = resp.hovered();
                if ui.is_rect_visible(rect) {
                    let painter = ui.painter();
                    let (fill, stroke) =
                        if hovered { (p.hover, p.accent) } else { (p.surface, p.border) };
                    painter.rect(rect, 4.0, fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
                    painter.text(
                        pos2(rect.left() + pad, rect.top() + pad + 1.0),
                        Align2::LEFT_TOP,
                        format!("{:02}", metas[i].number),
                        FontId::monospace(12.0),
                        if hovered { p.accent } else { p.text_weak },
                    );
                    painter.text(
                        pos2(rect.right() - pad, rect.top() + pad + 1.0),
                        Align2::RIGHT_TOP,
                        format!("{} min", metas[i].minutes),
                        FontId::monospace(11.0),
                        p.text_weak,
                    );
                    let tx = rect.left() + pad + num_w + 4.0;
                    painter.galley(pos2(tx, rect.top() + pad), title.clone(), strong(p));
                    painter.galley(
                        pos2(tx, rect.top() + pad + title.size().y + 4.0),
                        summary,
                        p.text_weak,
                    );
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    clicked = Some(i);
                }
            }
        });
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
    clicked
}

/// The home page: clean editorial cover header, chapter index by part, then introduction.
fn home(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette, reading: &mut Reading) {
    let lang = st.lang;
    let all = metas(lang);
    let mut open = None;
    ui.add_space(4.0);
    ui.label(
        RichText::new(title_of(chapters()[0].text(lang))).font(semibold(26.0)).color(strong(p)),
    );
    ui.add_space(6.0);
    ui.label(
        RichText::new(tr(
            lang,
            "Manuel de référence de l'application et manuel complet de biostatistiques : hypothèses de chaque analyse, formules exactes, exemples calculés pas à pas et pièges à éviter.",
            "Application reference manual and complete biostatistics guide: assumptions of every analysis, exact formulas, worked examples, and methodological pitfalls.",
        ))
        .size(14.0)
        .color(p.text_weak),
    );
    ui.add_space(8.0);
    let count = all.iter().filter(|m| m.part > 0).count();
    let hours = (all.iter().map(|m| m.minutes).sum::<usize>() as f64 / 60.0).round();
    meta_line(
        ui,
        p,
        &[
            match lang {
                Lang::Fr => format!("{count} chapitres"),
                Lang::En => format!("{count} chapters"),
            },
            match lang {
                Lang::Fr => format!("≈ {hours} h de lecture"),
                Lang::En => format!("≈ {hours} h reading"),
            },
            tr(lang, "Français / English", "English / Français").to_string(),
        ],
    );
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let first = |part| all.iter().position(|m| m.part == part);
        if primary_button(ui, tr(lang, "Lire le guide utilisateur", "Open user guide")).clicked() {
            open = first(1);
        }
        if secondary_button(ui, tr(lang, "Manuel de statistiques", "Statistics tutorial")).clicked()
        {
            open = first(2);
        }
    });
    ui.add_space(18.0);
    let rule = ui.available_rect_before_wrap();
    ui.painter().hline(rule.x_range(), rule.top(), Stroke::new(1.0, p.border));
    ui.add_space(20.0);
    for part in 1..=2 {
        ui.label(RichText::new(part_name(lang, part)).font(semibold(17.5)).color(strong(p)));
        ui.add_space(2.0);
        ui.label(RichText::new(part_blurb(lang, part)).size(12.5).color(p.text_weak));
        ui.add_space(10.0);
        let members: Vec<usize> = (0..all.len()).filter(|&i| all[i].part == part).collect();
        if let Some(i) = card_grid(ui, p, all, &members) {
            open = Some(i);
        }
        ui.add_space(18.0);
    }
    if let Some(i) = open {
        st.go(i, None);
        return;
    }
    // The text of the home chapter, without its title and its contents.
    let blocks = cached_blocks(ui.ctx(), lang, 0, chapters()[0].text(lang));
    let mut about =
        vec![Block::Heading(2, tr(lang, "À propos de ce guide", "About this guide").into())];
    let mut skip = false;
    for b in blocks.iter() {
        if let Block::Heading(2, t) = b {
            skip = is_contents(t);
        }
        if !skip {
            about.push(b.clone());
        }
    }
    show_blocks(ui, &about, reading);
}

/// Previous and next chapters, as two cards.
fn chapter_nav(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette) {
    let lang = st.lang;
    let all = metas(lang);
    ui.add_space(30.0);
    let gap = 14.0;
    let w = ((ui.available_width() - gap) / 2.0).floor();
    let mut open = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        if st.chapter > 0 {
            let label = tr(lang, "←  Précédent", "←  Previous");
            if nav_card(ui, p, w, label, &all[st.chapter - 1].title, false).clicked() {
                open = Some(st.chapter - 1);
            }
        } else {
            ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
        }
        if st.chapter + 1 < all.len() {
            let label = tr(lang, "Suivant  →", "Next  →");
            if nav_card(ui, p, w, label, &all[st.chapter + 1].title, true).clicked() {
                open = Some(st.chapter + 1);
            }
        }
    });
    if let Some(i) = open {
        st.go(i, None);
    }
}

/// Draws a Previous / Next chapter navigation card at the bottom of a chapter page.
fn nav_card(
    ui: &mut egui::Ui,
    p: &Palette,
    w: f32,
    label: &str,
    title: &str,
    right: bool,
) -> egui::Response {
    let pad = 16.0;
    let mut job = LayoutJob::simple(title.to_string(), semibold(14.5), p.accent, w - 2.0 * pad);
    if right {
        job.halign = egui::Align::RIGHT;
    }
    let g = ui.painter().layout_job(job);
    let h = pad + 18.0 + g.size().y + pad;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let painter = ui.painter();
        let fill = if hovered { p.hover } else { Color32::TRANSPARENT };
        painter.rect(
            rect,
            4.0,
            fill,
            Stroke::new(1.0, if hovered { p.accent } else { p.border }),
            StrokeKind::Inside,
        );
        let (x, align) = if right {
            (rect.right() - pad, Align2::RIGHT_TOP)
        } else {
            (rect.left() + pad, Align2::LEFT_TOP)
        };
        painter.text(
            pos2(x, rect.top() + pad),
            align,
            label,
            FontId::proportional(12.0),
            p.text_weak,
        );
        // A right-aligned galley is placed by its right edge.
        let gx = if right { rect.right() - pad } else { rect.left() + pad };
        painter.galley(pos2(gx, rect.top() + pad + 18.0), g, p.accent);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// The passages found, by chapter; a click opens the section.
fn search_page(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette) {
    let lang = st.lang;
    let all = metas(lang);
    let hits = st.hits();
    let query = st.search.trim().to_string();
    let title = match (lang, hits.len()) {
        (Lang::Fr, 0) => format!("Aucun résultat pour « {query} »"),
        (Lang::Fr, 1) => format!("1 résultat pour « {query} »"),
        (Lang::Fr, n) if n >= 80 => format!("Les {n} premiers résultats pour « {query} »"),
        (Lang::Fr, n) => format!("{n} résultats pour « {query} »"),
        (Lang::En, 0) => format!("No results for “{query}”"),
        (Lang::En, 1) => format!("1 result for “{query}”"),
        (Lang::En, n) if n >= 80 => format!("The first {n} results for “{query}”"),
        (Lang::En, n) => format!("{n} results for “{query}”"),
    };
    ui.label(RichText::new(title).font(semibold(22.0)).color(strong(p)));
    ui.add_space(2.0);
    let hint = if query.chars().count() < 2 {
        tr(lang, "Tapez au moins deux caractères.", "Type at least two characters.")
    } else if hits.is_empty() {
        tr(
            lang,
            "Aucun passage du guide ne contient ce texte. Essayez un autre mot, ou l'autre langue.",
            "No passage of the guide contains this text. Try another word, or the other language.",
        )
    } else {
        tr(
            lang,
            "Cliquez sur un passage pour l'ouvrir. La recherche ignore les majuscules et les accents.",
            "Click a passage to open it. The search ignores case and accents.",
        )
    };
    ui.label(RichText::new(hint).size(13.0).color(p.text_weak));
    ui.add_space(10.0);
    let mut last = usize::MAX;
    let mut open = None;
    for hit in hits.iter() {
        if hit.chapter != last {
            last = hit.chapter;
            let m = &all[hit.chapter];
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(30.0, 22.0), Sense::hover());
                ui.painter().rect_filled(r, 6.0, p.accent.gamma_multiply(0.14));
                if m.part == 0 {
                    glyph(ui.painter(), Glyph::Home, r.center() + vec2(0.0, 0.5), p.accent);
                } else {
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        format!("{:02}", m.number),
                        semibold(12.0),
                        p.accent,
                    );
                }
                ui.label(RichText::new(&m.title).font(semibold(15.5)).color(strong(p)));
                ui.label(RichText::new(part_name(lang, m.part)).size(12.0).color(p.text_weak));
            });
            ui.add_space(4.0);
        }
        if result_row(ui, p, hit).clicked() {
            open = Some((hit.chapter, hit.section.clone()));
        }
    }
    if let Some((chapter, section)) = open {
        st.go(chapter, section);
    }
}

/// Draws one clickable search result row with its section title and highlighted excerpt.
fn result_row(ui: &mut egui::Ui, p: &Palette, hit: &Hit) -> egui::Response {
    let width = ui.available_width();
    let pad = vec2(14.0, 8.0);
    let section = hit.section.as_deref().map(plain).unwrap_or_default();
    let sg = (!section.is_empty())
        .then(|| ui.painter().layout(section, semibold(13.0), strong(p), width - 2.0 * pad.x));
    let eg = ui.painter().layout_job(highlight_job(&hit.extract, &hit.at, p, width - 2.0 * pad.x));
    let sh = sg.as_ref().map_or(0.0, |g| g.size().y + 2.0);
    let (rect, resp) =
        ui.allocate_exact_size(vec2(width, 2.0 * pad.y + sh + eg.size().y), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if resp.hovered() {
            painter.rect_filled(rect, 8.0, p.hover);
            painter.rect_filled(
                Rect::from_min_size(rect.min + vec2(0.0, 6.0), vec2(3.0, rect.height() - 12.0)),
                1.5,
                p.accent,
            );
        }
        let mut y = rect.top() + pad.y;
        if let Some(g) = sg {
            painter.galley(pos2(rect.left() + pad.x, y), g, strong(p));
            y += sh;
        }
        painter.galley(pos2(rect.left() + pad.x, y), eg, p.text);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

// ================================================================ table of contents
/// Draws one chapter entry row in the left-hand table of contents sidebar.
fn toc_row(ui: &mut egui::Ui, p: &Palette, m: &Meta, current: bool) -> egui::Response {
    let width = ui.available_width();
    let font = if current { semibold(12.5) } else { FontId::proportional(12.5) };
    let g = ui.painter().layout(m.title.clone(), font, Color32::PLACEHOLDER, width - 42.0);
    let h = (g.size().y + 10.0).max(27.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let painter = ui.painter();
        if current {
            painter.rect_filled(rect, 3.0, p.selection);
            painter.rect_filled(
                Rect::from_min_size(rect.min + vec2(0.0, 4.0), vec2(2.5, h - 8.0)),
                1.0,
                p.accent,
            );
        } else if hovered {
            painter.rect_filled(rect, 3.0, p.hover);
        }
        let lead = pos2(rect.left() + 18.0, rect.top() + h / 2.0);
        let ink = if current { p.accent } else { p.text_weak };
        if m.part == 0 {
            glyph(painter, Glyph::Home, lead + vec2(0.0, 0.5), ink);
        } else {
            painter.text(
                lead,
                Align2::CENTER_CENTER,
                format!("{:02}", m.number),
                FontId::monospace(11.0),
                ink,
            );
        }
        let color = if current { strong(p) } else { p.text };
        painter.galley(pos2(rect.left() + 34.0, rect.top() + (h - g.size().y) / 2.0), g, color);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Draws one `##` section link nested under the active chapter in the sidebar.
fn section_row(ui: &mut egui::Ui, p: &Palette, title: &str, now: bool) -> egui::Response {
    let width = ui.available_width();
    let font = if now { semibold(12.5) } else { FontId::proportional(12.5) };
    let g = ui.painter().layout(plain(title), font, Color32::PLACEHOLDER, width - 46.0);
    let h = g.size().y + 8.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let painter = ui.painter();
        if hovered {
            painter.rect_filled(
                Rect::from_min_max(pos2(rect.left() + 26.0, rect.top()), rect.max),
                3.0,
                p.hover,
            );
        }
        if now {
            painter.rect_filled(
                Rect::from_min_size(pos2(rect.left() + 17.0, rect.top() + 3.0), vec2(2.5, h - 6.0)),
                1.0,
                p.accent,
            );
        }
        let color = if now {
            p.accent
        } else if hovered {
            p.text
        } else {
            p.text_weak
        };
        painter.galley(pos2(rect.left() + 34.0, rect.top() + 4.0), g, color);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Draws the scrollable chapter and section sidebar.
fn sidebar(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette) {
    let lang = st.lang;
    let all = metas(lang);
    let mut open: Option<(usize, Option<String>)> = None;
    egui::ScrollArea::vertical().id_salt("guide_toc").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for part in 0..=2 {
            if part > 0 {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(kicker(part_name(lang, part), 10.5, p.text_weak));
                });
                ui.add_space(3.0);
            }
            for (i, m) in all.iter().enumerate().filter(|(_, m)| m.part == part) {
                let current = st.chapter == i;
                if toc_row(ui, p, m, current).clicked() {
                    open = Some((i, None));
                }
                if current && part > 0 && !m.sections.is_empty() {
                    // A line joins the sections; the one being read is marked on it.
                    let line = ui.painter().add(egui::Shape::Noop);
                    let top = ui.cursor().top() + 2.0;
                    for s in &m.sections {
                        let now = st.reading.as_deref() == Some(s.as_str());
                        if section_row(ui, p, s, now).clicked() {
                            open = Some((i, Some(s.clone())));
                        }
                    }
                    let bottom = ui.cursor().top() - 2.0;
                    let x = ui.max_rect().left() + 18.0;
                    ui.painter().set(
                        line,
                        egui::Shape::line_segment(
                            [pos2(x, top), pos2(x, bottom)],
                            Stroke::new(1.0, p.border_strong),
                        ),
                    );
                    ui.add_space(6.0);
                }
            }
        }
        ui.add_space(8.0);
    });
    if let Some((chapter, section)) = open {
        st.go(chapter, section);
    }
}

// ================================================================ window
/// Draws the top toolbar with Home/Back/Forward buttons, search box, and language toggle.
fn top_bar(ui: &mut egui::Ui, st: &mut GuideState, app: &mut App, p: &Palette) {
    let lang = st.lang;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if icon_button(ui, p, Glyph::Home, true)
            .on_hover_text(tr(lang, "Accueil du guide", "Guide home"))
            .clicked()
        {
            st.go(0, None);
        }
        if icon_button(ui, p, Glyph::Back, !st.back.is_empty())
            .on_hover_text(tr(lang, "Page précédente", "Back"))
            .clicked()
        {
            st.go_back();
        }
        if icon_button(ui, p, Glyph::Forward, !st.forward.is_empty())
            .on_hover_text(tr(lang, "Page suivante", "Forward"))
            .clicked()
        {
            st.go_forward();
        }
        ui.add_space(14.0);
        search_box(ui, st, p);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(l) = lang_switch(ui, p, st.lang)
                && l != st.lang
            {
                st.lang = l;
                st.reading = None;
                app.session.prefs.guide_english = l == Lang::En;
                crate::prefs_store::save(&app.session.prefs);
            }
        });
    });
}

/// Draws the crisp full-text search input with clear button.
fn search_box(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette) {
    let id = egui::Id::new("guide_search");
    let focused = ui.memory(|m| m.has_focus(id));
    let width = (ui.available_width() - 110.0).clamp(180.0, 440.0);
    let r = egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, if focused { p.accent } else { p.border_strong }))
        .corner_radius(3)
        .inner_margin(Margin { left: 30, right: 8, top: 4, bottom: 4 })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut st.search)
                        .id(id)
                        .frame(false)
                        .hint_text(tr(st.lang, "Rechercher dans le guide…", "Search the guide…"))
                        .desired_width(width - 30.0 - 8.0 - 26.0),
                );
                let sense = if st.search.is_empty() { Sense::hover() } else { Sense::click() };
                let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), sense);
                if !st.search.is_empty() {
                    let c = r.center();
                    let color = if resp.hovered() { p.text } else { p.text_weak };
                    let s = Stroke::new(1.4, color);
                    ui.painter().line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], s);
                    ui.painter().line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], s);
                    if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        st.search.clear();
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                }
            });
        })
        .response
        .rect;
    glyph(
        ui.painter(),
        Glyph::Search,
        pos2(r.left() + 15.0, r.center().y),
        if focused { p.accent } else { p.text_weak },
    );
}

/// Rectangular "FR | EN" segmented switch; returns the language clicked.
fn lang_switch(ui: &mut egui::Ui, p: &Palette, lang: Lang) -> Option<Lang> {
    let seg = vec2(38.0, 22.0);
    let (rect, _) = ui.allocate_exact_size(vec2(2.0 * seg.x + 4.0, seg.y + 4.0), Sense::hover());
    ui.painter().rect(rect, 3.0, p.panel, Stroke::new(1.0, p.border_strong), StrokeKind::Inside);
    let mut out = None;
    for (k, (l, text, name)) in
        [(Lang::Fr, "FR", "Français"), (Lang::En, "EN", "English")].into_iter().enumerate()
    {
        let r = Rect::from_min_size(rect.min + vec2(2.0 + k as f32 * seg.x, 2.0), seg);
        let resp = ui.interact(r, egui::Id::new(("guide_lang", k)), Sense::click());
        let selected = l == lang;
        if selected {
            ui.painter().rect(r, 2.0, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, 2.0, p.hover);
        }
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            text,
            semibold(11.5),
            if selected { p.text } else { p.text_weak },
        );
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name).clicked() {
            out = Some(l);
        }
    }
    out
}

/// The page: the home page, a chapter or the passages found.
fn page(ui: &mut egui::Ui, st: &mut GuideState, p: &Palette, height: f32) {
    let width = ui.available_width();
    let col = 780.0_f32.min(width - 64.0).max(320.0);
    let side = ((width - col) / 2.0).max(32.0);
    let mut area = egui::ScrollArea::both()
        .id_salt("guide_page")
        .auto_shrink([false, false])
        .max_height(height);
    if st.to_top {
        area = area.vertical_scroll_offset(0.0).horizontal_scroll_offset(0.0);
        st.to_top = false;
    } else if let Some(y) = st.scroll_y.take() {
        area = area.vertical_scroll_offset(y);
    }
    let (chapter, target) = (st.chapter, st.target.clone());
    let mut found = None;
    let out = area.show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.horizontal_top(|ui| {
            ui.add_space(side);
            ui.vertical(|ui| {
                ui.set_width(col);
                ui.add_space(6.0);
                if st.search.trim().is_empty() {
                    let lang = st.lang;
                    let mut reading = Reading {
                        target: target.clone(),
                        found: None,
                        top: None,
                        open_chapter: None,
                    };
                    if chapter == 0 {
                        home(ui, st, p, &mut reading);
                    } else {
                        chapter_header(ui, p, lang, &metas(lang)[chapter]);
                        let blocks =
                            cached_blocks(ui.ctx(), lang, chapter, chapters()[chapter].text(lang));
                        show_blocks(ui, &blocks, &mut reading);
                        chapter_nav(ui, st, p);
                    }
                    if let Some(index) = reading.open_chapter {
                        st.go(index, None);
                        ui.ctx().request_repaint();
                    }
                    // Unless another chapter was opened meanwhile.
                    if st.chapter == chapter && !st.to_top {
                        if st.reading != reading.top {
                            st.reading = reading.top;
                            ui.ctx().request_repaint();
                        }
                        found = reading.found;
                    }
                } else {
                    search_page(ui, st, p);
                }
                ui.add_space(40.0);
            });
            ui.add_space(side);
        });
    });
    // The section asked for is brought to the top, exactly and vertically only; again in
    // the next frames while the text above it still moves (wrapping, window size).
    let same = st.chapter == chapter && st.target == target && !st.to_top;
    if same && st.target.is_some() {
        match found {
            Some(top) => {
                let delta = top - out.inner_rect.top() - 4.0;
                if delta.abs() < 1.0 || st.tries >= 12 {
                    st.target = None;
                    st.tries = 0;
                } else {
                    st.scroll_y = Some((out.state.offset.y + delta).max(0.0));
                    st.tries += 1;
                    ui.ctx().request_repaint();
                }
            }
            // No such section (or the passages found are shown).
            None => st.target = None,
        }
    }
    // How far the page has been read.
    let rest = out.content_size.y - out.inner_rect.height();
    if rest > 1.0 {
        let k = (out.state.offset.y / rest).clamp(0.0, 1.0);
        ui.painter().rect_filled(
            Rect::from_min_size(out.inner_rect.min, vec2(out.inner_rect.width() * k, 3.0)),
            1.5,
            p.accent,
        );
    }
}

/// The guide window; returns `false` once closed.
pub fn show(ctx: &egui::Context, app: &mut App, st: &mut GuideState) -> bool {
    let mut open = true;
    st.chapter = st.chapter.min(chapters().len().saturating_sub(1));
    let title = tr(st.lang, "Guide de Variance", "Variance Guide");
    // Never wider or taller than the screen (wide tables scroll inside the page).
    let screen = ctx.screen_rect();
    crate::theme::dialog(title)
        .id(egui::Id::new("variance_guide"))
        .default_width(1220.0_f32.min(screen.width() - 24.0))
        .default_height(820.0_f32.min(screen.height() - 24.0))
        .max_width(screen.width() - 24.0)
        .max_height(screen.height() - 24.0)
        .resizable(true)
        .open(&mut open)
        .show(ctx, |ui| {
            let p = crate::theme::ui_palette(ui);
            top_bar(ui, st, app, p);
            ui.add_space(6.0);
            let height = ui.available_height().max(320.0);
            ui.horizontal_top(|ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(4)
                    .inner_margin(Margin { left: 6, right: 6, top: 8, bottom: 6 })
                    .show(ui, |ui| {
                        ui.set_width(256.0);
                        ui.set_height(height - 16.0);
                        ui.vertical(|ui| sidebar(ui, st, p));
                    });
                page(ui, st, p, height);
            });
        });
    open
}

/// Blocks of a chapter, parsed once.
fn cached_blocks(ctx: &egui::Context, lang: Lang, chapter: usize, text: &str) -> Arc<Vec<Block>> {
    let key = egui::Id::new(("guide_blocks", lang == Lang::Fr, chapter));
    if let Some(b) = ctx.data(|d| d.get_temp::<Arc<Vec<Block>>>(key)) {
        return b;
    }
    let b = Arc::new(parse(text));
    ctx.data_mut(|d| d.insert_temp(key, b.clone()));
    b
}
