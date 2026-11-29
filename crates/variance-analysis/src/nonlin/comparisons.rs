//! Comparisons of a nonlinear regression: two models fitted to each data set (extra
//! sum-of-squares F test or AICc), and the data sets compared through a global fit sharing
//! one parameter, or the whole curve.

use super::problem::problem_for;
use super::{Fitted, parse_rules, resolve_model};
use crate::AnalysisResult;
use crate::build::{num, p, txt};
use crate::input::XySet;
use variance_core::results::{ResultTab, ResultValue};
use variance_stats::nonlin::{self, FitResult, ParamRef};

impl Fitted<'_> {
    /// The comparison with the alternative equation, data set by data set; `None` when no
    /// comparison is asked for, without fit, or when the alternative equation is unknown.
    ///
    /// # Errors
    ///
    /// Returns the errors of the constraints read for the alternative equation.
    pub(super) fn model_comparison_tab(&self) -> AnalysisResult<Option<ResultTab>> {
        let input = self.input;
        let (model, opts, fits) = (&self.model, &self.opts, &self.fits);
        let alpha = input.params.f64("alpha", 0.05);
        let compare = input.params.str("compare", "none");
        if compare == "none" || self.no_fit {
            return Ok(None);
        }
        let Ok(model2) = resolve_model(input, "equation2", "__none__") else { return Ok(None) };
        let rules2 = parse_rules(&model2, input.params.str("constraints", ""), true)?;
        let mut ctab = ResultTab::new("Comparison of models", self.titles());
        // F test: preferred model, F, DFn, DFd, P value, then the two sums of squares;
        // AICc: preferred model, the two AICc, the probability, then the sums of squares.
        let n_rows = if compare == "f_test" { 7 } else { 6 };
        let mut rows: Vec<Vec<ResultValue>> = vec![Vec::new(); n_rows];
        let alone1 = vec![false; self.names.len()];
        let alone2 = vec![false; model2.eq.parameters().len()];
        let refitted = fits.iter().any(|g| g.sets.len() > 1);
        for (s, set) in self.xy_fit.iter().enumerate() {
            let (gi, _) = self.locate(s);
            // Model 1 as fitted, or refitted to this data set alone after a global fit.
            let refit = (fits[gi].sets.len() > 1).then(|| {
                problem_for(model, &self.rules, &self.overrides, &[set], &alone1)
                    .ok()
                    .and_then(|pb| nonlin::fit(&pb, opts).ok())
            });
            let r1 = if fits[gi].sets.len() > 1 {
                refit.as_ref().and_then(Option::as_ref)
            } else {
                fits[gi].result.as_ref()
            };
            let r2 = problem_for(&model2, &rules2, "", &[set], &alone2)
                .ok()
                .and_then(|pb| nonlin::fit(&pb, opts).ok());
            push_model_comparison(
                &mut rows,
                (r1, r2.as_ref()),
                (&model.name, &model2.name),
                compare,
                alpha,
                set.x.len(),
            );
        }
        let labels: &[&str] = if compare == "f_test" {
            &[
                "Preferred model",
                "F",
                "DFn",
                "DFd",
                "P value",
                "SS (simpler model)",
                "SS (more complex model)",
            ]
        } else {
            &[
                "Preferred model",
                "AICc (simpler model)",
                "AICc (more complex model)",
                "Probability simpler model is correct (%)",
                "SS (simpler model)",
                "SS (more complex model)",
            ]
        };
        ctab.row(format!("Model 1: {}", model.name), vec![]);
        ctab.row(format!("Model 2: {}", model2.name), vec![]);
        if refitted {
            ctab.row(
                "Note",
                vec![txt("Model 1 refitted to each data set alone (no shared parameters)")],
            );
        }
        for (l, r) in labels.iter().zip(rows) {
            ctab.row(*l, r);
        }
        Ok(Some(ctab))
    }

    /// The comparison of the data sets: a global fit sharing the compared parameter (or the
    /// whole curve) against separate fits; `None` when not asked for, without fit, or with a
    /// single data set.
    pub(super) fn data_set_comparison_tab(&self) -> Option<ResultTab> {
        let input = self.input;
        let compare_sets = input.params.str("compare_sets", "none");
        if compare_sets == "none" || self.no_fit || self.xy.len() < 2 {
            return None;
        }
        let names = self.model.eq.parameters().to_vec();
        let np = names.len();
        let wanted = input.params.str("compare_param", "LogEC50").trim().to_lowercase();
        let shared: Vec<bool> = if compare_sets == "one_curve" {
            vec![true; np]
        } else {
            names.iter().map(|n| n.to_lowercase() == wanted).collect()
        };
        let one_curve = compare_sets == "one_curve";
        let mut ctab = ResultTab::new("Comparison of data sets", vec!["Value".into()]);
        if !shared.iter().any(|b| *b) {
            ctab.row(
                "Parameter compared",
                vec![txt(format!(
                    "\"{}\" is not a parameter of the equation ({})",
                    input.params.str("compare_param", ""),
                    names.join(", ")
                ))],
            );
            return Some(ctab);
        }
        let fit_of = |sets: &[&XySet], share: &[bool]| {
            problem_for(&self.model, &self.rules, &self.overrides, sets, share)
                .ok()
                .and_then(|pb| nonlin::fit(&pb, &self.opts).ok())
        };
        // Separate fits: each data set with its own parameters.
        let alone = vec![false; np];
        let separate: Option<(f64, f64)> = self
            .xy_fit
            .iter()
            .map(|s| fit_of(&[s], &alone))
            .try_fold((0.0, 0.0), |(ss, df), r| r.map(|r| (ss + r.ss, df + r.df)));
        // Global fit: the compared parameters shared by all the data sets.
        let all: Vec<&XySet> = self.xy_fit.iter().collect();
        let global_pb = problem_for(&self.model, &self.rules, &self.overrides, &all, &shared).ok();
        let index: Vec<Option<usize>> = (0..np)
            .map(|j| match global_pb.as_ref().map(|pb| pb.mapping[0][j]) {
                Some(ParamRef::Free(k)) if shared[j] => Some(k),
                _ => None,
            })
            .collect();
        let global = global_pb.as_ref().and_then(|pb| nonlin::fit(pb, &self.opts).ok());
        let compared = names
            .iter()
            .zip(&shared)
            .filter(|(_, s)| **s)
            .map(|(n, _)| n.clone())
            .collect::<Vec<_>>()
            .join(", ");
        ctab.header(if one_curve {
            "Single curve for all data sets".to_string()
        } else {
            format!("Does {compared} differ between data sets?")
        });
        ctab.row(
            "Null hypothesis",
            vec![txt(if one_curve {
                "Shared curve for all data sets".to_string()
            } else {
                format!("{compared} shared by all data sets")
            })],
        );
        ctab.row(
            "Alternative hypothesis",
            vec![txt(if one_curve {
                "A different curve for each data set".to_string()
            } else {
                format!("{compared} differs between data sets")
            })],
        );
        let alpha = input.params.f64("alpha", 0.05);
        shared_fit_rows(&mut ctab, global.as_ref(), separate, (&names, &index), one_curve, alpha);
        Some(ctab)
    }
}

/// The cells of one data set in the comparison of two models: the preferred model, the
/// test (F test or AICc) and the two sums of squares; empty cells when a fit failed.
fn push_model_comparison(
    rows: &mut [Vec<ResultValue>],
    fits: (Option<&FitResult>, Option<&FitResult>),
    (name1, name2): (&str, &str),
    compare: &str,
    alpha: f64,
    n_points: usize,
) {
    let ss_at = rows.len() - 2;
    match fits {
        (Some(a), Some(b)) => {
            let (simple, complex, sname, cname) = if a.params.len() <= b.params.len() {
                (a, b, name1.to_string(), name2.to_string())
            } else {
                (b, a, name2.to_string(), name1.to_string())
            };
            if compare == "f_test" {
                if simple.params.len() == complex.params.len() {
                    rows[0].push(txt("Same number of parameters: no F test"));
                    for r in &mut rows[1..=4] {
                        r.push(ResultValue::Empty);
                    }
                } else {
                    let (f, d1, d2, pv) =
                        nonlin::extra_ss_f_test(simple.ss, simple.df, complex.ss, complex.df);
                    rows[0].push(txt(if pv < alpha { cname } else { sname }));
                    rows[1].push(num(f));
                    rows[2].push(num(d1));
                    rows[3].push(num(d2));
                    rows[4].push(p(pv));
                }
            } else {
                let (a1, a2, p1) = nonlin::compare_aicc(
                    simple.ss,
                    simple.params.len(),
                    complex.ss,
                    complex.params.len(),
                    n_points,
                );
                rows[0].push(txt(if p1 >= 0.5 { sname } else { cname }));
                rows[1].push(num(a1));
                rows[2].push(num(a2));
                rows[3].push(num(100.0 * p1));
            }
            rows[ss_at].push(num(simple.ss));
            rows[ss_at + 1].push(num(complex.ss));
        }
        _ => rows.iter_mut().for_each(|r| r.push(ResultValue::Empty)),
    }
}

/// The extra sum-of-squares F test of the global fit (parameters shared) against the
/// separate fits, with its conclusion, the shared values and the sums of squares.
fn shared_fit_rows(
    ctab: &mut ResultTab,
    global: Option<&FitResult>,
    separate: Option<(f64, f64)>,
    (names, index): (&[String], &[Option<usize>]),
    one_curve: bool,
    alpha: f64,
) {
    match (global, separate) {
        (Some(g), Some((ss_sep, df_sep))) => {
            let (f, d1, d2, pv) = nonlin::extra_ss_f_test(g.ss, g.df, ss_sep, df_sep);
            ctab.row("P value", vec![p(pv)]);
            ctab.row(
                format!("Conclusion at α = {alpha}"),
                vec![txt(if pv < alpha {
                    "Reject the null hypothesis"
                } else {
                    "Do not reject the null hypothesis"
                })],
            );
            ctab.row(
                "Preferred model",
                vec![txt(if pv < alpha {
                    if one_curve {
                        "A different curve for each data set"
                    } else {
                        "Different values"
                    }
                } else if one_curve {
                    "Shared curve for all data sets"
                } else {
                    "Same value for every data set"
                })],
            );
            ctab.row("F", vec![num(f)]);
            ctab.row("DFn", vec![num(d1)]);
            ctab.row("DFd", vec![num(d2)]);
            ctab.header(if one_curve { "Curve shared by all data sets" } else { "Shared value" });
            for (i, n) in names.iter().enumerate() {
                if let Some(k) = index[i] {
                    ctab.row(n.clone(), vec![num(g.params[k])]);
                }
            }
            ctab.header("Sums of squares");
            ctab.row("SS (shared parameters)", vec![num(g.ss)]);
            ctab.row("SS (separate fits)", vec![num(ss_sep)]);
            ctab.row("DF (shared parameters)", vec![num(g.df)]);
            ctab.row("DF (separate fits)", vec![num(df_sep)]);
        }
        _ => {
            ctab.row("P value", vec![txt("The fits did not converge")]);
        }
    }
}
