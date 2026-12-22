//! Partial correlation (Pearson or Spearman) between two variables while adjusting linearly
//! for one or more control variables, side by side with the simple (zero-order) correlation
//! and a residuals scatter plot.

use crate::build::{ci, ci_label, int, num, p, significant, stars, txt, xy_table};
use crate::input::{dataset_param, is_categorical, mv_numeric};
use crate::narrative::Narrative;
use crate::spec::{
    ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence, read_output, read_tail,
    tail_param,
};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::format::format_sig;
use variance_core::results::{Curve, OutputTable, ResultBook, ResultTab, ResultValue};
use variance_core::table::VariableType;
use variance_stats::correlation::{PartialCorrelation, partial_correlation};

/// The options of the analysis *Partial Correlation*.
pub(super) fn partial_corr_params() -> Vec<ParamSpec> {
    let (vars, opts) = ("Variables", "Options");
    vec![
        ParamSpec::new("x", "First variable (X)", vars, ParamKind::Dataset(0)),
        ParamSpec::new("y", "Second variable (Y)", vars, ParamKind::Dataset(1)),
        ParamSpec {
            help: "Leave empty to adjust for every other numeric variable of the table.",
            ..ParamSpec::new("controls", "Control variables (Z)", vars, ParamKind::Datasets)
        },
        ParamSpec::new(
            "method",
            "Correlation coefficient",
            opts,
            ParamKind::Choice {
                default: "pearson",
                options: &[("pearson", "Pearson (linear)"), ("spearman", "Spearman (on ranks)")],
            },
        ),
        tail_param(),
        confidence_param(),
        alpha_param(),
    ]
}

/// Resolves the indices of `(x, y, controls)` from the table and parameters.
fn resolve_columns(input: &AnalysisInput<'_>) -> AnalysisResult<(usize, usize, Vec<usize>)> {
    let t = input.table;
    let x_col = dataset_param(input, "x", 0);
    let y_col = dataset_param(input, "y", 1);
    if x_col >= t.datasets.len() || y_col >= t.datasets.len() {
        return Err(input_err("choose two variables (X and Y)"));
    }
    if x_col == y_col {
        return Err(input_err("X and Y must be two different variables"));
    }
    let is_numeric = |d: usize| {
        d < t.datasets.len() && !is_categorical(t, d) && t.variable_type(d) != VariableType::Label
    };
    if !is_numeric(x_col) || !is_numeric(y_col) {
        return Err(input_err("X and Y must be continuous (numeric) variables"));
    }

    let explicit = input.params.numbers("controls");
    let raw_controls: Vec<usize> = if explicit.is_empty() {
        input
            .datasets
            .iter()
            .copied()
            .filter(|&d| d != x_col && d != y_col && is_numeric(d))
            .collect()
    } else {
        let mut seen = Vec::new();
        for v in explicit {
            let d = v as usize;
            if d >= t.datasets.len() {
                continue;
            }
            if d == x_col || d == y_col {
                return Err(input_err("a control variable cannot be X or Y"));
            }
            if !is_numeric(d) {
                return Err(input_err("control variables must be continuous (numeric) variables"));
            }
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen
    };
    if raw_controls.is_empty() {
        return Err(input_err("partial correlation needs at least one control variable"));
    }
    Ok((x_col, y_col, raw_controls))
}

/// Runs the analysis *Partial Correlation*.
pub(super) fn run_partial_corr(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let (x_col, y_col, control_cols) = resolve_columns(input)?;
    let use_spearman = input.params.str("method", "pearson") == "spearman";
    let tail = read_tail(input.params);
    let conf = read_confidence(input.params);
    let alpha = input.params.f64("alpha", 0.05);

    let x_vec = mv_numeric(t, x_col);
    let y_vec = mv_numeric(t, y_col);
    let z_vecs: Vec<Vec<f64>> = control_cols.iter().map(|&c| mv_numeric(t, c)).collect();
    let z_slices: Vec<&[f64]> = z_vecs.iter().map(Vec::as_slice).collect();

    let total_rows = t.used_rows();
    let res = partial_correlation(&x_vec, &y_vec, &z_slices, use_spearman, tail, conf)?;
    let dropped_rows = total_rows.saturating_sub(res.n);

    let x_name = t.datasets[x_col].title.clone();
    let y_name = t.datasets[y_col].title.clone();
    let z_names: Vec<String> = control_cols.iter().map(|&c| t.datasets[c].title.clone()).collect();

    let tab =
        summary_tab(&res, &x_name, &y_name, &z_names, use_spearman, conf, alpha, dropped_rows);
    let (res_table, fit_curve) = residuals_output(&res, &x_name, &y_name, use_spearman);
    let mut book = ResultBook {
        tabs: vec![tab],
        outputs: vec![OutputTable { name: "Residuals plot".into(), table: res_table }],
        curves: vec![fit_curve],
        ..Default::default()
    };
    book.tabs.extend(partial_story(input, &res, &x_name, &y_name, &z_names, use_spearman, conf));
    Ok(book)
}

/// Main summary tab placing the partial and simple (zero-order) correlations side by side.
#[expect(clippy::too_many_arguments, reason = "display metadata for the summary tab")]
fn summary_tab(
    res: &PartialCorrelation,
    x_name: &str,
    y_name: &str,
    z_names: &[String],
    use_spearman: bool,
    conf: f64,
    alpha: f64,
    dropped_rows: usize,
) -> ResultTab {
    let mut tab =
        ResultTab::new("Partial correlation", vec!["Partial".into(), "Simple (zero-order)".into()]);
    tab.header("Variables");
    tab.row("Variable X", vec![txt(x_name), ResultValue::Empty]);
    tab.row("Variable Y", vec![txt(y_name), ResultValue::Empty]);
    tab.row("Control variables", vec![txt(z_names.join(", ")), ResultValue::Empty]);
    tab.row(
        "Method",
        vec![txt(if use_spearman { "Spearman (on ranks)" } else { "Pearson" }), ResultValue::Empty],
    );

    tab.header("Correlation");
    let sym = if use_spearman { "rs" } else { "r" };
    tab.row(sym, vec![num(res.r), num(res.simple.r)]);
    tab.row(ci_label(conf), vec![ci(res.ci), ci(res.simple.ci)]);
    tab.row("R squared", vec![num(res.r_squared), num(res.simple.r_squared)]);
    tab.row("t", vec![num(res.t), num(res.simple.t)]);
    tab.row("df", vec![num(res.df), num(res.simple.n as f64 - 2.0)]);
    tab.row("P value", vec![p(res.p), p(res.simple.p)]);
    tab.row("Significance code", vec![stars(res.p), stars(res.simple.p)]);
    tab.row(
        format!("Significant correlation (alpha={alpha})?"),
        vec![significant(res.p, alpha), significant(res.simple.p, alpha)],
    );

    tab.header("Data");
    tab.row("Complete rows", vec![int(res.n), int(res.simple.n)]);
    tab.row("Rows left out (missing values)", vec![int(dropped_rows), ResultValue::Empty]);
    tab.row("Independent control variables", vec![int(res.rank_controls), ResultValue::Empty]);
    tab.row(
        "Collinear or constant controls dropped",
        vec![int(res.dropped_controls), ResultValue::Empty],
    );
    tab
}

/// Residuals XY scatter table (`rx` vs `ry`) and linear regression line through the origin.
fn residuals_output(
    res: &PartialCorrelation,
    x_name: &str,
    y_name: &str,
    use_spearman: bool,
) -> (variance_core::table::DataTable, Curve) {
    let suffix = if use_spearman { " (rank residuals)" } else { " (residuals)" };
    let table = xy_table(
        &format!("{x_name}{suffix}"),
        &res.residuals_x,
        &[(format!("{y_name}{suffix}"), res.residuals_y.clone())],
    );
    let sxx: f64 = res.residuals_x.iter().map(|v| v * v).sum();
    let sxy: f64 = res.residuals_x.iter().zip(&res.residuals_y).map(|(a, b)| a * b).sum();
    let slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let lo = res.residuals_x.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = res.residuals_x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let line = Curve {
        name: "Linear fit of residuals".into(),
        dataset: None,
        points: vec![(lo, slope * lo), (hi, slope * hi)],
        on_output: Some(0),
        ..Default::default()
    };
    (table, line)
}

/// Narrative results comparing the partial and simple correlations.
fn partial_story(
    input: &AnalysisInput<'_>,
    res: &PartialCorrelation,
    x_name: &str,
    y_name: &str,
    z_names: &[String],
    use_spearman: bool,
    conf: f64,
) -> Option<ResultTab> {
    let mut n = Narrative::new(input.params);
    let (digits, p_style) = read_output(input.params);
    let level = ci_label(conf).replace(" CI", " confidence interval");
    let method = if use_spearman { "Spearman" } else { "Pearson" };
    let sym = if use_spearman { "rs" } else { "r" };
    let controls = z_names.join(", ");
    n.question(format!(
        "Are {x_name} and {y_name} still correlated after adjusting for {controls}? \
         ({method} partial correlation)"
    ));
    let part =
        crate::narrative::with_interval(res.r, Some((res.ci.lower, res.ci.upper)), &level, digits);
    let simp = crate::narrative::with_interval(
        res.simple.r,
        Some((res.simple.ci.lower, res.simple.ci.upper)),
        &level,
        digits,
    );
    n.say(format!(
        "Adjusted for {controls}, partial {sym} = {part} (R squared = {}, df = {}).",
        format_sig(res.r_squared, digits),
        format_sig(res.df, digits),
    ));
    n.say(format!(
        "Without adjustment on the same {} complete rows, simple {sym} = {simp} ({}).",
        res.n,
        variance_core::format::format_p_after("P = ", res.simple.p, p_style)
    ));
    if res.dropped_controls > 0 {
        n.say(format!(
            "{} control variable(s) were collinear or constant and dropped from the adjustment \
             ({} independent control(s) retained).",
            res.dropped_controls, res.rank_controls
        ));
    }
    n.test(
        res.p,
        "the two variables were uncorrelated after adjusting for the control variables",
        "a partial correlation at least this strong",
        "The partial correlation is",
    );
    n.finish()
}
