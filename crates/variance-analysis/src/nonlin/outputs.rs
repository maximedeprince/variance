//! Outputs chosen in the Output tab: the summary table of a parameter, Ki values
//! (Cheng-Prusoff) and dose ratios with the Schild plot.

use crate::AnalysisInput;
use crate::build::{ci_label, int, num, xy_table};
use variance_core::results::{OutputTable, ResultBook, ResultTab, ResultValue, RowStyle};
use variance_core::table::{Cell, DataTable, GridCol, TableKind, YFormat};

/// Value in column `col` of the row `label` of the section of `tab` whose header starts with
/// `header` (a constant shown as "= value" counts).
fn section_number(tab: &ResultTab, header: &str, label: &str, col: usize) -> Option<f64> {
    let start =
        tab.rows.iter().position(|r| r.style == RowStyle::Header && r.label.starts_with(header))?
            + 1;
    let row = tab.rows[start..]
        .iter()
        .take_while(|r| r.style != RowStyle::Header)
        .find(|r| r.label.eq_ignore_ascii_case(label))?;
    match row.cells.get(col)? {
        ResultValue::Number(x) if x.is_finite() => Some(*x),
        ResultValue::Text(s) => s.strip_prefix("= ").and_then(variance_core::table::parse_number),
        _ => None,
    }
}

/// Interval in column `col` of the row `label` of the section whose header starts with `header`.
fn section_interval(tab: &ResultTab, header: &str, label: &str, col: usize) -> Option<(f64, f64)> {
    let start =
        tab.rows.iter().position(|r| r.style == RowStyle::Header && r.label.starts_with(header))?
            + 1;
    let row = tab.rows[start..]
        .iter()
        .take_while(|r| r.style != RowStyle::Header)
        .find(|r| r.label.eq_ignore_ascii_case(label))?;
    match row.cells.get(col)? {
        ResultValue::Interval(a, b) => Some((*a, *b)),
        _ => None,
    }
}

/// Outputs chosen in the Output tab, read from the main results tab: the summary table of a
/// parameter, Ki from IC50 (Cheng-Prusoff), the dose ratios and the Schild plot.
pub(super) fn outputs(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    titles: &[String],
    conf: f64,
) {
    let Some(main) = book.tabs.first().cloned() else { return };
    let ci = ci_label(conf);
    let param = input.params.str("summary_param", "").trim().to_string();
    if !param.is_empty() {
        summary_output(book, input, &main, titles, &param);
    }
    if input.params.bool("ki", false) {
        ki_output(book, input, (&main, &ci), titles);
    }
    if input.params.bool("schild", false) {
        schild_output(book, input, (&main, &ci), titles);
    }
}

/// A value with its confidence interval, when it has one.
type WithInterval = (f64, Option<(f64, f64)>);

/// A concentration of data set `s` read from the main tab, with its confidence interval:
/// its own row (EC50) or ten to the power of its logarithm (`LogEC50`).
fn concentration((main, ci): (&ResultTab, &str), name: &str, s: usize) -> Option<WithInterval> {
    if let Some(v) = section_number(main, "Fitted parameters", name, s) {
        return Some((v, section_interval(main, ci, name, s)));
    }
    let log = format!("Log{name}");
    let v = section_number(main, "Fitted parameters", &log, s)?;
    let interval = section_interval(main, ci, &log, s).map(|(a, b)| (10f64.powf(a), 10f64.powf(b)));
    Some((10f64.powf(v), interval))
}

/// The best-fit value of `param` in each data set with its standard error, in a tab and in a
/// table ready to graph (one bar per data set, or X read from the titles).
fn summary_output(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    main: &ResultTab,
    titles: &[String],
    param: &str,
) {
    let values: Vec<(String, f64, f64)> = titles
        .iter()
        .enumerate()
        .filter_map(|(s, n)| {
            let v = section_number(main, "Fitted parameters", param, s)?;
            let se = section_number(main, "Std. Error", param, s).unwrap_or(f64::NAN);
            Some((n.clone(), v, se))
        })
        .collect();
    if values.is_empty() {
        book.warnings
            .push(format!("Summary table: the results have no best-fit value named \"{param}\""));
        return;
    }
    let mut st =
        ResultTab::new(format!("Summary of {param}"), vec![param.to_string(), "Std. Error".into()]);
    for (n, v, se) in &values {
        st.row(n.clone(), vec![num(*v), num(*se)]);
    }
    book.tabs.push(st);
    let table = if input.params.str("summary_x", "labels") == "x" {
        let points: Vec<(f64, f64, f64)> = values
            .iter()
            .filter_map(|(n, v, se)| variance_core::table::parse_number(n).map(|x| (x, *v, *se)))
            .collect();
        if points.is_empty() {
            book.warnings.push(
                "Summary graph: the titles of the data sets are not numbers, so they cannot be X values"
                    .into(),
            );
            None
        } else {
            let mut t = DataTable::new(TableKind::XY, YFormat::MeanSem, 1, 0, points.len());
            t.x_title = "Data set".into();
            t.push_dataset(param);
            for (i, (x, v, se)) in points.iter().enumerate() {
                t.x[i] = Cell::number(*x);
                t.set_number(GridCol::Y(0, 0), i, *v);
                if se.is_finite() {
                    t.set_number(GridCol::Y(0, 1), i, *se);
                }
            }
            Some(t)
        }
    } else {
        let mut t = DataTable::new(TableKind::Column, YFormat::MeanSem, 1, 0, 1);
        for (d, (n, v, se)) in values.iter().enumerate() {
            t.push_dataset(n);
            t.set_number(GridCol::Y(d, 0), 0, *v);
            if se.is_finite() {
                t.set_number(GridCol::Y(d, 1), 0, *se);
            }
        }
        Some(t)
    };
    if let Some(table) = table {
        book.outputs.push(OutputTable { name: format!("Summary of {param}"), table });
    }
}

/// Ki from the IC50 of each data set by the Cheng-Prusoff equation.
fn ki_output(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    (main, ci): (&ResultTab, &str),
    titles: &[String],
) {
    let read = |k: &str| variance_core::table::parse_number(input.params.str(k, ""));
    match (read("ki_ligand"), read("ki_kd")) {
        (Some(l), Some(kd)) if l >= 0.0 && kd > 0.0 => {
            let factor = 1.0 + l / kd;
            let mut kt = ResultTab::new("Ki (Cheng-Prusoff)", titles.to_vec());
            let ic50: Vec<Option<WithInterval>> =
                (0..titles.len()).map(|s| concentration((main, ci), "IC50", s)).collect();
            if ic50.iter().all(Option::is_none) {
                book.warnings
                    .push("Ki from IC50: the equation has no IC50 or LogIC50 parameter".into());
            } else {
                let cells = |f: &dyn Fn(f64, Option<(f64, f64)>) -> ResultValue| {
                    ic50.iter()
                        .map(|c| c.map_or(ResultValue::Empty, |(v, i)| f(v, i)))
                        .collect::<Vec<_>>()
                };
                kt.header("Fitted parameters");
                kt.row("IC50", cells(&|v, _| num(v)));
                kt.row("Ki", cells(&|v, _| num(v / factor)));
                kt.row("LogKi", cells(&|v, _| num((v / factor).log10())));
                kt.header(ci.to_string());
                kt.row(
                    "Ki",
                    cells(&|_, i| {
                        i.map_or(ResultValue::Empty, |(a, b)| {
                            ResultValue::Interval(a / factor, b / factor)
                        })
                    }),
                );
                kt.header("Cheng-Prusoff: Ki = IC50 / (1 + [radioligand]/Kd)");
                kt.row("Radioligand concentration", vec![num(l)]);
                kt.row("Kd of the radioligand", vec![num(kd)]);
                book.tabs.push(kt);
            }
        }
        _ => book.warnings.push(
            "Ki from IC50: enter the radioligand concentration and its Kd (Output tab)".into(),
        ),
    }
}

/// Dose ratios of the antagonist curves against the control (the first data set), and the
/// Schild plot with its slope and pA2.
fn schild_output(
    book: &mut ResultBook,
    input: &AnalysisInput<'_>,
    (main, ci): (&ResultTab, &str),
    titles: &[String],
) {
    let ec50: Vec<Option<f64>> =
        (0..titles.len()).map(|s| concentration((main, ci), "EC50", s).map(|c| c.0)).collect();
    let logs = input.params.str("schild_titles", "conc") == "log";
    match ec50.first().copied().flatten() {
        None => book.warnings.push(
            "Schild plot: no EC50 for the control (the first data set); the equation needs an EC50 or a LogEC50"
                .into(),
        ),
        Some(control) if titles.len() >= 2 => {
            let mut dt = ResultTab::new("Dose ratios", titles.to_vec());
            let antagonist: Vec<Option<f64>> = titles
                .iter()
                .enumerate()
                .map(|(s, n)| {
                    let v = variance_core::table::parse_number(n)?;
                    if s == 0 {
                        return None;
                    }
                    if logs { Some(v) } else { (v > 0.0).then(|| v.log10()) }
                })
                .collect();
            let ratio: Vec<Option<f64>> = ec50.iter().map(|e| e.map(|e| e / control)).collect();
            let opt = |v: &Option<f64>| v.map_or(ResultValue::Empty, num);
            dt.row("EC50", ec50.iter().map(opt).collect());
            dt.row("log[Antagonist]", antagonist.iter().map(opt).collect());
            dt.row("Dose ratio", ratio.iter().map(opt).collect());
            let schild: Vec<Option<f64>> = ratio
                .iter()
                .enumerate()
                .map(|(s, r)| r.filter(|r| s > 0 && *r > 1.0).map(|r| (r - 1.0).log10()))
                .collect();
            dt.row("log(Dose ratio - 1)", schild.iter().map(opt).collect());
            let points: Vec<(f64, f64)> = antagonist
                .iter()
                .zip(&schild)
                .filter_map(|(x, y)| Some(((*x)?, (*y)?)))
                .collect();
            if points.len() >= 2 {
                schild_fit_rows(&mut dt, &points);
                let (x, y): (Vec<f64>, Vec<f64>) = points.iter().copied().unzip();
                book.outputs.push(OutputTable {
                    name: "Schild plot".into(),
                    table: xy_table("log[Antagonist]", &x, &[("log(Dose ratio - 1)".into(), y)]),
                });
            } else {
                book.warnings.push(
                    "Schild plot: it needs at least two antagonist concentrations (numeric titles) with a dose ratio above 1"
                        .into(),
                );
            }
            book.tabs.push(dt);
        }
        Some(_) => book
            .warnings
            .push("Schild plot: it needs a control and at least one antagonist curve".into()),
    }
}

/// The line through the points of the Schild plot: its slope and pA2 (minus its
/// X-intercept).
fn schild_fit_rows(dt: &mut ResultTab, points: &[(f64, f64)]) {
    let n = points.len() as f64;
    let (mx, my) =
        (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
    let sxx: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let sxy: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    if sxx > 0.0 {
        let slope = sxy / sxx;
        let intercept = my - slope * mx;
        dt.header("Schild plot: log(Dose ratio - 1) versus log[Antagonist]");
        dt.row("Schild slope", vec![num(slope)]);
        dt.row("pA2 (minus the X-intercept)", vec![num(intercept / slope)]);
        dt.row("Number of points", vec![int(points.len())]);
    }
}
