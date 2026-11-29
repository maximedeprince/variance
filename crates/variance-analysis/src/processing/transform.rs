//! Transforms of X and Y values: the usual functions, pharmacology and user-defined
//! equations, applied to raw or summary data.

use super::{choice_label, set_cell, summary_affine};
use crate::build::{num, txt, xy_table};
use crate::spec::{ParamKind, ParamSpec};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, ResultBook, ResultTab};
use variance_core::table::{Cell, CellValue, DataTable, YFormat};
use variance_expr::Program;
use variance_stats::descriptive::{mean, sd};
use variance_stats::random::Rng;
use variance_stats::rank::rank;
use variance_stats::special::norm_quantile;

// ------------------------------------------------------------------ transform
/// The Y functions offered, by key.
const FUNCTIONS: &[(&str, &str)] = &[
    ("none", "No transform"),
    ("y_k", "Y = Y * K"),
    ("y_plus_k", "Y = Y + K"),
    ("y_minus_k", "Y = Y - K"),
    ("y_div_k", "Y = Y / K"),
    ("y2", "Y = Y squared"),
    ("y_pow_k", "Y = Y ^ K"),
    ("log", "Y = log(Y)"),
    ("neglog", "Y = -1*log(Y)"),
    ("ln", "Y = ln(Y)"),
    ("log2", "Y = log2(Y)"),
    ("exp10", "Y = 10 ^ Y"),
    ("exp", "Y = e ^ Y"),
    ("exp2", "Y = 2 ^ Y"),
    ("inv", "Y = 1/Y"),
    ("sqrt", "Y = square root(Y)"),
    ("logit", "Y = logit(Y) = ln(Y/(1-Y))"),
    ("probit", "Y = probit(Y)"),
    ("rank", "Y = rank(Y) within each data set"),
    ("zscore", "Y = zscore(Y) within each data set"),
    ("sin", "Y = sin(Y)"),
    ("cos", "Y = cos(Y)"),
    ("tan", "Y = tan(Y)"),
    ("asin", "Y = arcsin(Y)"),
    ("abs", "Y = abs(Y)"),
    ("k_minus_y", "Y = K - Y"),
    ("k_div_y", "Y = K / Y"),
    ("round_k", "Y = round(Y, K decimals)"),
    ("random", "Y = Y + random Gaussian (SD = K)"),
    ("y_div_x", "Y = Y / X"),
    ("y_minus_x", "Y = Y - X"),
    ("y_plus_x", "Y = Y + X"),
    ("y_times_x", "Y = Y * X"),
    ("x_minus_y", "Y = X - Y"),
    ("user", "Custom: Y = expression of X, Y and K"),
];

/// The pharmacology transforms offered, by key.
const PHARMA: &[(&str, &str)] = &[
    ("none", "None"),
    ("eadie_hofstee", "Eadie-Hofstee (X = Y/X, Y = Y)"),
    ("hanes_woolf", "Hanes-Woolf (Y = X/Y)"),
    ("lineweaver_burk", "Lineweaver-Burk (X = 1/X, Y = 1/Y)"),
    ("log_log", "Log-log (X = log X, Y = log Y)"),
    ("scatchard", "Scatchard (X = Y, Y = Y/X)"),
    ("hill", "Hill (X = log X, Y = log(Y/(Ymax-Y)))"),
];

/// The options of the analysis *Transform*.
pub(super) fn transform_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "y_function",
            "Y transform",
            "Transform",
            ParamKind::Choice { default: "log", options: FUNCTIONS },
        ),
        ParamSpec::new(
            "k",
            "K",
            "Transform",
            ParamKind::Number { default: 1.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new("y_expr", "Custom Y function", "Transform", ParamKind::Text("Y = Y")),
        ParamSpec::new(
            "x_function",
            "X transform",
            "Transform",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No transform"),
                    ("log", "X = log(X)"),
                    ("ln", "X = ln(X)"),
                    ("inv", "X = 1/X"),
                    ("sqrt", "X = sqrt(X)"),
                    ("x_k", "X = X * K"),
                    ("x_plus_k", "X = X + K"),
                    ("user", "Custom X function"),
                ],
            },
        ),
        ParamSpec::new("x_expr", "Custom X function", "Transform", ParamKind::Text("X = X")),
        ParamSpec::new(
            "pharma",
            "Pharmacology transforms",
            "Pharmacology",
            ParamKind::Choice { default: "none", options: PHARMA },
        ),
        ParamSpec::new(
            "ymax",
            "Ymax (Hill plot)",
            "Pharmacology",
            ParamKind::Number { default: 100.0, min: -1e300, max: 1e300 },
        ),
        ParamSpec::new("interchange", "Swap X and Y", "Options", ParamKind::Bool(false)),
        ParamSpec::new(
            "each_replicate",
            "Transform each replicate (otherwise the mean)",
            "Options",
            ParamKind::Bool(true),
        ),
        ParamSpec::new(
            "seed",
            "Random seed (0 = automatic)",
            "Options",
            ParamKind::Integer { default: 0, min: 0, max: i64::MAX },
        ),
    ]
}

/// The Y function `f` applied to one value, with its X and the constant K.
fn apply_y(f: &str, y: f64, x: f64, k: f64, rng: &mut Rng, user: Option<&Program>) -> f64 {
    match f {
        "y_k" => y * k,
        "y_plus_k" => y + k,
        "y_minus_k" => y - k,
        "y_div_k" => y / k,
        "y2" => y * y,
        "y_pow_k" => y.powf(k),
        "log" => y.log10(),
        "neglog" => -y.log10(),
        "ln" => y.ln(),
        "log2" => y.log2(),
        "exp10" => 10f64.powf(y),
        "exp" => y.exp(),
        "exp2" => 2f64.powf(y),
        "inv" => 1.0 / y,
        "sqrt" => y.sqrt(),
        "logit" => (y / (1.0 - y)).ln(),
        "probit" => norm_quantile(y),
        "sin" => y.sin(),
        "cos" => y.cos(),
        "tan" => y.tan(),
        "asin" => y.asin(),
        "abs" => y.abs(),
        "k_minus_y" => k - y,
        "k_div_y" => k / y,
        "round_k" => {
            let m = 10f64.powi(k as i32);
            (y * m).round() / m
        }
        "random" => y + k * rng.normal(),
        "y_div_x" => y / x,
        "y_minus_x" => y - x,
        "y_plus_x" => y + x,
        "y_times_x" => y * x,
        "x_minus_y" => x - y,
        "user" => user.map_or(y, |p| p.eval(&[x, y, k], &[])),
        // "none" (and any unknown name) leaves Y unchanged.
        _ => y,
    }
}

/// The seed of the random Y function: the one entered, or the automatic seed of the sheet.
fn seed_of(input: &AnalysisInput<'_>) -> u64 {
    match input.params.usize("seed", 0) {
        0 => input.params.f64("auto_seed", 20_240_517.0) as u64,
        s => s as u64,
    }
}

/// Nonlinear function `g` (row, y) on a data set entered as mean and error: the mean becomes
/// g(mean), and, with `limits`, the error the limits g(mean − error) and g(mean + error).
/// The data set is rewritten as mean, upper limit, lower limit (N is not kept).
fn summary_limits(
    ds: &mut variance_core::table::DataSet,
    fmt: YFormat,
    n_rows: usize,
    mut g: impl FnMut(usize, f64) -> f64,
    limits: bool,
) {
    let mut cols = vec![vec![Cell::default(); n_rows]; 3];
    for r in 0..n_rows {
        let get = |s: usize| ds.subcolumns.get(s).and_then(|c| c.get(r)).and_then(Cell::num);
        let Some(m) = get(0) else { continue };
        let range = match fmt {
            YFormat::MeanSd | YFormat::MeanSdN | YFormat::MeanSem | YFormat::MeanSemN => {
                get(1).map(|e| (m - e, m + e))
            }
            YFormat::MeanCv | YFormat::MeanCvN => {
                get(1).map(|cv| (m - cv / 100.0 * m.abs(), m + cv / 100.0 * m.abs()))
            }
            YFormat::MeanPlusMinus => get(1).zip(get(2)).map(|(p, q)| (m - q, m + p)),
            YFormat::MeanUpperLower => get(2).zip(get(1)),
            YFormat::Replicates => None,
        };
        set_cell(&mut cols[0][r], g(r, m));
        if let Some((lo, hi)) = range.filter(|_| limits) {
            let (a, b) = (g(r, lo), g(r, hi));
            if a.is_finite() && b.is_finite() {
                set_cell(&mut cols[1][r], a.max(b));
                set_cell(&mut cols[2][r], a.min(b));
            }
        }
    }
    ds.subcolumns = cols;
}

/// Y of the pharmacology transforms (X is changed separately).
fn pharma_y(p: &str, y: f64, x: f64, ymax: f64) -> f64 {
    match p {
        "hanes_woolf" => x / y,
        "lineweaver_burk" => 1.0 / y,
        "log_log" => y.log10(),
        "scatchard" => y / x,
        "hill" => (y / (ymax - y)).log10(),
        _ => y,
    }
}

/// Runs the analysis *Transform*.
pub(super) fn run_transform(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let t = input.table;
    let transform = Transform::read(input)?;
    let mut warnings: Vec<String> = Vec::new();
    let mut rng = Rng::new(seed_of(input));
    let mut out = t.clone();
    out.datasets = input.datasets.iter().map(|&d| t.datasets[d].clone()).collect();
    if !input.params.bool("each_replicate", true) && t.subcolumns() > 1 && !t.is_summary_format() {
        replicate_means(input, &mut out);
    }
    let note = if t.is_summary_format() {
        transform.summary_data(input, &mut out, &mut rng)?
    } else {
        transform.raw_data(input, &mut out, &mut rng);
        None
    };
    if t.kind.has_x() {
        transform.x_values(input, &mut out);
    }
    if input.params.bool("interchange", false)
        && (!t.kind.has_x() || out.datasets.len() != 1 || out.subcolumns() != 1)
    {
        warnings.push(
            "X and Y were not interchanged: this needs an XY table with a single data set \
             and no replicates"
                .into(),
        );
    }
    Ok(ResultBook {
        tabs: vec![transform.settings_tab(input, note)],
        outputs: vec![OutputTable {
            name: format!("Transform of {}", input.input_name),
            table: out,
        }],
        warnings,
        ..Default::default()
    })
}

/// Replaces the replicates of each data set by their mean.
fn replicate_means(input: &AnalysisInput<'_>, out: &mut DataTable) {
    let t = input.table;
    for (i, &d) in input.datasets.iter().enumerate() {
        for r in 0..t.n_rows {
            let m = t.row_summary(d, r).map(|s| s.mean);
            out.datasets[i].subcolumns.truncate(1);
            out.datasets[i].subcolumns[0][r] = m.map_or_else(Cell::default, Cell::number);
        }
    }
    out.replicates = 1;
}

/// Y functions that change Y by a slope and an intercept, so that the error of a mean
/// follows them exactly.
const AFFINE_Y: &[&str] = &[
    "none",
    "y_k",
    "y_plus_k",
    "y_minus_k",
    "y_div_k",
    "k_minus_y",
    "y_div_x",
    "y_minus_x",
    "y_plus_x",
    "y_times_x",
    "x_minus_y",
    "random",
    "zscore",
];

/// The transform asked for: the Y and X functions with the constant K, or a pharmacology
/// transform, which replaces both functions.
struct Transform {
    k: f64,
    /// Name of the Y function (see `FUNCTIONS`).
    yf: String,
    /// Name of the X function.
    xf: String,
    /// Name of the pharmacology transform (see `PHARMA`), `"none"` without one.
    pharma: String,
    /// The user-defined Y function, compiled.
    y_user: Option<Program>,
    /// The user-defined X function, compiled.
    x_user: Option<Program>,
}

impl Transform {
    /// Reads the transform and compiles the user-defined functions, which may only use X,
    /// Y and K.
    fn read(input: &AnalysisInput<'_>) -> AnalysisResult<Self> {
        let k = input.params.f64("k", 1.0);
        let yf = input.params.str("y_function", "log").to_string();
        let xf = input.params.str("x_function", "none").to_string();
        let pharma = input.params.str("pharma", "none").to_string();
        let compile = |key: &str, target: &str| -> AnalysisResult<Option<Program>> {
            let src = input.params.str(key, "");
            Program::compile(src, &["X", "Y", "K"], target)
                .map(Some)
                .map_err(|e| input_err(format!("user-defined function: {e}")))
        };
        let y_user = if yf == "user" { compile("y_expr", "Y")? } else { None };
        let x_user = if xf == "user" { compile("x_expr", "X")? } else { None };
        for (p, what) in [(&y_user, "Y"), (&x_user, "X")] {
            if let Some(name) = p.as_ref().and_then(|p| p.parameters().first().cloned()) {
                return Err(input_err(format!(
                    "user-defined {what} function: unknown variable '{name}' (use X, Y and K)"
                )));
            }
        }
        Ok(Self { k, yf, xf, pharma, y_user, x_user })
    }

    /// Whether a pharmacology transform replaces the Y and X functions.
    fn pharma_on(&self) -> bool {
        self.pharma != "none"
    }

    /// Means and errors: the error follows the transform, exactly when it is affine, or
    /// else becomes the transformed limits of mean ± error. Returns the note that says so.
    ///
    /// # Errors
    ///
    /// The Eadie-Hofstee and Scatchard transforms need individual values.
    fn summary_data(
        &self,
        input: &AnalysisInput<'_>,
        out: &mut DataTable,
        rng: &mut Rng,
    ) -> AnalysisResult<Option<String>> {
        let t = input.table;
        let pharma_on = self.pharma_on();
        if matches!(self.pharma.as_str(), "eadie_hofstee" | "scatchard") {
            return Err(input_err(
                "Eadie-Hofstee and Scatchard transforms need individual values, not means and \
                 errors",
            ));
        }
        let fmt = t.y_format;
        let n_rows = out.n_rows;
        let ymax = input.params.f64("ymax", 100.0);
        let x_of = |r: usize| t.x_value(r).unwrap_or((r + 1) as f64);
        let affine = !pharma_on && AFFINE_Y.contains(&self.yf.as_str());
        for ds in &mut out.datasets {
            let means: Vec<f64> = (0..n_rows)
                .filter_map(|r| ds.subcolumns.first().and_then(|c| c[r].num()))
                .collect();
            let (mm, sdm) = (mean(&means), sd(&means));
            if affine {
                summary_affine(ds, fmt, n_rows, |r| {
                    self.affine_coefficients(x_of(r), (mm, sdm), rng)
                });
            } else {
                let ranks = rank(&means).ranks;
                let limits = pharma_on || self.yf != "rank";
                summary_limits(
                    ds,
                    fmt,
                    n_rows,
                    |r, y| {
                        let x = x_of(r);
                        if pharma_on {
                            pharma_y(&self.pharma, y, x, ymax)
                        } else if self.yf == "rank" {
                            means.iter().position(|&w| w == y).map_or(f64::NAN, |p| ranks[p])
                        } else {
                            apply_y(&self.yf, y, x, self.k, rng, self.y_user.as_ref())
                        }
                    },
                    limits,
                );
            }
        }
        if affine {
            return Ok(None);
        }
        out.y_format = YFormat::MeanUpperLower;
        Ok(Some(if !pharma_on && self.yf == "rank" {
            "Ranks of the means; the errors are not kept".into()
        } else {
            "Means transformed; errors converted to the transformed limits of mean ± error \
             (mean, upper and lower limits; N is not kept)"
                .into()
        }))
    }

    /// Slope and intercept of an affine Y function at X = `x`; `(mm, sdm)` are the mean and
    /// the SD of the means of the data set, for the z-score.
    fn affine_coefficients(&self, x: f64, (mm, sdm): (f64, f64), rng: &mut Rng) -> (f64, f64) {
        let k = self.k;
        match self.yf.as_str() {
            "y_k" => (k, 0.0),
            "y_plus_k" => (1.0, k),
            "y_minus_k" => (1.0, -k),
            "y_div_k" => (1.0 / k, 0.0),
            "k_minus_y" => (-1.0, k),
            "y_div_x" => (1.0 / x, 0.0),
            "y_minus_x" => (1.0, -x),
            "y_plus_x" => (1.0, x),
            "y_times_x" => (x, 0.0),
            "x_minus_y" => (-1.0, x),
            "random" => (1.0, k * rng.normal()),
            "zscore" => (1.0 / sdm, -mm / sdm),
            _ => (1.0, 0.0),
        }
    }

    /// Individual values: each value goes through the Y function, or through the Y part of
    /// the pharmacology transform.
    fn raw_data(&self, input: &AnalysisInput<'_>, out: &mut DataTable, rng: &mut Rng) {
        let t = input.table;
        let pharma_on = self.pharma_on();
        let ymax = input.params.f64("ymax", 100.0);
        // Column-wise statistics for rank/zscore.
        let col_stats: Vec<(Vec<f64>, f64, f64)> = out
            .datasets
            .iter()
            .map(|ds| {
                let vals: Vec<f64> = ds.subcolumns.iter().flatten().filter_map(Cell::num).collect();
                (vals.clone(), mean(&vals), sd(&vals))
            })
            .collect();
        let n_rows = out.n_rows;
        for (di, ds) in out.datasets.iter_mut().enumerate() {
            for sc in &mut ds.subcolumns {
                for r in 0..n_rows {
                    let Some(y) = sc[r].num() else { continue };
                    let x = t.x_value(r).unwrap_or((r + 1) as f64);
                    let v = if pharma_on {
                        y
                    } else {
                        match self.yf.as_str() {
                            "rank" => {
                                let ranks = rank(&col_stats[di].0).ranks;
                                let pos = col_stats[di].0.iter().position(|&w| w == y).unwrap_or(0);
                                ranks[pos]
                            }
                            "zscore" => (y - col_stats[di].1) / col_stats[di].2,
                            _ => apply_y(&self.yf, y, x, self.k, rng, self.y_user.as_ref()),
                        }
                    };
                    let v = pharma_y(&self.pharma, v, x, ymax);
                    sc[r].value =
                        if v.is_finite() { CellValue::Number(v) } else { CellValue::Empty };
                }
            }
        }
    }

    /// X values: the X function, or the X part of the pharmacology transform. The
    /// Eadie-Hofstee and Scatchard transforms then rebuild the table, and X and Y are
    /// interchanged when asked (a single data set without replicates).
    fn x_values(&self, input: &AnalysisInput<'_>, out: &mut DataTable) {
        let t = input.table;
        let k = self.k;
        for r in 0..out.n_rows {
            let Some(x) = t.x_value(r) else { continue };
            let mut nx = if self.pharma_on() {
                x
            } else {
                match self.xf.as_str() {
                    "log" => x.log10(),
                    "ln" => x.ln(),
                    "inv" => 1.0 / x,
                    "sqrt" => x.sqrt(),
                    "x_k" => x * k,
                    "x_plus_k" => x + k,
                    "user" => self.x_user.as_ref().map_or(x, |p| p.eval(&[x, f64::NAN, k], &[])),
                    _ => x,
                }
            };
            nx = match self.pharma.as_str() {
                "lineweaver_burk" => 1.0 / x,
                "log_log" | "hill" => x.log10(),
                _ => nx,
            };
            out.x[r] = if nx.is_finite() { Cell::number(nx) } else { Cell::default() };
        }
        if matches!(self.pharma.as_str(), "eadie_hofstee" | "scatchard") {
            *out = self.eadie_scatchard_table(input);
        }
        if input.params.bool("interchange", false)
            && out.datasets.len() == 1
            && out.subcolumns() == 1
        {
            for r in 0..out.n_rows {
                let x = std::mem::take(&mut out.x[r]);
                let y = std::mem::replace(&mut out.datasets[0].subcolumns[0][r], x);
                out.x[r] = y;
            }
        }
    }

    /// Eadie-Hofstee (Y against Y/X) or Scatchard (Y/X against Y) table: X becomes a
    /// function of Y, so each value gets its own row, in the column of its data set.
    fn eadie_scatchard_table(&self, input: &AnalysisInput<'_>) -> DataTable {
        let t = input.table;
        let each = input.params.bool("each_replicate", true);
        let mut xs = Vec::new();
        let mut cols: Vec<(String, Vec<f64>)> =
            input.datasets.iter().map(|&d| (t.datasets[d].title.clone(), Vec::new())).collect();
        for (i, &d) in input.datasets.iter().enumerate() {
            for r in 0..t.n_rows {
                let Some(x) = t.x_value(r) else { continue };
                let ys: Vec<f64> = if each {
                    t.datasets[d].subcolumns.iter().filter_map(|c| c[r].num()).collect()
                } else {
                    crate::input::row_value(t, d, r).into_iter().collect()
                };
                for y in ys {
                    let (nx, ny) =
                        if self.pharma == "eadie_hofstee" { (y / x, y) } else { (y, y / x) };
                    if !nx.is_finite() || !ny.is_finite() {
                        continue;
                    }
                    xs.push(nx);
                    for (j, c) in cols.iter_mut().enumerate() {
                        c.1.push(if j == i { ny } else { f64::NAN });
                    }
                }
            }
        }
        xy_table(if self.pharma == "eadie_hofstee" { "Y/X" } else { "Y" }, &xs, &cols)
    }

    /// The tab that recalls the transform applied, with the note on the errors of means.
    fn settings_tab(&self, input: &AnalysisInput<'_>, note: Option<String>) -> ResultTab {
        let specs = transform_params();
        let mut tab = ResultTab::new("Transform", vec!["Value".into()]);
        if self.pharma_on() {
            tab.row(
                "Pharmacology transform",
                vec![txt(choice_label(&specs, "pharma", &self.pharma))],
            );
            if self.pharma == "hill" {
                tab.row("Ymax", vec![num(input.params.f64("ymax", 100.0))]);
            }
            tab.row(
                "Note",
                vec![txt("The Y and X functions are not applied with a pharmacology transform")],
            );
        } else {
            tab.row("Y function", vec![txt(choice_label(&specs, "y_function", &self.yf))]);
            tab.row("X function", vec![txt(choice_label(&specs, "x_function", &self.xf))]);
            tab.row("K", vec![num(self.k)]);
        }
        if let Some(n) = note {
            tab.row("Note", vec![txt(n)]);
        }
        tab
    }
}
