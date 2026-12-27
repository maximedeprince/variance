//! Questions of "Which Test?", from the goal to the analysis: four at most.
//!
//! They follow the chapter "Choosing an analysis" of the guide. The question on the values
//! asks what kind of data they are, never what a normality test said about them.

use super::advice::{Advice, Setting};
use super::groups as g;
use super::others as o;
use super::pictures::Picture;
use variance_engine::core::TableKind;

/// A question and its possible answers.
pub(super) struct Question {
    /// What the answer is about, in a word or two.
    pub topic: &'static str,
    /// The question.
    pub text: &'static str,
    /// What helps to answer it (empty: nothing).
    pub hint: &'static str,
    /// The possible answers.
    pub answers: &'static [Answer],
}

/// A possible answer to a question.
pub(super) struct Answer {
    /// The answer.
    pub title: &'static str,
    /// Examples, or what it covers.
    pub detail: &'static str,
    /// Drawing of its tile (the goals have one).
    pub picture: Option<Picture>,
    /// Settings that this answer decides, whatever the analysis recommended further on.
    pub settings: &'static [Setting],
    /// What it leads to.
    pub next: Next,
}

/// What comes after an answer.
pub(super) enum Next {
    /// Another question.
    Ask(&'static Question),
    /// The analyses that suit the answers, the usual choice first.
    Analyses(&'static [&'static Advice]),
    /// The calculator of sample sizes.
    SampleSize,
}

/// An answer that leads to `next`.
const fn to(title: &'static str, detail: &'static str, next: Next) -> Answer {
    Answer { title, detail, picture: None, settings: &[], next }
}

/// An answer that leads to another question.
const fn ask(title: &'static str, detail: &'static str, question: &'static Question) -> Answer {
    to(title, detail, Next::Ask(question))
}

/// An answer that leads to analyses, the usual choice first.
const fn use_one_of(
    title: &'static str,
    detail: &'static str,
    analyses: &'static [&'static Advice],
) -> Answer {
    to(title, detail, Next::Analyses(analyses))
}

/// A goal, with its drawing.
const fn goal(picture: Picture, answer: Answer) -> Answer {
    Answer { picture: Some(picture), ..answer }
}

/// The first question.
pub(super) static GOAL: Question = Question {
    topic: "Goal",
    text: "What do you want to do?",
    hint: "At most three more questions lead to the analysis, with its settings and the table it needs.",
    answers: &[
        goal(
            Picture::Table(TableKind::Column),
            ask("Compare groups", "means or medians of a measurement", &GROUPS),
        ),
        goal(
            Picture::Equivalence,
            ask("Show an equivalence", "or a non-inferiority, within a margin", &MARGIN),
        ),
        goal(
            Picture::Table(TableKind::Contingency),
            ask("Compare proportions", "counts, percentages, yes or no", &PROPORTIONS),
        ),
        goal(
            Picture::Table(TableKind::Survival),
            ask("Compare survival", "time until an event", &SURVIVAL),
        ),
        goal(Picture::Relation, ask("Relate or predict", "correlation, regression", &RELATION)),
        goal(
            Picture::Table(TableKind::XY),
            ask("Fit a curve", "dose-response, kinetics, assay", &CURVE),
        ),
        goal(
            Picture::Agreement,
            ask("Measure an agreement", "between methods or raters", &AGREEMENT),
        ),
        goal(
            Picture::Diagnosis,
            ask("Assess a diagnostic test", "ROC curve, sensitivity", &DIAGNOSIS),
        ),
        goal(Picture::Description, ask("Describe data", "mean, spread, shape", &DESCRIPTION)),
        goal(
            Picture::Table(TableKind::MultipleVariables),
            ask("Explore many variables", "PCA, clusters, list of P values", &EXPLORATION),
        ),
        goal(
            Picture::SampleSize,
            to("Plan a sample size", "how many subjects to study", Next::SampleSize),
        ),
    ],
};

// Compare groups.

/// Groups or factors.
static GROUPS: Question = Question {
    topic: "Groups",
    text: "What are you comparing?",
    hint: "",
    answers: &[
        ask("One group and a known value", "a norm, a target, 100%", &VALUES_OF_ONE),
        ask(
            "Two groups, or two moments",
            "treated and control, before and after",
            &SUBJECTS_OF_TWO,
        ),
        ask(
            "Three groups or moments, or more",
            "several treatments, doses, or times",
            &SUBJECTS_OF_MORE,
        ),
        ask(
            "Groups across two factors",
            "treatment and sex, treatment and time",
            &SUBJECTS_ACROSS_FACTORS,
        ),
        use_one_of("Groups across three factors", "treatment, sex, and genotype", &[&g::THREE_WAY]),
        use_one_of(
            "Groups with a baseline value",
            "or another number to allow for: age, weight",
            &[&g::COVARIANCE],
        ),
        ask(
            "Two groups, for many variables",
            "genes, proteins: one test per variable",
            &SUBJECTS_OF_ROWS,
        ),
    ],
};

/// Question on the design of the experiment.
const WHO: &str = "Who is measured in each group?";
/// What helps to answer [`WHO`].
const WHO_HINT: &str = "The way the experiment was run decides, not the values.";
/// Independent groups.
const DIFFERENT: (&str, &str) = ("Different subjects", "independent groups");
/// Matched values.
const SAME: (&str, &str) =
    ("The same subjects, or matched ones", "before and after, over time, left and right");
/// Units measured several times.
const UNITS: (&str, &str) =
    ("Units measured several times each", "cells of an animal, wells of a culture");

/// Design with two groups.
static SUBJECTS_OF_TWO: Question = Question {
    topic: "Subjects",
    text: WHO,
    hint: WHO_HINT,
    answers: &[
        ask(DIFFERENT.0, DIFFERENT.1, &VALUES_OF_TWO),
        ask(SAME.0, SAME.1, &VALUES_OF_PAIRS),
        use_one_of(UNITS.0, UNITS.1, &[&g::NESTED_T]),
    ],
};
/// Design with three groups or more.
static SUBJECTS_OF_MORE: Question = Question {
    topic: "Subjects",
    text: WHO,
    hint: WHO_HINT,
    answers: &[
        ask(DIFFERENT.0, DIFFERENT.1, &VALUES_OF_MORE),
        ask(SAME.0, SAME.1, &VALUES_OVER_TIME),
        use_one_of(UNITS.0, UNITS.1, &[&g::NESTED_ANOVA]),
    ],
};
/// Design with many variables.
static SUBJECTS_OF_ROWS: Question = Question {
    topic: "Subjects",
    text: WHO,
    hint: WHO_HINT,
    answers: &[
        use_one_of(DIFFERENT.0, DIFFERENT.1, &[&g::ROWS_WELCH, &g::ROWS_RANKS]),
        use_one_of(SAME.0, SAME.1, &[&g::ROWS_PAIRED]),
    ],
};
/// Design with two factors.
static SUBJECTS_ACROSS_FACTORS: Question = Question {
    topic: "Subjects",
    text: "Is each subject measured several times?",
    hint: WHO_HINT,
    answers: &[
        use_one_of(
            "No, each value comes from another subject",
            "independent groups",
            &[&g::TWO_WAY],
        ),
        use_one_of(
            "Yes, across one of the two factors",
            "groups followed over time",
            &[&g::TWO_WAY_FOLLOWED],
        ),
        use_one_of(
            "Yes, across both factors",
            "every subject receives every combination",
            &[&g::TWO_WAY_WITHIN],
        ),
    ],
};

/// Question on the kind of values.
const VALUES: &str = "What kind of values are they?";
/// What helps to answer [`VALUES`].
const VALUES_HINT: &str = "Answer from the kind of data, not from a normality test: with few values it detects almost nothing, with many it rejects deviations of no importance.";
/// Values that suit a test on means.
const EVEN: (&str, &str) = ("Symmetric around the mean", "weight, temperature, blood pressure");
/// Values that suit a test on logarithms.
const STRETCHED: (&str, &str) =
    ("Positive, stretched toward the high ones", "concentrations, titers, ratios, durations");
/// Values that suit a test on ranks.
const RANKED: (&str, &str) =
    ("Scores, ranks, or extreme values", "pain from 0 to 10, grades, expected outliers");

/// Values of one group.
static VALUES_OF_ONE: Question = Question {
    topic: "Values",
    text: VALUES,
    hint: VALUES_HINT,
    answers: &[
        use_one_of(EVEN.0, EVEN.1, &[&g::ONE_MEAN, &g::ONE_MEDIAN]),
        use_one_of(STRETCHED.0, STRETCHED.1, &[&g::ONE_RATIO, &g::ONE_MEDIAN]),
        use_one_of(RANKED.0, RANKED.1, &[&g::ONE_MEDIAN]),
    ],
};
/// Values of two groups.
static VALUES_OF_TWO: Question = Question {
    topic: "Values",
    text: VALUES,
    hint: VALUES_HINT,
    answers: &[
        use_one_of(EVEN.0, EVEN.1, &[&g::WELCH, &g::STUDENT, &g::MANN_WHITNEY]),
        use_one_of(STRETCHED.0, STRETCHED.1, &[&g::RATIO_OF_MEANS, &g::MANN_WHITNEY]),
        use_one_of(RANKED.0, RANKED.1, &[&g::MANN_WHITNEY, &g::WHOLE_DISTRIBUTIONS]),
    ],
};
/// Values of two measurements.
static VALUES_OF_PAIRS: Question = Question {
    topic: "Values",
    text: VALUES,
    hint: VALUES_HINT,
    answers: &[
        use_one_of(EVEN.0, EVEN.1, &[&g::PAIRED_MEANS, &g::PAIRED_RANKS]),
        use_one_of(STRETCHED.0, STRETCHED.1, &[&g::PAIRED_RATIOS, &g::PAIRED_RANKS]),
        use_one_of(RANKED.0, RANKED.1, &[&g::PAIRED_RANKS]),
    ],
};
/// Values of three groups or more.
static VALUES_OF_MORE: Question = Question {
    topic: "Values",
    text: VALUES,
    hint: VALUES_HINT,
    answers: &[
        use_one_of(
            EVEN.0,
            EVEN.1,
            &[
                &g::ANOVA,
                &g::ANOVA_AND_CONTROL,
                &g::ANOVA_UNEQUAL,
                &g::ANOVA_AND_TREND,
                &g::KRUSKAL_WALLIS,
            ],
        ),
        use_one_of(STRETCHED.0, STRETCHED.1, &[&g::ANOVA_OF_LOGS, &g::KRUSKAL_WALLIS]),
        use_one_of(RANKED.0, RANKED.1, &[&g::KRUSKAL_WALLIS, &g::JONCKHEERE]),
    ],
};
/// Values of three measurements or more.
static VALUES_OVER_TIME: Question = Question {
    topic: "Values",
    text: VALUES,
    hint: VALUES_HINT,
    answers: &[
        use_one_of(EVEN.0, EVEN.1, &[&g::REPEATED_ANOVA, &g::REPEATED_AND_BASELINE, &g::FRIEDMAN]),
        use_one_of(STRETCHED.0, STRETCHED.1, &[&g::REPEATED_LOGS, &g::FRIEDMAN]),
        use_one_of(RANKED.0, RANKED.1, &[&g::FRIEDMAN]),
    ],
};

// Show an equivalence.

/// An answer that also decides what the test of equivalence must show.
const fn margin(title: &'static str, detail: &'static str, goal: &'static [Setting]) -> Answer {
    Answer { settings: goal, ..ask(title, detail, &COMPARED_TO_REFERENCE) }
}
/// What the test of equivalence must show.
static MARGIN: Question = Question {
    topic: "To show",
    text: "What do you want to show?",
    hint: "Choose the margin before the study: the largest effect that would still have no practical importance.",
    answers: &[
        margin(
            "An equivalence",
            "the effect stays between two margins",
            &[("goal", "equivalence")],
        ),
        margin(
            "A non-inferiority, higher is better",
            "a score, a yield: not lower than allowed",
            &[("goal", "higher")],
        ),
        margin(
            "A non-inferiority, lower is better",
            "a blood pressure, a delay: not higher than allowed",
            &[("goal", "lower")],
        ),
    ],
};
/// Data of a test of equivalence.
static COMPARED_TO_REFERENCE: Question = Question {
    topic: "Data",
    text: "What did you measure?",
    hint: "",
    answers: &[
        use_one_of(
            "Two groups of different subjects",
            "one of the two is the reference",
            &[&g::GROUPS_DIFFERENCE, &g::GROUPS_RATIO],
        ),
        use_one_of(
            "The same subjects twice",
            "crossover trial, before and after",
            &[&g::SUBJECTS_DIFFERENCE, &g::SUBJECTS_RATIO],
        ),
        use_one_of(
            "One group and a reference value",
            "a norm, a specification",
            &[&g::VALUE_DIFFERENCE, &g::VALUE_RATIO],
        ),
    ],
};

// Compare proportions.

/// What is counted.
static PROPORTIONS: Question = Question {
    topic: "Data",
    text: "What did you count?",
    hint: "",
    answers: &[
        use_one_of(
            "Yes or no, in two groups",
            "cured or not, with the drug or the placebo",
            &[&o::FISHER, &o::FISHER_AND_ODDS],
        ),
        use_one_of(
            "More groups, or more categories",
            "blood groups in three regions",
            &[&o::CHI_SQUARE, &o::FISHER_LARGER],
        ),
        use_one_of(
            "Yes or no, for increasing doses",
            "does the proportion follow the dose?",
            &[&o::PROPORTION_TREND],
        ),
        ask("Yes or no, in the same subjects", "before and after, several treatments", &CONDITIONS),
        use_one_of(
            "Yes or no, in two groups, by stratum",
            "several centers, sexes, or age groups",
            &[&o::STRATA_FROM_COUNTS, &o::STRATA_FROM_SUBJECTS],
        ),
        use_one_of(
            "Categories, against expected shares",
            "9:3:3:1 in genetics, 50% for a choice",
            &[&o::GOODNESS_OF_FIT, &o::BINOMIAL],
        ),
        use_one_of(
            "Numbers of events",
            "seizures, ticks, or colonies per subject",
            &[&o::POISSON, &o::NEGATIVE_BINOMIAL],
        ),
    ],
};
/// Conditions seen by the same subjects.
static CONDITIONS: Question = Question {
    topic: "Conditions",
    text: "How many times does each subject answer?",
    hint: "",
    answers: &[
        use_one_of("Twice", "before and after, two tests", &[&o::MCNEMAR]),
        use_one_of("Three times or more", "three treatments or more", &[&o::COCHRAN_Q]),
    ],
};

// Compare survival.

/// Curves or variables.
static SURVIVAL: Question = Question {
    topic: "Effect",
    text: "What may change the survival?",
    hint: "A subject whose event has not happened yet still counts: it is censored at its last visit.",
    answers: &[
        use_one_of(
            "The group",
            "curves of the groups, or of a single one",
            &[&o::KAPLAN_MEIER, &o::KAPLAN_MEIER_PAIRS],
        ),
        use_one_of("Several variables together", "treatment, age, and stage", &[&o::COX]),
    ],
};

// Relate or predict.

/// Relation between variables.
static RELATION: Question = Question {
    topic: "Relation",
    text: "What do you want to know?",
    hint: "",
    answers: &[
        ask("Whether two variables go together", "neither of them explains the other", &TOGETHER),
        use_one_of(
            "The same, other variables being equal",
            "at equal age, at equal weight",
            &[&o::PARTIAL_PEARSON, &o::PARTIAL_SPEARMAN],
        ),
        ask("How Y changes with X", "draw a line, predict Y from X", &OUTCOME_OF_X),
        ask(
            "How Y depends on several variables",
            "age, weight, and dose together",
            &OUTCOME_OF_VARIABLES,
        ),
    ],
};
/// Values of two variables that go together.
static TOGETHER: Question = Question {
    topic: "Values",
    text: "What do the two variables look like?",
    hint: "Draw the graph of the points before you answer.",
    answers: &[
        use_one_of(
            "Points along a straight line",
            "two measurements without extreme values",
            &[&o::PEARSON, &o::SPEARMAN],
        ),
        use_one_of(
            "Scores, extreme values, or a curve",
            "one rises or falls with the other",
            &[&o::SPEARMAN, &o::KENDALL],
        ),
    ],
};
/// Question on the variable to explain.
const OUTCOME: &str = "What is Y?";
/// A measurement to explain.
const MEASUREMENT: (&str, &str) = ("A measurement", "a weight, a concentration");
/// A yes or no to explain.
const YES_OR_NO: (&str, &str) = ("Yes or no", "cured or not, coded 1 and 0");
/// Variable explained by X.
static OUTCOME_OF_X: Question = Question {
    topic: "Y",
    text: OUTCOME,
    hint: "",
    answers: &[
        use_one_of(MEASUREMENT.0, MEASUREMENT.1, &[&o::STRAIGHT_LINE]),
        use_one_of(YES_OR_NO.0, YES_OR_NO.1, &[&o::LOGISTIC]),
    ],
};
/// Variable explained by several others.
static OUTCOME_OF_VARIABLES: Question = Question {
    topic: "Y",
    text: OUTCOME,
    hint: "",
    answers: &[
        use_one_of(MEASUREMENT.0, MEASUREMENT.1, &[&o::MULTIPLE_LINEAR]),
        use_one_of(YES_OR_NO.0, YES_OR_NO.1, &[&o::MULTIPLE_LOGISTIC]),
        use_one_of(
            "A number of events",
            "seizures, ticks, or colonies per subject",
            &[&o::POISSON, &o::NEGATIVE_BINOMIAL],
        ),
        use_one_of("A time until an event", "death, relapse, recovery", &[&o::COX]),
    ],
};

// Fit a curve.

/// What the curve is for.
static CURVE: Question = Question {
    topic: "Need",
    text: "What do you expect from the curve?",
    hint: "",
    answers: &[
        use_one_of("The parameters of a model", "EC50, Km, half-life", &[&o::MODEL_CURVE]),
        use_one_of(
            "Unknown amounts, read from standards",
            "ELISA, qPCR, protein assay",
            &[&o::STANDARD_CURVE],
        ),
        use_one_of("A straight line", "slope and intercept", &[&o::STRAIGHT_LINE]),
        use_one_of(
            "A smooth curve, without a model",
            "to show the course of the points",
            &[&o::SPLINE, &o::LOWESS],
        ),
        use_one_of("The area under the curve", "exposure to a drug, peaks", &[&o::AREA]),
    ],
};

// Measure an agreement.

/// What should agree.
static AGREEMENT: Question = Question {
    topic: "Between",
    text: "What should agree?",
    hint: "",
    answers: &[
        use_one_of(
            "Two methods of measurement",
            "a new device and the usual one",
            &[&o::BLAND_ALTMAN, &o::CONCORDANCE, &o::DEMING, &o::PASSING_BABLOK],
        ),
        use_one_of(
            "Two raters who choose a category",
            "grades, positive or negative",
            &[&o::PLAIN_KAPPA, &o::WEIGHTED_KAPPA],
        ),
        use_one_of(
            "Three raters or more, same question",
            "each of them chooses a category",
            &[&o::FLEISS_KAPPA],
        ),
        use_one_of(
            "Raters who give a number",
            "or the same measurement repeated",
            &[&o::INTRACLASS],
        ),
        use_one_of(
            "The items of a questionnaire",
            "do they measure the same thing?",
            &[&o::CONSISTENCY],
        ),
    ],
};

// Assess a diagnostic test.

/// What the diagnostic test gives.
static DIAGNOSIS: Question = Question {
    topic: "Result",
    text: "What does the diagnostic test give?",
    hint: "",
    answers: &[
        use_one_of("A number", "which threshold separates the patients?", &[&o::ROC]),
        use_one_of(
            "Positive or negative",
            "sensitivity, specificity, predictive values",
            &[&o::SENSITIVITY],
        ),
        use_one_of(
            "Several markers to compare",
            "which one separates the patients best?",
            &[&o::ROC_CURVES],
        ),
    ],
};

// Describe data.

/// What to describe.
static DESCRIPTION: Question = Question {
    topic: "To see",
    text: "What do you want to see?",
    hint: "",
    answers: &[
        use_one_of(
            "The center and the spread",
            "mean, SD, median, confidence interval",
            &[&o::SUMMARY],
        ),
        use_one_of(
            "The shape of the distribution",
            "histogram, number of values per interval",
            &[&o::HISTOGRAM],
        ),
        use_one_of("Whether the values look normal", "QQ plot, normality tests", &[&o::NORMALITY]),
    ],
};

// Explore many variables.

/// What to look for.
static EXPLORATION: Question = Question {
    topic: "To find",
    text: "What are you looking for?",
    hint: "",
    answers: &[
        use_one_of(
            "A few variables that sum up the others",
            "principal components",
            &[&o::COMPONENTS],
        ),
        use_one_of(
            "Subjects that look alike",
            "clusters, heat map",
            &[&o::TREE_OF_CLUSTERS, &o::K_MEANS],
        ),
        use_one_of(
            "True discoveries in a list of P values",
            "false discovery rate",
            &[&o::DISCOVERIES],
        ),
    ],
};
