//! Sentences of the exploration analyses: descriptive statistics, normality, correlation,
//! frequencies, principal components, clustering, outliers and sets of P values.

use super::{Writer, adjustment_phrase, list, list_or};

impl Writer<'_> {
    /// Descriptive statistics.
    pub(super) fn descriptive(&self) -> Vec<String> {
        let mut s = Vec::new();
        if self.flag("basic") {
            let percentiles =
                if self.flag("percentiles") { ", and the 10th and 90th percentiles" } else { "" };
            s.push(format!(
                "Each column was summarized by its minimum, maximum, quartiles, median, mean, SD \
                 and SEM{percentiles}."
            ));
        }
        if self.flag("ci") {
            s.push(format!(
                "Confidence intervals of the mean and of the median were computed at the {}% \
                 level.",
                self.confidence_level()
            ));
        }
        if self.flag("advanced") {
            s.push(
                "The coefficient of variation, skewness, kurtosis, and geometric, harmonic and \
                 quadratic means were computed."
                    .into(),
            );
        }
        if s.is_empty() {
            s.push("Descriptive statistics were computed for each column.".into());
        }
        s
    }

    /// Normality and lognormality tests.
    pub(super) fn normality(&self) -> Vec<String> {
        let tests: Vec<&str> = [
            ("dagostino", "D'Agostino–Pearson omnibus"),
            ("anderson", "Anderson–Darling"),
            ("shapiro", "Shapiro–Wilk"),
            ("ks", "Kolmogorov–Smirnov (Dallal–Wilkinson–Lilliefors P value)"),
        ]
        .into_iter()
        .filter(|(key, _)| self.flag(key))
        .map(|(_, name)| name)
        .collect();
        let distributions: Vec<&str> = [
            ("normal", "a normal distribution"),
            ("lognormal", "a lognormal distribution (tests on the logarithms of the values)"),
        ]
        .into_iter()
        .filter(|(key, _)| self.flag(key))
        .map(|(_, name)| name)
        .collect();
        let mut s = Vec::new();
        if !tests.is_empty() && !distributions.is_empty() {
            let noun = if tests.len() == 1 { "test" } else { "tests" };
            s.push(format!(
                "The agreement of each column with {} was tested with the {} {noun}.",
                list_or(&distributions),
                list(&tests)
            ));
        }
        if self.flag("likelihood") {
            s.push(
                "The likelihoods of the normal and lognormal distributions were compared for \
                 each column."
                    .into(),
            );
        }
        if s.is_empty() {
            s.push("The distribution of each column was examined.".into());
        }
        s
    }

    /// Pearson, Spearman or Kendall's tau-b correlation.
    pub(super) fn correlation(&self) -> Vec<String> {
        let (coefficient, detail) = match self.str("method") {
            "spearman" => ("Spearman's rank correlation coefficient (rs)", None),
            "kendall" => (
                "Kendall's tau-b rank correlation coefficient",
                Some(
                    "P values were computed from the exact null distribution for samples smaller \
                     than 50 without ties and from the tie-corrected normal approximation \
                     otherwise, with symmetric Brown–Benedetti asymptotic confidence intervals."
                        .to_string(),
                ),
            ),
            _ => ("Pearson's correlation coefficient (r)", None),
        };
        let missing = if self.str("missing") == "listwise" {
            "rows with a missing value in any column were excluded"
        } else {
            "missing values were excluded pair by pair"
        };
        let mut s = vec![format!("Correlations were quantified with {coefficient}; {missing}.")];
        if let Some(d) = detail {
            s.push(d);
        }
        s.push(self.tails("a positive correlation", "a negative correlation"));
        s
    }

    /// Partial correlation adjusted for one or more control variables.
    pub(super) fn partial_corr(&self) -> Vec<String> {
        let method = if self.str("method") == "spearman" {
            "Spearman's partial rank correlation (Pearson partial correlation on midranks)"
        } else {
            "Pearson's partial correlation"
        };
        vec![
            format!(
                "The association between two variables adjusted linearly for the control \
                 variables was quantified with {method} on complete rows, using Fisher's z \
                 transformation for confidence intervals and Student's t distribution for P \
                 values."
            ),
            self.tails("a positive partial correlation", "a negative partial correlation"),
        ]
    }

    /// Observed against expected frequencies.
    pub(super) fn observed_expected(&self) -> String {
        let test = match self.str("test") {
            "chi" => "the chi-square goodness-of-fit test",
            "binomial" => "the exact binomial test",
            _ => {
                "the exact binomial test for two categories and the chi-square goodness-of-fit \
                 test otherwise"
            }
        };
        format!("Observed frequencies were compared with the expected frequencies using {test}.")
    }

    /// Frequency distribution.
    pub(super) fn frequency(&self) -> String {
        let output = match self.str("output") {
            "fractions" => "relative frequencies",
            "percent" => "percentages",
            _ => "counts",
        };
        let cumulative = if self.flag("cumulative") { "cumulative " } else { "" };
        let bins = match self.str("bins") {
            "width" => format!("with bins {} wide", self.number("width")),
            "none" => "without binning (each value counted)".to_string(),
            _ => "with an automatic bin width".to_string(),
        };
        format!("Frequency distributions were tabulated as {cumulative}{output} {bins}.")
    }

    /// Principal component analysis.
    pub(super) fn pca(&self) -> String {
        let scaling = if self.str("method") == "center" {
            "centered variables (covariance matrix)"
        } else {
            "standardized variables (correlation matrix)"
        };
        let selection = match self.str("selection") {
            "kaiser" => "eigenvalues greater than 1 (Kaiser rule)".to_string(),
            "threshold" => format!("eigenvalues greater than {}", self.number("threshold")),
            "fixed" => format!("a fixed number of components ({})", self.number("threshold")),
            "variance" => format!(
                "the smallest number of components explaining at least {}% of the variance",
                self.number("threshold")
            ),
            _ => format!(
                "parallel analysis ({} simulations, {}th percentile)",
                self.number("simulations"),
                self.number("percentile")
            ),
        };
        format!(
            "A principal component analysis was performed on {scaling}; components were retained \
             by {selection}."
        )
    }

    /// Hierarchical clustering.
    pub(super) fn hierarchical_clustering(&self) -> String {
        let what = if self.str("direction") == "columns" { "columns" } else { "rows" };
        let distance = match self.str("distance") {
            "manhattan" => "Manhattan distances",
            "pearson" => "Pearson correlation distances",
            "cosine" => "cosine distances",
            "minkowski" => "Minkowski distances (p = 3)",
            _ => "Euclidean distances",
        };
        let linkage = match self.str("linkage") {
            "complete" => "complete linkage",
            "single" => "single linkage",
            "simple_average" => "simple average linkage (WPGMA)",
            "centroid" => "centroid linkage",
            "median" => "median linkage",
            "group_average" => "group average linkage (UPGMA)",
            _ => "Ward's minimum variance linkage",
        };
        format!(
            "The {what} were clustered hierarchically on {} with {distance} and {linkage}, and \
             the tree was cut into {} clusters.",
            scaling_phrase(self.str("scaling")),
            self.number("k")
        )
    }

    /// K-means clustering.
    pub(super) fn k_means(&self) -> String {
        let algorithm = match self.str("algorithm") {
            "lloyd" => "Forgy/Lloyd",
            "macqueen" => "MacQueen",
            _ => "Hartigan–Wong",
        };
        format!(
            "K-means clustering of {} grouped the rows into {} clusters ({algorithm} algorithm, \
             {} random starts).",
            scaling_phrase(self.str("scaling")),
            self.number("k"),
            self.number("starts")
        )
    }

    /// Outlier detection.
    pub(super) fn outliers(&self) -> String {
        match self.str("method") {
            "grubbs" => format!(
                "An outlier was sought in each column with Grubbs' test (α = {}).",
                self.number("alpha")
            ),
            "iterative" => format!(
                "Outliers were identified with Grubbs' test applied iteratively (α = {}).",
                self.number("alpha")
            ),
            _ => format!(
                "Outliers were identified with the ROUT method (Q = {}%).",
                self.number("q")
            ),
        }
    }

    /// A set of P values corrected for multiple comparisons.
    pub(super) fn p_value_set(&self) -> String {
        // The option is the false discovery rate Q, or the significance level, in percent.
        match self.str("approach") {
            key @ ("fdr_bky" | "fdr_bh" | "fdr_by") => format!(
                "The P values were corrected for multiple comparisons by controlling the false \
                 discovery rate at Q = {}% with {}.",
                self.number("q"),
                adjustment_phrase(key)
            ),
            key => format!(
                "The P values were adjusted for multiple comparisons with {}, at a familywise \
                 significance level of {}.",
                adjustment_phrase(key),
                self.fraction("q")
            ),
        }
    }
}

/// The scaling of the variables before clustering, by key.
fn scaling_phrase(key: &str) -> &'static str {
    match key {
        "center" => "centered variables",
        "none" => "unscaled variables",
        _ => "standardized variables (z scores)",
    }
}
