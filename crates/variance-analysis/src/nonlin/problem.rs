//! The fitting problems: data sets fitted together (a global fit when parameters are
//! shared), with the mapping of each data set's parameters to free or fixed values.

use super::{Model, Rule, data_constant, initial_value};
use crate::equations::rule_values;
use crate::input::XySet;
use crate::{AnalysisResult, input_err};
use variance_stats::nonlin::{FitResult, FitSet, ParamRef, Problem, Weighting};

/// One fitted group (data sets fitted together).
pub(super) struct GroupFit {
    pub(super) sets: Vec<usize>, // indices into `xy`
    pub(super) mapping: Vec<Vec<ParamRef>>,
    pub(super) result: Option<FitResult>,
    pub(super) initial: Vec<f64>,
    pub(super) bounds: Vec<(f64, f64)>,
    pub(super) profile: Vec<(Option<f64>, Option<f64>)>,
}

impl GroupFit {
    /// Value of parameter `j` of the `k`-th data set of the group, with the index of the free
    /// parameter it is: the fitted value (the initial one when the fit failed), or the fixed
    /// value (no index).
    pub(super) fn param(&self, k: usize, j: usize) -> (Option<usize>, f64) {
        match self.mapping[k][j] {
            ParamRef::Fixed(v) => (None, v),
            ParamRef::Free(i) => {
                (Some(i), self.result.as_ref().map_or(self.initial[i], |r| r.params[i]))
            }
        }
    }
}

/// Weight of a point, as in the fit: `fit` is the fitted Y, `sd` the SD of the point (NaN
/// when unknown, which gives NaN with weighting by 1/SD²).
pub(super) fn point_weight(w: Weighting, x: f64, fit: f64, sd: f64) -> f64 {
    match w {
        Weighting::None => 1.0,
        Weighting::RelativeY2 => 1.0 / (fit * fit),
        Weighting::PowerY(k) => 1.0 / fit.abs().powf(k),
        Weighting::InvX => 1.0 / x.abs(),
        Weighting::InvX2 => 1.0 / (x * x),
        Weighting::InvSd2 => 1.0 / (sd * sd),
    }
}

/// Problem of `model` on `sets` (the data actually fitted), with the constraints and initial
/// values of the analysis; parameter `j` is shared by all the data sets when `share[j]`.
pub(super) fn problem_for<'a>(
    model: &'a Model,
    rules: &[Rule],
    overrides: &str,
    sets: &[&XySet],
    share: &[bool],
) -> AnalysisResult<Problem<'a>> {
    let names = model.eq.parameters();
    let x_all: Vec<f64> = sets.iter().flat_map(|s| s.x.iter().copied()).collect();
    let y_all: Vec<f64> = sets.iter().flat_map(|s| s.y.iter().copied()).collect();
    let pooled = rule_values(&x_all, &y_all);
    let mut initial = Vec::new();
    let mut bounds = Vec::new();
    let mut shared_idx: Vec<Option<usize>> = vec![None; names.len()];
    let mut mapping = Vec::new();
    for set in sets {
        let values = rule_values(&set.x, &set.y);
        let mut m = Vec::new();
        for (j, name) in names.iter().enumerate() {
            let r = &rules[j];
            if r.column_title {
                let v = variance_core::table::parse_number(&set.name).ok_or_else(|| {
                    input_err(format!(
                        "parameter {name} must come from the column title, but '{}' is not a number",
                        set.name
                    ))
                })?;
                m.push(ParamRef::Fixed(v));
            } else if let Some(v) = r.fixed {
                m.push(ParamRef::Fixed(v));
            } else if let Some(rule) = r.fixed_from_data {
                m.push(ParamRef::Fixed(data_constant(rule, &values)));
            } else if share[j] {
                let idx = *shared_idx[j].get_or_insert_with(|| {
                    initial.push(initial_value(model, name, overrides, &pooled).clamp(r.lo, r.hi));
                    bounds.push((r.lo, r.hi));
                    initial.len() - 1
                });
                m.push(ParamRef::Free(idx));
            } else {
                initial.push(initial_value(model, name, overrides, &values).clamp(r.lo, r.hi));
                bounds.push((r.lo, r.hi));
                m.push(ParamRef::Free(initial.len() - 1));
            }
        }
        mapping.push(m);
    }
    Ok(Problem {
        model: &model.eq,
        sets: sets
            .iter()
            .map(|s| FitSet { x: s.x.clone(), y: s.y.clone(), sd: Some(s.sd.clone()) })
            .collect(),
        mapping,
        initial,
        bounds,
    })
}

/// The fitting problem of a group of data sets fitted together, without the points flagged as
/// outliers (`flags`).
pub(super) fn build_problem<'a>(
    model: &'a Model,
    xy: &[XySet],
    g: &GroupFit,
    flags: Option<&[Vec<bool>]>,
) -> Problem<'a> {
    Problem {
        model: &model.eq,
        sets: g
            .sets
            .iter()
            .enumerate()
            .map(|(k, &s)| {
                let set = &xy[s];
                let keep: Vec<usize> =
                    (0..set.x.len()).filter(|&i| flags.is_none_or(|f| !f[k][i])).collect();
                FitSet {
                    x: keep.iter().map(|&i| set.x[i]).collect(),
                    y: keep.iter().map(|&i| set.y[i]).collect(),
                    sd: Some(keep.iter().map(|&i| set.sd[i]).collect()),
                }
            })
            .collect(),
        mapping: g.mapping.clone(),
        initial: g.initial.clone(),
        bounds: g.bounds.clone(),
    }
}
