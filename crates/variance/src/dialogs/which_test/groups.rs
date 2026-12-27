//! Analyses recommended to compare groups and to show an equivalence.

use super::advice::{Advice, PLAIN, Setting};
use super::shapes::{
    BASELINE_AND_FINAL, CROSSOVER, FOLLOWED_EVERYWHERE, FOLLOWED_GROUPS, MORE_COLUMNS, MORE_NESTED,
    ONE_COLUMN, OVER_TIME, THREE_FACTORS, TWICE, TWO_COLUMNS, TWO_FACTORS, TWO_NESTED,
    VARIABLE_ROWS, VARIABLE_ROWS_TWICE,
};

/// Values that suit a test on means.
const EVEN: &str = "values symmetric around the mean";
/// Values that suit a test on logarithms.
const STRETCHED: &str = "positive values, stretched toward the high ones";
/// Values that suit a test on ranks.
const RANKED: &str = "scores, ranks, or extreme values";
/// Groups that have an order.
const ORDERED: &str = "groups in order: doses, stages";
/// Comparisons with a single group.
const AGAINST_CONTROL: &str = "each group against one control";

// One group and a known value.

/// One-sample tests.
const ONE_SAMPLE: Advice =
    Advice { analysis: "one_sample", to_fill: &["mu"], table: &ONE_COLUMN, ..PLAIN };
/// One-sample t test.
pub(super) static ONE_MEAN: Advice = Advice {
    name: "One sample t test",
    when: EVEN,
    why: "Tells whether the mean of the group is compatible with the known value, and gives the confidence interval of the difference.",
    settings: &[("test", "t")],
    ..ONE_SAMPLE
};
/// One-sample t test on logarithms.
pub(super) static ONE_RATIO: Advice = Advice {
    name: "One sample t test on logarithms (ratio)",
    when: STRETCHED,
    why: "The logarithms even out values stretched toward the high ones. The effect reads as a ratio to the known value, for example 2.1 times higher.",
    settings: &[("test", "ratio")],
    ..ONE_SAMPLE
};
/// Wilcoxon signed-rank test of one group.
pub(super) static ONE_MEDIAN: Advice = Advice {
    name: "Wilcoxon signed rank test",
    when: RANKED,
    why: "Compares the group with the known value from the ranks of the differences: an extreme value weighs little in it.",
    settings: &[("test", "wilcoxon")],
    ..ONE_SAMPLE
};

// Two groups.

/// Two groups of different subjects.
const TWO_GROUPS: Advice = Advice { analysis: "ttest", table: &TWO_COLUMNS, ..PLAIN };
/// Welch's t test.
pub(super) static WELCH: Advice = Advice {
    name: "Welch's t test",
    when: "the usual choice, whether or not the groups spread alike",
    why: "Compares the two means. It stays valid whether or not the groups have the same spread, and loses almost nothing when they do.",
    settings: &[("design", "unpaired"), ("distribution", "normal"), ("variances", "welch")],
    from_means: true,
    ..TWO_GROUPS
};
/// Student's t test.
pub(super) static STUDENT: Advice = Advice {
    name: "Unpaired t test",
    when: "groups known to have the same spread",
    why: "Compares the two means with one SD common to both groups. It assumes that they have the same spread; Welch's test does not.",
    settings: &[("design", "unpaired"), ("distribution", "normal"), ("variances", "equal")],
    from_means: true,
    ..TWO_GROUPS
};
/// Unpaired t test on logarithms.
pub(super) static RATIO_OF_MEANS: Advice = Advice {
    name: "Unpaired t test on logarithms (ratio)",
    when: STRETCHED,
    why: "Comparing the logarithms amounts to comparing geometric means: the effect reads as a ratio, for example 2.1 times higher.",
    settings: &[("design", "unpaired"), ("distribution", "lognormal"), ("variances", "welch")],
    ..TWO_GROUPS
};
/// Mann-Whitney test.
pub(super) static MANN_WHITNEY: Advice = Advice {
    name: "Mann-Whitney test",
    when: RANKED,
    why: "Compares the ranks of the values, which suits scores and extreme values. With 3 values per group, it cannot give P < 0.05.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "nonparametric"),
        ("nonparam", "mann_whitney"),
    ],
    ..TWO_GROUPS
};
/// Two-sample Kolmogorov-Smirnov test.
pub(super) static WHOLE_DISTRIBUTIONS: Advice = Advice {
    name: "Kolmogorov-Smirnov test",
    when: "whole distributions, not only their center",
    why: "Compares the two whole distributions: it also sees groups that differ by their spread or their shape.",
    settings: &[("design", "unpaired"), ("distribution", "nonparametric"), ("nonparam", "ks")],
    ..TWO_GROUPS
};

/// Two measurements of the same subjects.
const TWO_MOMENTS: Advice = Advice { analysis: "ttest", table: &TWICE, ..PLAIN };
/// Paired t test.
pub(super) static PAIRED_MEANS: Advice = Advice {
    name: "Paired t test",
    when: "changes symmetric around their mean",
    why: "Works on the difference within each subject, so that the differences between subjects no longer blur the effect.",
    settings: &[("design", "paired"), ("distribution", "normal")],
    ..TWO_MOMENTS
};
/// Paired t test on logarithms.
pub(super) static PAIRED_RATIOS: Advice = Advice {
    name: "Paired t test on ratios",
    when: "changes in proportion to the value",
    why: "Works on the ratio within each subject, through logarithms: the effect reads as so many times higher or lower.",
    settings: &[("design", "paired"), ("distribution", "lognormal")],
    ..TWO_MOMENTS
};
/// Wilcoxon signed-rank test of pairs.
pub(super) static PAIRED_RANKS: Advice = Advice {
    name: "Wilcoxon test for pairs",
    when: RANKED,
    why: "Ranks the differences within each subject, which suits scores: an extreme change weighs little in it.",
    settings: &[("design", "paired"), ("distribution", "nonparametric")],
    ..TWO_MOMENTS
};

// Units measured several times.

/// What a nested analysis brings.
const UNITS_NOT_MEASUREMENTS: &str = "What counts is the number of animals or cultures, not the number of measurements. A mixed model keeps the two sources of variation apart; an ordinary test on all the values would give a P value far too small.";
/// Nested t test.
pub(super) static NESTED_T: Advice = Advice {
    name: "Nested t Test",
    why: UNITS_NOT_MEASUREMENTS,
    analysis: "nested_t",
    table: &TWO_NESTED,
    no_ranks: true,
    ..PLAIN
};
/// Nested one-way ANOVA.
pub(super) static NESTED_ANOVA: Advice = Advice {
    name: "Nested One-way ANOVA",
    why: UNITS_NOT_MEASUREMENTS,
    analysis: "nested_anova",
    settings: &[("comparisons", "all"), ("mc_test", "tukey")],
    table: &MORE_NESTED,
    no_ranks: true,
    ..PLAIN
};

// Three groups or more.

/// Groups of different subjects.
const GROUPS: Advice = Advice { analysis: "anova1", table: &MORE_COLUMNS, ..PLAIN };
/// Ordinary one-way ANOVA, every pair of groups.
pub(super) static ANOVA: Advice = Advice {
    name: "One-way ANOVA",
    when: "every pair of groups, with Tukey's test",
    why: "One test for all the groups, then Tukey's test for every pair. The risk of a false positive stays at 5% for the whole set, which a series of t tests would not ensure.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "normal"),
        ("sd", "equal"),
        ("comparisons", "all"),
        ("mc_test", "tukey"),
    ],
    ..GROUPS
};
/// One-way ANOVA, each group against a control.
pub(super) static ANOVA_AND_CONTROL: Advice = Advice {
    name: "One-way ANOVA, then Dunnett's test",
    when: AGAINST_CONTROL,
    why: "Compares each group with the control only. With fewer comparisons than all the pairs, each one detects a given effect more easily.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "normal"),
        ("sd", "equal"),
        ("comparisons", "control"),
        ("mc_test", "dunnett"),
    ],
    to_fill: &["control"],
    ..GROUPS
};
/// Brown-Forsythe and Welch ANOVA.
pub(super) static ANOVA_UNEQUAL: Advice = Advice {
    name: "Brown-Forsythe and Welch ANOVA",
    when: "groups with different spreads",
    why: "Does not assume that the groups have the same spread, and neither does the Games-Howell test that follows it for every pair.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "normal"),
        ("sd", "unequal"),
        ("comparisons", "all"),
        ("mc_test", "games_howell"),
    ],
    ..GROUPS
};
/// One-way ANOVA with a linear trend.
pub(super) static ANOVA_AND_TREND: Advice = Advice {
    name: "One-way ANOVA with a linear trend",
    when: ORDERED,
    why: "Asks a single question: do the means rise or fall steadily from the first column to the last? Put the groups in order in the table.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "normal"),
        ("sd", "equal"),
        ("comparisons", "trend"),
    ],
    ..GROUPS
};
/// One-way ANOVA on logarithms.
pub(super) static ANOVA_OF_LOGS: Advice = Advice {
    name: "One-way ANOVA on logarithms",
    when: STRETCHED,
    why: "The logarithms even out values stretched toward the high ones. The differences are then in log10: 10 raised to a difference gives the ratio of the geometric means.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "lognormal"),
        ("sd", "equal"),
        ("comparisons", "all"),
        ("mc_test", "tukey"),
    ],
    ..GROUPS
};
/// Kruskal-Wallis test.
pub(super) static KRUSKAL_WALLIS: Advice = Advice {
    name: "Kruskal-Wallis test",
    when: RANKED,
    why: "Compares the ranks of the values across all the groups, then Dunn's test compares every pair.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "nonparametric"),
        ("nonparam", "kruskal"),
        ("comparisons", "all"),
    ],
    ..GROUPS
};
/// Jonckheere-Terpstra test.
pub(super) static JONCKHEERE: Advice = Advice {
    name: "Jonckheere-Terpstra test",
    when: ORDERED,
    why: "Asks a single question: do the values tend to rise or fall from the first column to the last? Put the groups in order in the table.",
    settings: &[
        ("design", "unpaired"),
        ("distribution", "nonparametric"),
        ("nonparam", "jonckheere"),
        ("comparisons", "none"),
    ],
    ..GROUPS
};

/// Three measurements or more of the same subjects.
const MOMENTS: Advice = Advice { analysis: "anova1", table: &OVER_TIME, ..PLAIN };
/// Repeated measures ANOVA, every pair.
pub(super) static REPEATED_ANOVA: Advice = Advice {
    name: "Repeated measures ANOVA",
    when: "every pair of measurements, with Tukey's test",
    why: "Compares the measurements within each subject, with the Geisser-Greenhouse correction. If some values are missing, a mixed model takes over.",
    settings: &[
        ("design", "paired"),
        ("distribution", "normal"),
        ("rm_method", "auto"),
        ("sphericity", "gg"),
        ("comparisons", "all"),
        ("mc_test", "tukey"),
    ],
    ..MOMENTS
};
/// Repeated measures ANOVA, each measurement against the baseline.
pub(super) static REPEATED_AND_BASELINE: Advice = Advice {
    name: "Repeated measures ANOVA, then Dunnett's test",
    when: "each measurement against the baseline",
    why: "Compares each measurement with the baseline only. With fewer comparisons than all the pairs, each one detects a given effect more easily.",
    settings: &[
        ("design", "paired"),
        ("distribution", "normal"),
        ("rm_method", "auto"),
        ("sphericity", "gg"),
        ("comparisons", "control"),
        ("mc_test", "dunnett"),
    ],
    to_fill: &["control"],
    ..MOMENTS
};
/// Repeated measures ANOVA on logarithms.
pub(super) static REPEATED_LOGS: Advice = Advice {
    name: "Repeated measures ANOVA on logarithms",
    when: STRETCHED,
    why: "The logarithms even out values stretched toward the high ones. The differences are then in log10: 10 raised to a difference gives the ratio of the geometric means.",
    settings: &[
        ("design", "paired"),
        ("distribution", "lognormal"),
        ("rm_method", "auto"),
        ("sphericity", "gg"),
        ("comparisons", "all"),
        ("mc_test", "tukey"),
    ],
    ..MOMENTS
};
/// Friedman test.
pub(super) static FRIEDMAN: Advice = Advice {
    name: "Friedman test",
    when: RANKED,
    why: "Ranks the measurements within each subject, then Dunn's test compares every pair.",
    settings: &[("design", "paired"), ("distribution", "nonparametric"), ("comparisons", "all")],
    ..MOMENTS
};

// Two factors or more, covariate, many variables.

/// Two factors.
const FACTORS: Advice = Advice { analysis: "anova2", no_ranks: true, ..PLAIN };
/// Two-way ANOVA.
pub(super) static TWO_WAY: Advice = Advice {
    name: "Two-Way ANOVA",
    why: "Separates the effect of each factor, and tells whether one changes the effect of the other: their interaction.",
    settings: &[("rm", "none")],
    table: &TWO_FACTORS,
    ..FACTORS
};
/// Two-way ANOVA, repeated measures across the rows.
pub(super) static TWO_WAY_FOLLOWED: Advice = Advice {
    name: "Two-Way ANOVA with repeated measures",
    why: "Compares the course of the groups while each subject serves as its own control. The interaction tells whether the groups change in the same way.",
    settings: &[("rm", "rows"), ("rm_method", "auto")],
    table: &FOLLOWED_GROUPS,
    ..FACTORS
};
/// Two-way ANOVA, repeated measures across both factors.
pub(super) static TWO_WAY_WITHIN: Advice = Advice {
    name: "Two-Way ANOVA with repeated measures",
    why: "Compares the combinations of the two factors within each subject, which leaves the differences between subjects out of the effects.",
    settings: &[("rm", "both"), ("rm_method", "auto")],
    table: &FOLLOWED_EVERYWHERE,
    ..FACTORS
};
/// Three-way ANOVA.
pub(super) static THREE_WAY: Advice = Advice {
    name: "Three-Way ANOVA",
    why: "Separates the effects of the three factors and of their interactions. If each subject is measured several times, tick it in the tab “RM Design”.",
    analysis: "anova3",
    to_fill: &["b_levels"],
    table: &THREE_FACTORS,
    no_ranks: true,
    ..PLAIN
};
/// Analysis of covariance.
pub(super) static COVARIANCE: Advice = Advice {
    name: "Analysis of Covariance (ANCOVA)",
    why: "Compares the final values at an equal baseline. This usually detects a given effect more easily than the final values alone or the changes.",
    analysis: "ancova",
    settings: &[("comparisons", "all"), ("mc_test", "tukey")],
    table: &BASELINE_AND_FINAL,
    no_ranks: true,
    ..PLAIN
};
/// One test per row.
const ROW_BY_ROW: Advice = Advice { analysis: "multiple_t", table: &VARIABLE_ROWS, ..PLAIN };
/// Welch's t test on each row.
pub(super) static ROWS_WELCH: Advice = Advice {
    name: "Welch's t test on each row",
    when: EVEN,
    why: "Makes one test per variable, then limits the share of false discoveries: over thousands of rows, tests without correction would give many of them.",
    settings: &[("design", "unpaired"), ("test", "welch"), ("correction", "fdr_bky")],
    ..ROW_BY_ROW
};
/// Mann-Whitney test on each row.
pub(super) static ROWS_RANKS: Advice = Advice {
    name: "Mann-Whitney test on each row",
    when: RANKED,
    why: "Compares the ranks within each row, then limits the share of false discoveries. With 3 values per group, it cannot give P < 0.05.",
    settings: &[("design", "unpaired"), ("test", "mann_whitney"), ("correction", "fdr_bky")],
    ..ROW_BY_ROW
};
/// Paired t test on each row.
pub(super) static ROWS_PAIRED: Advice = Advice {
    name: "Paired t test on each row",
    why: "Makes one paired test per variable, then limits the share of false discoveries: over thousands of rows, tests without correction would give many of them.",
    settings: &[("design", "paired"), ("correction", "fdr_bky")],
    table: &VARIABLE_ROWS_TWICE,
    ..ROW_BY_ROW
};

// Equivalence and non-inferiority.

/// Margins of a difference.
const DIFFERENCE: Setting = ("scale", "difference");
/// Margins of a ratio.
const RATIO: Setting = ("scale", "ratio");
/// Tests of a difference.
const EQUIVALENT_MEANS: Advice = Advice {
    name: "Test of the difference against the margin",
    when: "a margin in the unit of the measurement",
    why: "Checks that the confidence interval of the effect stays within the margin chosen before the study. A P value above 0.05 in an ordinary test does not show it.",
    analysis: "equivalence",
    no_ranks: true,
    ..PLAIN
};
/// Tests of a ratio.
const EQUIVALENT_RATIOS: Advice = Advice {
    name: "Test of the ratio against the margin",
    when: "a margin in percent, such as 80 to 125%",
    why: "Checks that the confidence interval of the ratio of the geometric means stays within the margin chosen before the study, for example 0.80 to 1.25 in bioequivalence.",
    analysis: "equivalence",
    no_ranks: true,
    ..PLAIN
};
/// Difference between two groups.
pub(super) static GROUPS_DIFFERENCE: Advice = Advice {
    settings: &[("design", "unpaired"), ("variances", "welch"), DIFFERENCE],
    to_fill: &["reference", "lower", "upper"],
    table: &TWO_COLUMNS,
    from_means: true,
    ..EQUIVALENT_MEANS
};
/// Ratio of two groups.
pub(super) static GROUPS_RATIO: Advice = Advice {
    settings: &[("design", "unpaired"), ("variances", "welch"), RATIO],
    to_fill: &["reference", "ratio_lower", "ratio_upper"],
    table: &TWO_COLUMNS,
    ..EQUIVALENT_RATIOS
};
/// Difference between two measurements of the same subjects.
pub(super) static SUBJECTS_DIFFERENCE: Advice = Advice {
    settings: &[("design", "paired"), DIFFERENCE],
    to_fill: &["reference", "lower", "upper"],
    table: &CROSSOVER,
    ..EQUIVALENT_MEANS
};
/// Ratio of two measurements of the same subjects.
pub(super) static SUBJECTS_RATIO: Advice = Advice {
    settings: &[("design", "paired"), RATIO],
    to_fill: &["reference", "ratio_lower", "ratio_upper"],
    table: &CROSSOVER,
    ..EQUIVALENT_RATIOS
};
/// Difference between a group and a known value.
pub(super) static VALUE_DIFFERENCE: Advice = Advice {
    settings: &[("design", "one_sample"), DIFFERENCE],
    to_fill: &["mu", "lower", "upper"],
    table: &ONE_COLUMN,
    ..EQUIVALENT_MEANS
};
/// Ratio of a group to a known value.
pub(super) static VALUE_RATIO: Advice = Advice {
    settings: &[("design", "one_sample"), RATIO],
    to_fill: &["mu", "ratio_lower", "ratio_upper"],
    table: &ONE_COLUMN,
    ..EQUIVALENT_RATIOS
};
