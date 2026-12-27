//! Analyses recommended for the other goals: proportions, survival, relations between
//! variables, curves, agreement, diagnostic tests, description, and exploration.

use super::advice::{Advice, PLAIN};
use super::shapes::{
    ADJUSTED_VARIABLES, ANY_COLUMNS, ANY_TIMES, CONTROLS_AND_PATIENTS, CURVE, DOSE_ROWS,
    EVENT_COUNTS, MANY_VARIABLES, MARKERS, METHODS_IN_XY, MORE_COUNTS, MORE_TIMES, ONE_COUNT,
    OUTCOME_AND_VARIABLES, P_VALUES, PAIRS_OF_ANSWERS, QUESTIONNAIRE, RATER_COLUMNS,
    SCATTERED_COUNTS, SEVERAL_RATERS, STANDARDS, STRATA_COUNTS, STRATA_SUBJECTS, TEST_AND_DISEASE,
    TIME_COURSE, TIMES_AND_VARIABLES, TWO_BY_TWO, TWO_METHODS, TWO_RATERS, TWO_VARIABLES, X_THEN_Y,
    X_THEN_YES_OR_NO, YES_OR_NO_COLUMNS,
};

// Proportions.

/// Tests of a table of counts.
const COUNTS: Advice = Advice { analysis: "contingency", table: &TWO_BY_TWO, ..PLAIN };
/// Fisher's exact test with the relative risk.
pub(super) static FISHER: Advice = Advice {
    name: "Fisher's exact test",
    when: "the usual choice for two groups",
    why: "Exact whatever the numbers of subjects. The relative risk and the difference between the proportions come with their confidence intervals.",
    settings: &[("test", "fisher"), ("effect", "rr")],
    ..COUNTS
};
/// Fisher's exact test with the odds ratio.
pub(super) static FISHER_AND_ODDS: Advice = Advice {
    name: "Fisher's exact test, with the odds ratio",
    when: "a case-control study",
    why: "When the numbers of cases and controls were chosen in advance, the risks cannot be read from the table: only the odds ratio makes sense.",
    settings: &[("test", "fisher"), ("effect", "or")],
    ..COUNTS
};
/// Chi-square test of a larger table.
pub(super) static CHI_SQUARE: Advice = Advice {
    name: "Chi-square test",
    when: "expected counts of 5 or more",
    why: "Compares the counts with those expected if the groups did not differ. It is an approximation: prefer Fisher's exact test when an expected count is below 5.",
    settings: &[("test", "chi")],
    table: &MORE_COUNTS,
    ..COUNTS
};
/// Fisher's exact test of a larger table.
pub(super) static FISHER_LARGER: Advice = Advice {
    name: "Fisher's exact test",
    when: "small counts",
    why: "Does not rest on an approximation: it suits tables with small counts, whatever the number of groups and categories.",
    settings: &[("test", "fisher")],
    table: &MORE_COUNTS,
    ..COUNTS
};
/// Chi-square test for trend.
pub(super) static PROPORTION_TREND: Advice = Advice {
    name: "Chi-square test for trend",
    why: "Asks a single question: does the proportion rise or fall steadily from the first row to the last? It detects a trend more easily than a test of any difference.",
    settings: &[("test", "trend")],
    table: &DOSE_ROWS,
    ..COUNTS
};
/// McNemar's test.
pub(super) static MCNEMAR: Advice = Advice {
    name: "McNemar's Test (Paired Proportions)",
    why: "Only the subjects whose answer changes, from yes to no or from no to yes, tell whether the two conditions differ.",
    analysis: "mcnemar",
    settings: &[("test", "exact")],
    table: &PAIRS_OF_ANSWERS,
    ..PLAIN
};
/// Cochran's Q test.
pub(super) static COCHRAN_Q: Advice = Advice {
    name: "Cochran's Q Test (Repeated Proportions)",
    why: "Compares the proportions of all the conditions within the same subjects, then the conditions two by two.",
    analysis: "cochran_q",
    settings: &[("pairwise", "true")],
    table: &YES_OR_NO_COLUMNS,
    ..PLAIN
};
/// Stratified two by two tables.
const STRATA: Advice = Advice { analysis: "cmh", ..PLAIN };
/// Cochran-Mantel-Haenszel test from counts.
pub(super) static STRATA_FROM_COUNTS: Advice = Advice {
    name: "Cochran-Mantel-Haenszel test, from counts",
    when: "subjects already counted",
    why: "Compares the two groups within each stratum, then sums this up in one odds ratio: a stratum with more severe cases does not distort the comparison.",
    settings: &[("layout", "counts")],
    to_fill: &["stratum", "exposure", "outcome", "count"],
    table: &STRATA_COUNTS,
    ..STRATA
};
/// Cochran-Mantel-Haenszel test from one row per subject.
pub(super) static STRATA_FROM_SUBJECTS: Advice = Advice {
    name: "Cochran-Mantel-Haenszel test, from subjects",
    when: "one row per subject",
    why: "Compares the two groups within each stratum, then sums this up in one odds ratio: a stratum with more severe cases does not distort the comparison.",
    settings: &[("layout", "raw")],
    to_fill: &["stratum", "exposure", "outcome"],
    table: &STRATA_SUBJECTS,
    ..STRATA
};
/// Counts against expected shares.
const EXPECTED: Advice =
    Advice { analysis: "compare_expected", to_fill: &["expected"], table: &ONE_COUNT, ..PLAIN };
/// Chi-square goodness of fit.
pub(super) static GOODNESS_OF_FIT: Advice = Advice {
    name: "Chi-square goodness of fit",
    when: "three categories or more",
    why: "Compares the counts with those that the expected shares would give. Enter these shares in the order of the rows, for example 9, 3, 3, 1.",
    settings: &[("test", "chi")],
    ..EXPECTED
};
/// Binomial test.
pub(super) static BINOMIAL: Advice = Advice {
    name: "Binomial test",
    when: "two categories only",
    why: "Compares a proportion with the expected one, for example 50%. It is exact whatever the number of subjects.",
    settings: &[("test", "binomial")],
    ..EXPECTED
};

// Several variables that explain another one.

/// Regression with several variables.
const REGRESSION: Advice =
    Advice { analysis: "multiple_linear", to_fill: &["y", "predictors"], ..PLAIN };
/// Multiple linear regression.
pub(super) static MULTIPLE_LINEAR: Advice = Advice {
    name: "Multiple Linear Regression",
    why: "Estimates the effect of each variable while the others are held constant. Plan at least ten subjects per variable.",
    settings: &[("method", "ls")],
    table: &OUTCOME_AND_VARIABLES,
    ..REGRESSION
};
/// Poisson regression.
pub(super) static POISSON: Advice = Advice {
    name: "Poisson regression",
    when: "counts whose variance is close to their mean",
    why: "Made for numbers of events, which never fall below 0 and vary more when they are high. The effects read as ratios between rates.",
    settings: &[("method", "poisson")],
    table: &EVENT_COUNTS,
    ..REGRESSION
};
/// Negative binomial regression.
pub(super) static NEGATIVE_BINOMIAL: Advice = Advice {
    name: "Negative binomial regression",
    when: "counts whose variance exceeds their mean",
    why: "Allows the counts to vary more than Poisson regression assumes, which is common with animals or patients: the P values are then not too small.",
    settings: &[("method", "negbin")],
    table: &SCATTERED_COUNTS,
    ..REGRESSION
};
/// Multiple logistic regression.
pub(super) static MULTIPLE_LOGISTIC: Advice = Advice {
    name: "Multiple Logistic Regression",
    why: "Estimates the effect of each variable on the chances of a yes while the others are held constant, as odds ratios. Plan at least ten cases of the rarer answer per variable.",
    analysis: "multiple_logistic",
    to_fill: &["y", "predictors"],
    table: &OUTCOME_AND_VARIABLES,
    ..PLAIN
};
/// Cox regression.
pub(super) static COX: Advice = Advice {
    name: "Cox Proportional Hazards Regression",
    why: "Estimates the effect of each variable on the risk of the event while the others are held constant, as hazard ratios. Plan at least ten events per variable.",
    analysis: "cox",
    to_fill: &["time", "event", "predictors"],
    table: &TIMES_AND_VARIABLES,
    ..PLAIN
};

// Survival.

/// Survival curves.
const SURVIVAL: Advice = Advice { analysis: "survival", table: &ANY_TIMES, ..PLAIN };
/// Kaplan-Meier curves and log-rank test.
pub(super) static KAPLAN_MEIER: Advice = Advice {
    name: "Survival Curves (Kaplan-Meier)",
    when: "all the curves together",
    why: "Takes into account the subjects whose event has not happened yet, which a t test on the times cannot do. The log-rank test compares the curves.",
    settings: &[("pairwise", "false")],
    ..SURVIVAL
};
/// Kaplan-Meier curves compared two by two.
pub(super) static KAPLAN_MEIER_PAIRS: Advice = Advice {
    name: "Survival curves, two by two",
    when: "three groups or more, every pair of curves",
    why: "Adds a log-rank test for every pair of curves, with a correction for the number of comparisons.",
    settings: &[("pairwise", "true")],
    table: &MORE_TIMES,
    ..SURVIVAL
};

// Relations between variables.

/// Correlation of two variables.
const CORRELATION: Advice = Advice { analysis: "correlation", table: &TWO_VARIABLES, ..PLAIN };
/// Pearson correlation.
pub(super) static PEARSON: Advice = Advice {
    name: "Pearson correlation",
    when: "a relation along a straight line",
    why: "Measures how closely the points follow a straight line, from −1 to 1. It does not show that one variable is the cause of the other.",
    settings: &[("method", "pearson")],
    ..CORRELATION
};
/// Spearman correlation.
pub(super) static SPEARMAN: Advice = Advice {
    name: "Spearman correlation",
    when: "scores, extreme values, or a curved relation",
    why: "Works on the ranks: it tells whether one variable rises or falls with the other, even along a curve, and an extreme value weighs little in it.",
    settings: &[("method", "spearman")],
    ..CORRELATION
};
/// Kendall's tau-b.
pub(super) static KENDALL: Advice = Advice {
    name: "Kendall's tau-b",
    when: "few subjects, or many equal values",
    why: "Counts the pairs of subjects that both variables put in the same order. It handles small samples and equal values well.",
    settings: &[("method", "kendall")],
    ..CORRELATION
};
/// Partial correlation.
const PARTIAL: Advice = Advice {
    analysis: "partial_corr",
    to_fill: &["x", "y", "controls"],
    table: &ADJUSTED_VARIABLES,
    ..PLAIN
};
/// Partial correlation of Pearson.
pub(super) static PARTIAL_PEARSON: Advice = Advice {
    name: "Partial Correlation",
    when: "relations along straight lines",
    why: "Tells what is left of the relation between two variables once the share due to the others, such as age, is removed.",
    settings: &[("method", "pearson")],
    ..PARTIAL
};
/// Partial correlation of Spearman.
pub(super) static PARTIAL_SPEARMAN: Advice = Advice {
    name: "Partial correlation on ranks",
    when: "scores, extreme values, or curved relations",
    why: "Does the same work on the ranks: it suits scores and extreme values.",
    settings: &[("method", "spearman")],
    ..PARTIAL
};
/// Simple linear regression.
pub(super) static STRAIGHT_LINE: Advice = Advice {
    name: "Simple Linear Regression",
    why: "Gives the slope, which is how much Y changes when X rises by 1, with its confidence interval. It can also compare the lines of several groups.",
    analysis: "linear",
    table: &X_THEN_Y,
    ..PLAIN
};
/// Simple logistic regression.
pub(super) static LOGISTIC: Advice = Advice {
    name: "Simple Logistic Regression",
    why: "Gives the probability of a yes as X changes. A straight line would go below 0 or above 1.",
    analysis: "logistic_simple",
    table: &X_THEN_YES_OR_NO,
    ..PLAIN
};

// Curves.

/// Nonlinear regression.
pub(super) static MODEL_CURVE: Advice = Advice {
    name: "Nonlinear Regression",
    why: "Finds the parameters that bring the curve of the model closest to the points, with their confidence intervals. Choose the equation in the library, or write your own.",
    analysis: "nonlin",
    to_fill: &["equation"],
    table: &CURVE,
    ..PLAIN
};
/// Standard curve.
pub(super) static STANDARD_CURVE: Advice = Advice {
    name: "Standard Curve Interpolation",
    why: "Fits a curve to the standards, then reads on it the amount of each unknown, with its confidence interval.",
    analysis: "interpolate",
    settings: &[("interpolate", "true")],
    to_fill: &["equation"],
    table: &STANDARDS,
    ..PLAIN
};
/// Curves without a model.
const SMOOTH: Advice = Advice { analysis: "spline", table: &CURVE, ..PLAIN };
/// LOWESS curve.
pub(super) static LOWESS: Advice = Advice {
    name: "LOWESS curve",
    when: "scattered points",
    why: "Draws the general course of scattered points without assuming a model. Such a curve is not a test, and gives no parameter.",
    settings: &[("method", "lowess")],
    ..SMOOTH
};
/// Smoothing spline.
pub(super) static SPLINE: Advice = Advice {
    name: "Smoothing spline",
    when: "a smooth curve close to the points",
    why: "Links pieces of curves into a smooth line that stays close to the points, without assuming a model. It gives no parameter.",
    settings: &[("method", "smoothing")],
    ..SMOOTH
};
/// Area under a curve.
pub(super) static AREA: Advice = Advice {
    name: "Area Under Curve",
    why: "Sums up a whole time course in one number, such as the exposure to a drug, and finds the peaks. The areas of the groups can then be compared.",
    analysis: "auc",
    to_fill: &["baseline"],
    table: &TIME_COURSE,
    ..PLAIN
};

// Agreement.

/// Bland-Altman analysis.
pub(super) static BLAND_ALTMAN: Advice = Advice {
    name: "Bland-Altman Agreement",
    when: "the usual choice: bias and limits of agreement",
    why: "Shows how far apart the two methods can be on the same sample. A high correlation would not show it: one method can read twice the other.",
    analysis: "bland_altman",
    table: &TWO_METHODS,
    ..PLAIN
};
/// Lin's concordance correlation.
pub(super) static CONCORDANCE: Advice = Advice {
    name: "Lin's Concordance Correlation",
    when: "one number for the whole agreement",
    why: "Sums up in one number, 1 at most, how close the points are to the line where both methods give the same value.",
    analysis: "ccc",
    table: &TWO_METHODS,
    ..PLAIN
};
/// Deming regression.
pub(super) static DEMING: Advice = Advice {
    name: "Deming Regression",
    when: "the line that links the two methods",
    why: "Fits the line that links the two methods while allowing for the errors of both, which ordinary regression does not do.",
    analysis: "deming",
    to_fill: &["errors"],
    table: &METHODS_IN_XY,
    ..PLAIN
};
/// Passing-Bablok regression.
pub(super) static PASSING_BABLOK: Advice = Advice {
    name: "Passing-Bablok Regression",
    when: "the same line, with extreme values",
    why: "Fits the line that links the two methods from the slopes between pairs of points: a few extreme values do not move it.",
    analysis: "passing_bablok",
    table: &METHODS_IN_XY,
    ..PLAIN
};
/// Cohen's kappa.
const KAPPA: Advice = Advice { analysis: "kappa", table: &TWO_RATERS, ..PLAIN };
/// Cohen's kappa of categories without order.
pub(super) static PLAIN_KAPPA: Advice = Advice {
    name: "Cohen's kappa",
    when: "categories without order",
    why: "Measures the agreement beyond what chance alone would give. The share of identical answers can look high even between raters who answer at random.",
    settings: &[("weights", "none")],
    ..KAPPA
};
/// Weighted kappa.
pub(super) static WEIGHTED_KAPPA: Advice = Advice {
    name: "Weighted kappa",
    when: "categories in order: grades, stages",
    why: "Counts a disagreement of one grade as less serious than one of three grades. Choose the weights before seeing the results.",
    settings: &[("weights", "linear")],
    ..KAPPA
};
/// Fleiss' kappa.
pub(super) static FLEISS_KAPPA: Advice = Advice {
    name: "Fleiss' Kappa (Several Raters)",
    why: "Extends kappa to several raters, and tells which categories they agree on the least.",
    analysis: "fleiss_kappa",
    table: &SEVERAL_RATERS,
    ..PLAIN
};
/// Intraclass correlation.
pub(super) static INTRACLASS: Advice = Advice {
    name: "Intraclass Correlation (ICC)",
    why: "Compares the differences between subjects with those between the measurements of one subject. The model and the type depend on the way the raters were chosen.",
    analysis: "icc",
    to_fill: &["model", "type", "unit"],
    table: &RATER_COLUMNS,
    ..PLAIN
};
/// Internal consistency.
pub(super) static CONSISTENCY: Advice = Advice {
    name: "Cronbach's Alpha and McDonald's Omega",
    why: "Tells whether the items of a scale vary together, as they should if they measure the same thing. It also shows the effect of removing each item.",
    analysis: "cronbach",
    to_fill: &["items", "reverse"],
    table: &QUESTIONNAIRE,
    ..PLAIN
};

// Diagnostic tests.

/// ROC curve.
pub(super) static ROC: Advice = Advice {
    name: "ROC Curve",
    why: "Shows the sensitivity and the specificity at every possible threshold. The area under the curve sums them up: 0.5 for a useless test, 1 for a perfect one.",
    analysis: "roc",
    to_fill: &["direction"],
    table: &CONTROLS_AND_PATIENTS,
    ..PLAIN
};
/// Sensitivity and specificity.
pub(super) static SENSITIVITY: Advice = Advice {
    name: "Sensitivity, specificity, predictive values",
    why: "Compares the results of the test with the true state, with the confidence interval of each measure. The predictive values also depend on how common the disease is among the subjects studied.",
    settings: &[("effect", "diag")],
    table: &TEST_AND_DISEASE,
    ..COUNTS
};
/// Comparison of ROC curves.
pub(super) static ROC_CURVES: Advice = Advice {
    name: "Compare ROC Curves (DeLong)",
    why: "Compares the areas under the curves while allowing for the fact that all the markers were measured on the same subjects.",
    analysis: "roc_compare",
    settings: &[("design", "paired")],
    to_fill: &["outcome", "markers", "direction"],
    table: &MARKERS,
    ..PLAIN
};

// Description.

/// Descriptive statistics.
pub(super) static SUMMARY: Advice = Advice {
    name: "Descriptive Statistics",
    why: "Gives the mean, the SD, the median, the quartiles, and the confidence interval of the mean of each group. It is a description, not a test.",
    analysis: "descriptive",
    table: &ANY_COLUMNS,
    ..PLAIN
};
/// Frequency distribution.
pub(super) static HISTOGRAM: Advice = Advice {
    name: "Frequency Distribution",
    why: "Counts the values in each interval and draws the histogram, which shows a skewed shape, two peaks, or isolated values.",
    analysis: "frequency",
    table: &ANY_COLUMNS,
    ..PLAIN
};
/// Normality tests.
pub(super) static NORMALITY: Advice = Advice {
    name: "Normality Tests",
    why: "Look at the QQ plot first: normal values follow its line. Do not choose a test from the P value: with few values it detects almost nothing, with many it rejects deviations of no importance.",
    analysis: "normality",
    table: &ANY_COLUMNS,
    ..PLAIN
};

// Exploration.

/// Principal component analysis.
pub(super) static COMPONENTS: Advice = Advice {
    name: "Principal Component Analysis (PCA)",
    why: "Replaces many linked variables with a few components, and places the subjects on a map where those that look alike are close.",
    analysis: "pca",
    table: &MANY_VARIABLES,
    ..PLAIN
};
/// Hierarchical clustering.
pub(super) static TREE_OF_CLUSTERS: Advice = Advice {
    name: "Hierarchical Clustering",
    when: "number of clusters unknown",
    why: "Links the subjects step by step, from the most alike to the least, in a tree next to a heat map. It always finds clusters, even in data that have none.",
    analysis: "hclust",
    table: &MANY_VARIABLES,
    ..PLAIN
};
/// K-means clustering.
pub(super) static K_MEANS: Advice = Advice {
    name: "K-means Clustering",
    when: "number of clusters chosen in advance",
    why: "Shares out the subjects among a number of clusters that you choose, and shows what other numbers would give. It always finds clusters, even in data that have none.",
    analysis: "kmeans",
    to_fill: &["k"],
    table: &MANY_VARIABLES,
    ..PLAIN
};
/// Correction of a list of P values.
pub(super) static DISCOVERIES: Advice = Advice {
    name: "Multiple P Values (FDR)",
    why: "Keeps the P values that stand out from the whole list, and limits the share of false discoveries among them.",
    analysis: "pstack",
    settings: &[("approach", "fdr_bky")],
    table: &P_VALUES,
    ..PLAIN
};
