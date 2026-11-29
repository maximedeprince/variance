//! Marks that come from analyses: the brackets of pairwise comparisons, the compact
//! letters and the number-at-risk table.

use super::{Plane, RISK_TITLE, is_column, is_horizontal, risk_label_gap, risk_label_width};
use crate::display::{DisplayList, HAlign, Stroke, Tag, VAlign};
use crate::graph::{Area, Axes, Ctx};
use crate::series::column_dists_in;
use variance_core::graph::{PairwiseLabel, RiskTableSpec};
use variance_core::table::TableKind;
use variance_stats::survival::{SurvivalObs, at_risk};

// ============================================================ annotations from analyses
/// Pairwise comparison brackets, compact letters and the number-at-risk table.
pub fn annotations(dl: &mut DisplayList, ctx: &Ctx<'_>, axes: &Axes, area: Area) {
    let spec = ctx.spec;
    let horizontal = is_horizontal(spec);
    if horizontal {
        return;
    }
    let p = Plane { axes, horizontal };
    if is_column(spec.kind) {
        column_marks(dl, ctx, &p, area);
    }
    if spec.kind.is_survival()
        && let Some(rt) = &spec.risk_table
    {
        risk_table(dl, ctx, rt, (axes, area));
    }
}

/// The brackets of the pairwise comparisons and the compact letters above the columns.
fn column_marks(dl: &mut DisplayList, ctx: &Ctx<'_>, p: &Plane<'_>, area: Area) {
    let spec = ctx.spec;
    let fg = spec.foreground;
    let axes = p.axes;
    let dists = column_dists_in(Some(ctx.project), ctx.table, spec);
    let pos_of = |ds: usize| {
        spec.datasets
            .iter()
            .position(|d| d.dataset == ds)
            .and_then(|i| dists.iter().position(|(k, _, _)| *k == i))
    };
    let top_of = |k: usize| {
        let d = &dists[k].2;
        [d.hi, d.max, d.whi, d.center]
            .into_iter()
            .filter(|v| v.is_finite())
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let (vmin, vmax) = (axes.y.min.min(axes.y.max), axes.y.min.max(axes.y.max));
    let step = (vmax - vmin) * 0.07;
    if let Some(pw) = &spec.pairwise
        && let Some(book) = ctx.book(pw.results)
    {
        let mut level_top: f64 =
            dists.iter().enumerate().map(|(k, _)| top_of(k)).fold(f64::NEG_INFINITY, f64::max);
        let mut comps: Vec<_> = book
            .comparisons
            .iter()
            .filter(|c| pw.threshold.is_none_or(|t| c.p <= t) && c.row.is_none())
            .filter(|c| !pw.hidden.contains(&(c.a, c.b)))
            .filter_map(|c| Some((c.a, c.b, pos_of(c.a)?, pos_of(c.b)?, c.p)))
            .collect();
        comps.sort_by_key(|(_, _, a, b, _)| a.abs_diff(*b));
        for (ds_a, ds_b, a, b, pv) in comps {
            level_top += step;
            let y = p.valc(level_top) + pw.offset(ds_a, ds_b);
            let (xa, xb) = (p.cat(a as f64), p.cat(b as f64));
            let color = pw.color.unwrap_or(fg);
            let st = Stroke::solid(color, pw.line_width);
            let tag = Tag::PairwiseBracket(ds_a, ds_b);
            dl.line((xa, y + 4.0), (xa, y), st.clone(), tag);
            dl.line((xa, y), (xb, y), st.clone(), tag);
            dl.line((xb, y), (xb, y + 4.0), st, tag);
            let label = match pw.label {
                PairwiseLabel::Asterisks => {
                    variance_core::format::significance(pv, book.p_style).to_string()
                }
                PairwiseLabel::PValues => {
                    format!("{}{}", pw.prefix, variance_core::format::format_p(pv, book.p_style))
                }
            };
            dl.text(
                (xa + xb) / 2.0,
                y - 1.0,
                label,
                ctx.font(pw.font_size),
                color,
                HAlign::Center,
                VAlign::Bottom,
                0.0,
                tag,
            );
        }
    }
    if let Some(ls) = &spec.letters
        && let Some(book) = ctx.book(ls.results)
    {
        for (k, letter) in book.letters.iter().enumerate().take(dists.len()) {
            let y = if ls.outside { area.y - 2.0 } else { p.valc(top_of(k) + step * 0.4) };
            dl.text(
                p.cat(k as f64),
                y,
                ls.style.write(letter),
                ctx.font(ls.font_size).bold(),
                fg,
                HAlign::Center,
                VAlign::Bottom,
                0.0,
                Tag::None,
            );
        }
    }
}

/// The number of subjects at risk below the survival curves, at each major tick of X.
fn risk_table(
    dl: &mut DisplayList,
    ctx: &Ctx<'_>,
    rt: &RiskTableSpec,
    (axes, area): (&Axes, Area),
) {
    let spec = ctx.spec;
    let fg = spec.foreground;
    let t = ctx.table;
    if t.kind != TableKind::Survival {
        return;
    }
    let font = ctx.font(rt.font_size);
    let label_x = area.x - risk_label_gap(&font);
    let times: Vec<f64> = crate::scale::ticks(&axes.x, &spec.x_axis, false)
        .into_iter()
        .filter(|tk| tk.major)
        .map(|tk| tk.value)
        .collect();
    let mut y = area.bottom()
        + spec.x_axis.font_size * 1.3
        + spec.x_axis.tick_length
        + 10.0
        + if spec.x_axis.title.is_empty() { 0.0 } else { spec.x_axis.title_size * 1.6 };
    let table_top = y - 3.0;
    let table_left = label_x - risk_label_width(ctx, rt) - 4.0;
    let line = Stroke::solid(fg.lighten(0.6), 0.5);
    if rt.show_title {
        dl.text(
            label_x,
            y,
            RISK_TITLE,
            font.clone().bold(),
            fg,
            HAlign::Right,
            VAlign::Top,
            0.0,
            Tag::None,
        );
        y += rt.font_size * 1.5;
    }
    for (i, d) in
        spec.datasets.iter().enumerate().filter(|(_, d)| d.visible && d.dataset < t.datasets.len())
    {
        let obs: Vec<SurvivalObs> = (0..t.n_rows)
            .filter_map(|r| {
                Some(SurvivalObs { time: t.x_value(r)?, event: t.value(d.dataset, 0, r)? == 1.0 })
            })
            .collect();
        dl.text(
            label_x,
            y,
            t.datasets[d.dataset].title.clone(),
            font.clone(),
            ctx.color(i),
            HAlign::Right,
            VAlign::Top,
            0.0,
            Tag::None,
        );
        for &tt in &times {
            if let Some(x) = axes.x.to_px(tt) {
                dl.text(
                    x,
                    y,
                    at_risk(&obs, tt).to_string(),
                    font.clone(),
                    if rt.color_rows { ctx.color(i) } else { fg },
                    HAlign::Center,
                    VAlign::Top,
                    0.0,
                    Tag::None,
                );
            }
        }
        y += rt.font_size * 1.5;
        if rt.separators {
            let ly = y - rt.font_size * 0.3;
            dl.line((table_left, ly), (area.right(), ly), line.clone(), Tag::None);
        }
    }
    if rt.border {
        let bottom = y - rt.font_size * 0.2;
        dl.rect(
            table_left,
            table_top,
            area.right() - table_left,
            bottom - table_top,
            None,
            Some(Stroke::solid(fg, 0.75)),
            Tag::None,
        );
    }
}
