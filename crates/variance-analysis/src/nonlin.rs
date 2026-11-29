//! Nonlinear regression (curve fitting) and interpolation from a standard curve.
//!
//! [`run_nonlin`] reads the data sets and the options, builds one fitting problem per group
//! of data sets (all of them together when a parameter is shared), fits them, then builds
//! the results from the fitted regression ([`Fitted`]): the main results tab (`main_tab`),
//! the curves, the interpolated values and the residuals (`curves`), the comparisons of
//! models and of data sets (`comparisons`), and the outputs chosen in the Output tab
//! (`outputs`).

use crate::equations::rule_values;
use crate::input::{XySet, xy_sets};
use crate::spec::read_confidence;
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::ResultBook;
use variance_stats::nonlin::{self, FitMethod, FitOptions, ParamRef, Weighting};
use variance_stats::outliers::rout_flags;

mod comparisons;
mod curves;
mod diagnostics;
mod main_tab;
mod model;
mod outputs;
mod params;
mod problem;

pub(crate) use model::{DEFAULT_EQUATION, Model, generic_rule, resolve_model};
use model::{Rule, data_constant, initial_value, parse_rules};
use outputs::outputs;
use params::options;
pub(crate) use params::params;
use problem::{GroupFit, build_problem};

/// Resolved parameter mapping of one fitting group for external exporters (e.g. R script).
#[derive(Debug, Clone)]
pub struct NonlinGroupInfo {
    /// Indices into the filtered data sets belonging to this group.
    pub sets: Vec<usize>,
    /// For each data set in `sets`, for each equation parameter: `Ok(free_idx)` or `Err(fixed)`.
    pub mapping: Vec<Vec<Result<usize, f64>>>,
    /// Documented starting values of the free parameters.
    pub initial: Vec<f64>,
    /// Lower and upper bounds of the free parameters.
    pub bounds: Vec<(f64, f64)>,
}

/// Resolved nonlinear-regression setup (equation, filtered data sets, and per-group starting
/// values and constraints) for external exporters.
pub struct NonlinInfo {
    /// Parsed equation (explicit, implicit, or differential).
    pub eq: variance_expr::Equation,
    /// Human-readable equation name.
    pub name: String,
    /// Parameter names in equation order.
    pub param_names: Vec<String>,
    /// Data sets analysed (filtered by X range).
    pub sets: Vec<XySet>,
    /// Fitting groups (one per data set unless parameters are shared).
    pub groups: Vec<NonlinGroupInfo>,
}

/// Resolves the nonlinear-regression equation, filtered XY sets, constraints, and documented
/// starting values without duplicating model parsing.
pub(crate) fn inspect_nonlin(input: &AnalysisInput<'_>) -> AnalysisResult<NonlinInfo> {
    let model = resolve_model(input, "equation", "custom_equation")?;
    let rmin = variance_core::table::parse_number(input.params.str("range_min", ""))
        .unwrap_or(f64::NEG_INFINITY);
    let rmax = variance_core::table::parse_number(input.params.str("range_max", ""))
        .unwrap_or(f64::INFINITY);
    let xy = data_sets(input, rmin, rmax)?;
    let names: Vec<String> = model.eq.parameters().to_vec();
    let rules = parse_rules(&model, input.params.str("constraints", ""), false)?;
    let overrides = input.params.str("initial", "").to_string();
    let fitted = Fitted {
        input,
        model,
        confidence: read_confidence(input.params),
        opts: options(input),
        no_fit: input.params.str("method", "ls") == "none",
        outlier_mode: input.params.str("outliers", "none"),
        rules,
        overrides,
        names: names.clone(),
        rmin,
        rmax,
        xy: xy.clone(),
        xy_fit: Vec::new(),
        fits: Vec::new(),
        outlier_flags: Vec::new(),
    };
    let fits = fitted.group_fits()?;
    let groups = fits
        .into_iter()
        .map(|g| NonlinGroupInfo {
            sets: g.sets,
            mapping: g
                .mapping
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|pr| match pr {
                            ParamRef::Free(i) => Ok(i),
                            ParamRef::Fixed(v) => Err(v),
                        })
                        .collect()
                })
                .collect(),
            initial: g.initial,
            bounds: g.bounds,
        })
        .collect();
    Ok(NonlinInfo {
        eq: fitted.model.eq,
        name: fitted.model.name,
        param_names: names,
        sets: xy,
        groups,
    })
}

/// Runs the analyses *Nonlinear Regression* and *Standard Curve Interpolation*.
pub(crate) fn run_nonlin(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let (fitted, warnings) = Fitted::new(input)?;
    let mut book = ResultBook { tabs: vec![fitted.main_tab()], warnings, ..Default::default() };
    fitted.add_curves(&mut book);
    if let Some(tab) = fitted.interpolation_tab() {
        book.tabs.push(tab);
    }
    if let Some(tab) = fitted.model_comparison_tab()? {
        book.tabs.push(tab);
    }
    if let Some(tab) = fitted.data_set_comparison_tab() {
        book.tabs.push(tab);
    }
    if let Some(table) = fitted.residuals_output() {
        book.outputs.push(table);
    }
    outputs(&mut book, input, &fitted.titles(), fitted.confidence);
    Ok(book)
}

/// A nonlinear regression after its fits: the data, the model, the options and the fitted
/// groups of data sets, from which every part of the results is built.
struct Fitted<'a> {
    input: &'a AnalysisInput<'a>,
    model: Model,
    confidence: f64,
    opts: FitOptions,
    /// The method "No fit": the curves of the initial values only.
    no_fit: bool,
    /// What happens to outliers: `none`, `flag` or `eliminate`.
    outlier_mode: &'a str,
    rules: Vec<Rule>,
    /// Initial values typed by the user, one `name = value` per line.
    overrides: String,
    /// Names of the parameters of the equation.
    names: Vec<String>,
    /// Range of X analysed (infinite when not set).
    rmin: f64,
    rmax: f64,
    /// The data sets, within the range of X.
    xy: Vec<XySet>,
    /// The data actually fitted: without the outliers when they are eliminated.
    xy_fit: Vec<XySet>,
    fits: Vec<GroupFit>,
    /// Outliers flagged by ROUT: `outlier_flags[group][data set of the group][point]`.
    outlier_flags: Vec<Vec<Vec<bool>>>,
}

impl<'a> Fitted<'a> {
    /// Reads the data and the options, then fits every group of data sets. Returns the
    /// regression and the warnings of the fits that failed.
    fn new(input: &'a AnalysisInput<'a>) -> AnalysisResult<(Self, Vec<String>)> {
        let model = resolve_model(input, "equation", "custom_equation")?;
        let confidence = read_confidence(input.params);
        let rmin = variance_core::table::parse_number(input.params.str("range_min", ""))
            .unwrap_or(f64::NEG_INFINITY);
        let rmax = variance_core::table::parse_number(input.params.str("range_max", ""))
            .unwrap_or(f64::INFINITY);
        let xy = data_sets(input, rmin, rmax)?;
        let names: Vec<String> = model.eq.parameters().to_vec();
        let rules = parse_rules(&model, input.params.str("constraints", ""), false)?;
        let overrides = input.params.str("initial", "").to_string();
        let opts = options(input);
        if opts.weighting == Weighting::InvSd2
            && let Some(s) = xy.iter().find(|s| s.sd.iter().any(|v| !v.is_finite() || *v <= 0.0))
        {
            return Err(input_err(format!(
                "weighting by 1/SD² needs an SD greater than 0 for every point, and '{}' has a \
                     point without one (enter replicates, or mean and SD)",
                s.name
            )));
        }
        let mut fitted = Fitted {
            input,
            model,
            confidence,
            opts,
            no_fit: input.params.str("method", "ls") == "none",
            outlier_mode: input.params.str("outliers", "none"),
            rules,
            overrides,
            names,
            rmin,
            rmax,
            xy,
            xy_fit: Vec::new(),
            fits: Vec::new(),
            outlier_flags: Vec::new(),
        };
        fitted.fits = fitted.group_fits()?;
        let warnings = fitted.fit_groups();
        fitted.xy_fit = fitted.fitted_data();
        Ok((fitted, warnings))
    }

    /// One fitting problem per group of data sets: all of them together when a parameter is
    /// shared (a global fit), otherwise one per data set. Each parameter of each data set is
    /// mapped to a free parameter (with its initial value and bounds) or to a fixed value.
    fn group_fits(&self) -> AnalysisResult<Vec<GroupFit>> {
        let (model, xy, rules) = (&self.model, &self.xy, &self.rules);
        let any_shared = rules.iter().any(|r| r.shared);
        let groups_sets: Vec<Vec<usize>> = if any_shared {
            vec![(0..xy.len()).collect()]
        } else {
            (0..xy.len()).map(|i| vec![i]).collect()
        };
        let mut fits: Vec<GroupFit> = Vec::new();
        for sets in groups_sets {
            let mut initial = Vec::new();
            let mut bounds = Vec::new();
            let mut shared_idx: Vec<Option<usize>> = vec![None; self.names.len()];
            let mut mapping = Vec::new();
            for &s in &sets {
                let set = &xy[s];
                let values = rule_values(&set.x, &set.y);
                let mut m = Vec::new();
                for (j, name) in self.names.iter().enumerate() {
                    let r = &rules[j];
                    if r.column_title {
                        let v = variance_core::table::parse_number(&set.name).ok_or_else(|| input_err(format!("parameter {name} must come from the column title, but '{}' is not a number", set.name)))?;
                        m.push(ParamRef::Fixed(v));
                    } else if let Some(v) = r.fixed {
                        m.push(ParamRef::Fixed(v));
                    } else if let Some(rule) = r.fixed_from_data {
                        m.push(ParamRef::Fixed(data_constant(rule, &values)));
                    } else if r.shared {
                        let idx = *shared_idx[j].get_or_insert_with(|| {
                            initial.push(
                                initial_value(model, name, &self.overrides, &values)
                                    .clamp(r.lo, r.hi),
                            );
                            bounds.push((r.lo, r.hi));
                            initial.len() - 1
                        });
                        m.push(ParamRef::Free(idx));
                    } else {
                        initial.push(
                            initial_value(model, name, &self.overrides, &values).clamp(r.lo, r.hi),
                        );
                        bounds.push((r.lo, r.hi));
                        m.push(ParamRef::Free(initial.len() - 1));
                    }
                }
                mapping.push(m);
            }
            fits.push(GroupFit {
                sets,
                mapping,
                result: None,
                initial,
                bounds,
                profile: Vec::new(),
            });
        }
        Ok(fits)
    }

    /// Fits every group, after flagging its outliers by ROUT on a robust fit when asked, with
    /// the profile-likelihood intervals of the parameters. Fills `outlier_flags` and returns
    /// the warnings of the fits that failed.
    fn fit_groups(&mut self) -> Vec<String> {
        let input = self.input;
        let q = input.params.f64("rout_q", 1.0) / 100.0;
        let mut outlier_flags: Vec<Vec<Vec<bool>>> = Vec::new();
        let mut warnings = Vec::new();
        let (model, xy, opts) = (&self.model, &self.xy, self.opts);
        for g in &mut self.fits {
            let mut flags: Vec<Vec<bool>> =
                g.sets.iter().map(|&s| vec![false; xy[s].x.len()]).collect();
            if self.no_fit {
                outlier_flags.push(flags);
                continue;
            }
            if self.outlier_mode != "none" {
                let problem = build_problem(model, xy, g, None);
                let robust_opts = FitOptions { method: FitMethod::Robust, ..opts };
                if let Ok(rf) = nonlin::fit(&problem, &robust_opts) {
                    let all: Vec<f64> = rf.residuals.iter().flatten().copied().collect();
                    let fl = rout_flags(&all, g.initial.len(), q);
                    let mut k = 0;
                    for f in &mut flags {
                        for v in f.iter_mut() {
                            *v = fl[k];
                            k += 1;
                        }
                    }
                }
            }
            let use_flags = (self.outlier_mode == "eliminate").then_some(flags.as_slice());
            let problem = build_problem(model, xy, g, use_flags);
            match nonlin::fit(&problem, &opts) {
                Ok(r) => {
                    if input.params.str("ci_method", "profile") == "profile" && r.df > 0.0 {
                        g.profile = (0..r.params.len())
                            .map(|i| nonlin::profile_ci(&problem, &opts, &r, i, self.confidence))
                            .collect();
                    }
                    g.result = Some(r);
                }
                Err(e) => warnings.push(format!(
                    "{}: {e}",
                    g.sets.iter().map(|&s| xy[s].name.clone()).collect::<Vec<_>>().join(", ")
                )),
            }
            outlier_flags.push(flags);
        }
        self.outlier_flags = outlier_flags;
        warnings
    }

    /// The data actually fitted: the data sets without their outliers when they are
    /// eliminated.
    fn fitted_data(&self) -> Vec<XySet> {
        self.xy
            .iter()
            .enumerate()
            .map(|(s, set)| {
                let (gi, k) = self.locate(s);
                let flags = self.outlier_flags.get(gi).map(|f| &f[k]);
                let Some(fl) = flags.filter(|_| self.outlier_mode == "eliminate") else {
                    return set.clone();
                };
                let keep: Vec<usize> = (0..set.x.len()).filter(|&i| !fl[i]).collect();
                XySet {
                    x: keep.iter().map(|&i| set.x[i]).collect(),
                    y: keep.iter().map(|&i| set.y[i]).collect(),
                    sd: keep.iter().map(|&i| set.sd[i]).collect(),
                    rows: keep.iter().map(|&i| set.rows[i]).collect(),
                    ..set.clone()
                }
            })
            .collect()
    }

    /// The group that fits data set `s`, and the position of the data set in that group.
    fn locate(&self, s: usize) -> (usize, usize) {
        for (gi, g) in self.fits.iter().enumerate() {
            if let Some(k) = g.sets.iter().position(|&x| x == s) {
                return (gi, k);
            }
        }
        (0, 0)
    }

    /// Number of outliers flagged in data set `k` of group `gi`.
    fn outlier_count(&self, gi: usize, k: usize) -> usize {
        self.outlier_flags.get(gi).map_or(0, |f| f[k].iter().filter(|b| **b).count())
    }

    /// The titles of the data sets: the columns of the results.
    fn titles(&self) -> Vec<String> {
        self.xy.iter().map(|s| s.name.clone()).collect()
    }
}

/// The data sets analysed, without the points outside the range of X `[rmin, rmax]`.
fn data_sets(input: &AnalysisInput<'_>, rmin: f64, rmax: f64) -> AnalysisResult<Vec<XySet>> {
    let means = input.params.str("replicates", "each") == "mean";
    let mut xy = xy_sets(input.table, &input.datasets, means);
    for s in &mut xy {
        let keep: Vec<usize> =
            (0..s.x.len()).filter(|&i| s.x[i] >= rmin && s.x[i] <= rmax).collect();
        s.x = keep.iter().map(|&i| s.x[i]).collect();
        s.y = keep.iter().map(|&i| s.y[i]).collect();
        s.sd = keep.iter().map(|&i| s.sd[i]).collect();
        s.rows = keep.iter().map(|&i| s.rows[i]).collect();
    }
    xy.retain(|s| !s.x.is_empty());
    if xy.is_empty() {
        return Err(input_err("no XY data to fit"));
    }
    Ok(xy)
}
