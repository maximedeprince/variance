//! Sentences of the regression analyses: nonlinear fits and standard curves, straight lines,
//! Deming, multiple, logistic and Cox regression, and smoothing curves.

use super::{Writer, list};

impl Writer<'_> {
    /// Nonlinear regression and interpolation from a standard curve.
    pub(super) fn nonlinear(&self) -> Vec<String> {
        let custom = self.str("custom_equation").trim();
        let model = if custom.is_empty() {
            format!("the \"{}\" model", self.str("equation"))
        } else {
            format!("the user-defined model {custom}")
        };
        let method = match self.str("method") {
            "none" => {
                return vec![format!(
                    "The curve of {model} was drawn with the initial parameter values, without \
                     fitting."
                )];
            }
            "robust" => {
                "robust nonlinear regression (iteratively reweighted least squares with Cauchy \
                 weights)"
            }
            "poisson" if self.flag("quasi_poisson") => {
                "Poisson nonlinear regression with quasi-Poisson standard errors"
            }
            "poisson" => "Poisson nonlinear regression",
            _ => "least-squares nonlinear regression",
        };
        let weights = match self.str("weighting") {
            "rel" => ", weighting each point by 1/Y²".to_string(),
            "powk" => format!(", weighting each point by 1/Y^{}", self.number("weight_k")),
            "invx" => ", weighting each point by 1/X".to_string(),
            "invx2" => ", weighting each point by 1/X²".to_string(),
            "sd" => ", weighting each point by 1/SD²".to_string(),
            _ => String::new(),
        };
        let mut s =
            vec![format!("Data were fitted to {model} by {method}{weights}{}.", self.replicates())];
        match self.str("outliers") {
            "eliminate" => s.push(format!(
                "Outliers were identified with the ROUT method (Q = {}%) and removed.",
                self.number("rout_q")
            )),
            "flag" => s.push(format!(
                "Outliers were identified with the ROUT method (Q = {}%) and flagged; all points \
                 were fitted.",
                self.number("rout_q")
            )),
            _ => {}
        }
        s.push(
            if self.str("ci_method") == "asymptotic" {
                "Confidence intervals of the parameters were asymptotic (symmetric)."
            } else {
                "Confidence intervals of the parameters were computed by profile likelihood \
                 (asymmetric)."
            }
            .into(),
        );
        let test = match self.str("compare") {
            "f_test" => Some("the extra sum-of-squares F test"),
            "aicc" => Some("Akaike's information criterion (AICc)"),
            _ => None,
        };
        if let Some(test) = test {
            s.push(format!(
                "The model was compared with the \"{}\" model by {test}.",
                self.str("equation2")
            ));
        }
        match self.str("compare_sets") {
            "one_curve" => s.push(
                "Whether a single curve fits all data sets was tested with the extra \
                 sum-of-squares F test."
                    .into(),
            ),
            "parameter" => s.push(format!(
                "Whether {} differs between data sets was tested with the extra sum-of-squares F \
                 test.",
                self.str("compare_param").trim()
            )),
            _ => {}
        }
        if self.flag("interpolate") {
            s.push("Unknown values were interpolated from the fitted standard curve.".into());
        }
        s
    }

    /// Clause on the replicates fitted: empty when each replicate is a point.
    pub(super) fn replicates(&self) -> &'static str {
        if self.str("replicates") == "mean" { ", fitting the means of the replicates" } else { "" }
    }

    /// Simple linear regression.
    pub(super) fn linear(&self) -> Vec<String> {
        let constraint = if self.str("force") == "point" {
            format!(", constrained to pass through ({}, {})", self.number("x0"), self.number("y0"))
        } else {
            String::new()
        };
        let mut s = vec![format!(
            "Straight lines were fitted by least-squares linear regression{constraint}{}.",
            self.replicates()
        )];
        // The lines are compared when there are several data sets.
        if self.flag("compare")
            && (self.book.is_none() || self.result_has("Equality of the slopes"))
        {
            s.push(
                "With several data sets, the slopes, then the intercepts, were compared with F \
                 tests (analysis of covariance)."
                    .into(),
            );
        }
        if self.flag("runs_test") {
            s.push("Deviation from linearity was assessed with a runs test.".into());
        }
        if self.flag("interpolate") {
            s.push("Unknown values were interpolated from the fitted line.".into());
        }
        s
    }

    /// Deming regression.
    pub(super) fn deming(&self) -> String {
        let errors = if self.str("errors") == "specified" {
            format!(
                "with measurement error SDs of {} for X and {} for Y",
                self.number("sd_x"),
                self.number("sd_y")
            )
        } else {
            "assuming the same measurement error SD for X and Y".to_string()
        };
        format!("The two methods were compared with Deming regression, {errors}.")
    }

    /// Passing-Bablok nonparametric regression.
    pub(super) fn passing_bablok() -> String {
        "The two methods were compared with Passing-Bablok nonparametric regression (Passing and \
         Bablok, 1983), with distribution-free confidence intervals for the slope and intercept \
         and the cusum test of linearity."
            .into()
    }

    /// Multiple linear, Poisson, or negative binomial regression.
    pub(super) fn multiple_linear(&self) -> String {
        let model = match self.str("method") {
            "poisson" => "Poisson regression (log link, maximum likelihood)",
            "negbin" => "negative binomial regression (log link, maximum likelihood)",
            _ => "multiple linear regression (least squares)",
        };
        let mut terms = Vec::new();
        if self.flag("interactions") {
            terms.push("the two-way interactions of the predictors");
        }
        if !self.flag("intercept") {
            terms.push("no intercept");
        }
        let terms =
            if terms.is_empty() { String::new() } else { format!(", with {}", list(&terms)) };
        format!("The outcome was modeled by {model}{terms}.")
    }

    /// Simple or multiple logistic regression.
    pub(super) fn logistic(&self) -> String {
        if self.def.id == "logistic_simple" {
            let roc = if self.flag("roc") { " and the area under the ROC curve" } else { "" };
            format!(
                "The probability of the outcome was modeled by simple logistic regression \
                 (maximum likelihood), reporting the odds ratio per unit of X with Wald tests{roc}."
            )
        } else {
            let interactions =
                if self.flag("interactions") { ", including two-way interactions" } else { "" };
            format!(
                "The probability of the outcome was modeled by multiple logistic regression \
                 (maximum likelihood){interactions}, reporting odds ratios with Wald tests; \
                 observations were classified with a cutoff probability of {}.",
                self.number("cutoff")
            )
        }
    }

    /// Cox proportional hazards regression.
    pub(super) fn cox(&self) -> String {
        let ties = if self.str("ties") == "breslow" { "Breslow" } else { "Efron" };
        format!(
            "Time-to-event data were analyzed by Cox proportional hazards regression ({ties} \
             method for tied event times), reporting hazard ratios with Wald tests; the model was \
             assessed with likelihood ratio, Wald and score tests."
        )
    }

    /// Number of knots of a regression spline: those of the data sets when the results are given
    /// (fewer than asked for with few distinct X values), or else those asked for.
    fn knots(&self) -> String {
        let used: Vec<f64> = self
            .book
            .iter()
            .flat_map(|b| b.tabs.iter().flat_map(|t| &t.rows))
            .filter_map(|r| r.cells.get(2)?.as_f64())
            .collect();
        let bounds = used.iter().copied().reduce(f64::min).zip(used.into_iter().reduce(f64::max));
        match bounds {
            Some((least, most)) if least < most => format!("{least} to {most} knots"),
            Some((1.0, _)) => "1 knot".into(),
            Some((all, _)) => format!("{all} knots"),
            None => format!("{} knots", self.number("knots")),
        }
    }

    /// Spline or LOWESS curve.
    pub(super) fn spline(&self) -> String {
        match self.str("method") {
            "akima" => "A smooth curve was drawn through the points with an Akima spline.".into(),
            "smoothing" => format!(
                "A smoothing (regression) spline with {} was fitted to the data.",
                self.knots()
            ),
            "lowess" => format!(
                "A LOWESS curve (smoothing fraction {}) was fitted to the data.",
                self.number("smoothing")
            ),
            "segments" => "The points were joined by straight segments.".into(),
            _ => "A smooth curve was drawn through the points with a natural cubic spline.".into(),
        }
    }
}
