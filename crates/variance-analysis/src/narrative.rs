//! Narrative results: the conclusion of each test written in sentences, in a tab of its own
//! ("Narrative results"), after the tables of numbers.

use crate::spec::read_output;
use variance_core::format::{PValueStyle, format_p, format_sig};
use variance_core::params::ParamSet;
use variance_core::results::{ResultBook, ResultTab, ResultValue, RowStyle};

/// Name of the tab.
pub(crate) const TAB: &str = "Narrative results";

/// Words that qualify a P value against the significance level `alpha`.
pub(crate) fn verdict(p: f64, alpha: f64) -> String {
    if p >= alpha {
        if p < 0.1 && alpha >= 0.05 {
            format!("not significant at the {alpha} level, though P < 0.1")
        } else {
            format!("not significant at the {alpha} level")
        }
    } else if p < 0.001 {
        "highly significant (P < 0.001)".into()
    } else if p < 0.01 {
        "significant (P < 0.01)".into()
    } else {
        format!("significant (P < {alpha})")
    }
}

/// The probability of a result at least as extreme under the null hypothesis, in percent:
/// "23%", "8.1%", "less than 0.01%".
pub(crate) fn chance(p: f64) -> String {
    if p < 0.0001 {
        return "less than 0.01%".into();
    }
    format!("{}%", format_sig(100.0 * p, 2))
}

/// A percentage written with three significant digits.
pub(crate) fn percent(fraction: f64) -> String {
    format!("{}%", format_sig(100.0 * fraction, 3))
}

/// Sentences of the tests of an analysis.
pub(crate) struct Narrative {
    tab: ResultTab,
    alpha: f64,
    style: PValueStyle,
}

impl Narrative {
    /// Narrative of an analysis with these parameters (significance level, P value style).
    pub(crate) fn new(params: &ParamSet) -> Self {
        let (_, style) = read_output(params);
        Self { tab: ResultTab::new(TAB, Vec::new()), alpha: params.f64("alpha", 0.05), style }
    }

    /// A question, in bold, opening a paragraph.
    pub(crate) fn question(&mut self, q: impl Into<String>) {
        if !self.tab.rows.is_empty() {
            self.tab.blank();
        }
        self.tab.header(q);
    }

    /// A paragraph.
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.tab.paragraph(text);
    }

    /// The P value of a test and what it means: "P = 0.0123. If {null}, the probability of
    /// observing {observing} by chance alone, with samples of this size, would be 1.2%.
    /// {subject} significant (P < 0.05)."
    pub(crate) fn test(&mut self, p: f64, null: &str, observing: &str, subject: &str) {
        if !p.is_finite() {
            return;
        }
        let text = format!(
            "{} If {null}, the probability of observing {observing} by chance alone, with samples of this size, would be {}. {subject} {}.",
            self.p_value(p),
            chance(p),
            verdict(p, self.alpha)
        );
        self.say(text);
    }

    /// Whether the matching (pairing, repeated measures) was effective.
    pub(crate) fn matching(&mut self, p: f64) {
        if !p.is_finite() {
            return;
        }
        self.question("Effectiveness of the matching");
        let text = format!(
            "{} If the matching were not effective, the probability of observing this much variation between subjects by chance alone would be {}. {}",
            self.p_value(p),
            chance(p),
            if p < self.alpha {
                "The matching was effective."
            } else {
                "The matching did not reduce the variability: an unmatched analysis would lose little power."
            }
        );
        self.say(text);
    }

    /// "P = 0.0123" or "P < 0.0001", in the P value style of the analysis.
    pub(crate) fn p_equals(&self, p: f64) -> String {
        let s = format_p(p, self.style);
        match s.strip_prefix('<') {
            Some(rest) => format!("P < {rest}"),
            None => format!("P = {s}"),
        }
    }

    /// Words that qualify a P value against the significance level of the analysis.
    pub(crate) fn verdict(&self, p: f64) -> String {
        verdict(p, self.alpha)
    }

    /// "P = 0.0123." or "P < 0.0001."
    pub(crate) fn p_value(&self, p: f64) -> String {
        format!("{}.", self.p_equals(p))
    }

    /// Whether `p` is below the significance level.
    pub(crate) fn significant(&self, p: f64) -> bool {
        p < self.alpha
    }

    /// The tab (`None` when nothing was said).
    pub(crate) fn finish(self) -> Option<ResultTab> {
        self.tab.rows.iter().any(|r| r.style == RowStyle::Paragraph).then_some(self.tab)
    }
}

/// P value in the cell `col` of the row labelled `label` (the first row with that label after
/// the header `after`, when given).
pub(crate) fn p_in(tab: &ResultTab, after: Option<&str>, label: &str, col: usize) -> Option<f64> {
    let start = match after {
        Some(h) => tab.rows.iter().position(|r| r.style == RowStyle::Header && r.label == h)? + 1,
        None => 0,
    };
    tab.rows[start..].iter().find(|r| r.label == label).and_then(|r| match r.cells.get(col) {
        Some(ResultValue::P(p)) if p.is_finite() => Some(*p),
        _ => None,
    })
}

/// Cell `col` of the row `label` in the section of `tab` whose title starts with `header`.
fn section_value<'a>(
    tab: &'a ResultTab,
    header: &str,
    label: &str,
    col: usize,
) -> Option<&'a ResultValue> {
    let start =
        tab.rows.iter().position(|r| r.style == RowStyle::Header && r.label.starts_with(header))?
            + 1;
    tab.rows[start..]
        .iter()
        .take_while(|r| r.style != RowStyle::Header)
        .find(|r| r.label == label)?
        .cells
        .get(col)
}

/// Interval of a cell, if it holds one.
fn interval_of(v: Option<&ResultValue>) -> Option<(f64, f64)> {
    match v {
        Some(ResultValue::Interval(a, b)) => Some((*a, *b)),
        _ => None,
    }
}

/// Text of a cell, if it holds some.
fn text_of(v: Option<&ResultValue>) -> Option<&str> {
    match v {
        Some(ResultValue::Text(s)) if !s.is_empty() => Some(s.as_str()),
        _ => None,
    }
}

/// Narrative results of the analyses that do not write their own, read from their tabs:
/// multiple regressions (linear, Poisson, negative binomial, logistic), Cox regression, nonlinear regression
/// and ROC curves.
pub(crate) fn from_book(id: &str, book: &ResultBook, params: &ParamSet) -> Option<ResultTab> {
    let mut n = Narrative::new(params);
    let digits = read_output(params).0;
    let level = crate::build::ci_label(crate::spec::read_confidence(params))
        .replace(" CI", " confidence interval");
    match id {
        "multiple_linear" | "multiple_logistic" | "cox" => {
            model_story(&mut n, id, book, digits, &level);
        }
        "nonlin" | "interpolate" => nonlin_story(&mut n, book, digits),
        "roc" => roc_story(&mut n, book, digits, &level),
        _ => return None,
    }
    n.finish()
}

/// Regression models: the overall test, each variable, the comparison with a simpler model.
fn model_story(n: &mut Narrative, id: &str, book: &ResultBook, digits: usize, level: &str) {
    let find = |name: &str| book.tabs.iter().find(|t| t.name == name);
    let estimates = find("Parameter estimates");
    match id {
        "multiple_linear" => {
            if let Some(est) = estimates {
                linear_fit_story(n, est, digits);
                count_fit_story(n, est);
            }
        }
        "multiple_logistic" => {
            if let Some(g) = find("Goodness of fit") {
                logistic_fit_story(n, g, digits);
            }
        }
        _ => {
            if let Some(t) = find("Model tests") {
                cox_fit_story(n, t, digits);
            }
        }
    }
    let (ratios, ratio) = match id {
        "multiple_logistic" => (find("Odds ratios"), "odds ratio"),
        "cox" => (find("Hazard ratios"), "hazard ratio"),
        _ => (find("Rate ratios"), "rate ratio"),
    };
    if let Some(est) = estimates {
        effects_story(n, est, (ratios, ratio), digits, level);
    }
    if let Some(c) = find("Comparison of models") {
        comparison_story(n, c, digits);
    }
}

/// Multiple linear regression: whether the model fits better than a horizontal line, and
/// the share of the variance it accounts for.
fn linear_fit_story(n: &mut Narrative, est: &ResultTab, digits: usize) {
    let f = |v: f64| format_sig(v, digits);
    let Some(p) = p_in(est, Some("Is the model better than a horizontal line?"), "P value", 0)
    else {
        return;
    };
    n.question("Does the model fit the data better than a horizontal line?");
    if let Some(r2) = number_in(est, "R squared") {
        let adjusted = number_in(est, "Adjusted R squared")
            .map_or(String::new(), |a| format!(", adjusted R squared = {}", f(a)));
        n.say(format!(
            "The model accounts for {} of the variance of the response (R squared = {}{adjusted}).",
            percent(r2),
            f(r2)
        ));
    }
    n.test(
        p,
        "all the coefficients but the intercept were zero",
        "a fit at least this good",
        "The model is",
    );
}

/// Poisson and negative binomial regressions: whether the variables predict the counts, and
/// whether the counts vary more than a Poisson distribution allows once they are taken into
/// account.
fn count_fit_story(n: &mut Narrative, est: &ResultTab) {
    for (label, question, null) in [
        (
            "Likelihood ratio χ² vs intercept only",
            "Does the model predict the counts better than the intercept alone?",
            "the variables had no effect on the counts",
        ),
        (
            "Likelihood ratio χ² vs all coefficients zero",
            "Does the model predict the counts better than a mean of 1 for every subject?",
            "all the coefficients were zero",
        ),
    ] {
        if let Some(p) = p_in(est, None, label, 4) {
            n.question(question);
            n.test(p, null, "an improvement at least this large", "The model is");
        }
    }
    let label = "Overdispersion test vs Poisson (LR χ²)";
    if let Some(p) = p_in(est, None, label, 4) {
        n.question("Do the counts vary more than a Poisson distribution allows?");
        n.test(
            p,
            "the counts followed a Poisson distribution",
            "an improvement of the fit at least this large with the negative binomial distribution",
            "The overdispersion is",
        );
    }
}

/// Multiple logistic regression: whether the model predicts better than the intercept
/// alone, and the area under the ROC curve (tab `g`, its goodness of fit).
fn logistic_fit_story(n: &mut Narrative, g: &ResultTab, digits: usize) {
    if let Some(p) = p_in(g, None, "Log likelihood ratio (G squared)", 1) {
        n.question("Does the model predict the outcome better than the intercept alone?");
        n.test(
            p,
            "the variables had no effect on the outcome",
            "an improvement at least this large",
            "The model is",
        );
    }
    if let Some(auc) = number_in(g, "Area under the ROC curve") {
        n.say(format!(
            "The area under the ROC curve of the predicted probabilities is {}.",
            format_sig(auc, digits)
        ));
    }
}

/// Cox regression: whether the covariates predict survival, and Harrell's C (tab `t`, the
/// tests of the model).
fn cox_fit_story(n: &mut Narrative, t: &ResultTab, digits: usize) {
    if let Some(p) = p_in(t, None, "Partial likelihood ratio test", 2) {
        n.question("Does the model predict survival better than no covariate at all?");
        n.test(
            p,
            "the covariates had no effect on the hazard",
            "an improvement at least this large",
            "The model is",
        );
    }
    if let Some(c) = number_in(t, "Harrell's C (concordance)") {
        n.say(format!(
            "Harrell's C is {}: the model orders correctly the survival times of {} of the pairs of subjects that can be compared.",
            format_sig(c, digits),
            percent(c)
        ));
    }
}

/// The effect of each variable, the others being held constant: its ratio (odds, hazard or
/// rate ratio, from the tab `ratios`) or else its coefficient, with its P value.
fn effects_story(
    n: &mut Narrative,
    est: &ResultTab,
    (ratios, ratio): (Option<&ResultTab>, &str),
    digits: usize,
    level: &str,
) {
    let mut asked = false;
    // The coefficients come first; the goodness of fit and the overall tests follow a header.
    for r in est.rows.iter().take_while(|r| r.style != RowStyle::Header) {
        if r.style != RowStyle::Normal || r.label.eq_ignore_ascii_case("intercept") {
            continue;
        }
        let Some(ResultValue::P(p)) = r.cells.get(4) else { continue };
        if !p.is_finite() {
            continue;
        }
        if !asked {
            n.question("Which variables matter, the others being held constant?");
            asked = true;
        }
        let effect = match ratios.and_then(|t| t.find(&r.label)) {
            Some(row) => match row.cells.first() {
                Some(ResultValue::Number(v)) => format!(
                    "{ratio} = {}",
                    with_interval(*v, interval_of(row.cells.get(1)), level, digits)
                ),
                _ => String::new(),
            },
            None => match r.cells.first() {
                Some(ResultValue::Number(v)) => format!(
                    "coefficient = {}",
                    with_interval(*v, interval_of(r.cells.get(2)), level, digits)
                ),
                _ => String::new(),
            },
        };
        n.say(format!(
            "{}: {effect}, {}; the effect is {}.",
            r.label,
            n.p_equals(*p),
            n.verdict(*p)
        ));
    }
}

/// The comparison of the full model with the simpler one (tab `c`).
fn comparison_story(n: &mut Narrative, c: &ResultTab, digits: usize) {
    let simpler = text_of(c.find("Simpler model").and_then(|r| r.cells.first()))
        .unwrap_or("the simpler model")
        .to_string();
    if let Some(p) = p_in(c, None, "P value", 0) {
        n.question(format!("Is the full model better than the model {simpler}?"));
        n.test(
            p,
            "the simpler model were correct",
            "an improvement of the fit at least this large",
            "The improvement is",
        );
    }
    if let Some(w) = number_in(c, "Probability the full model is better (%)") {
        n.say(format!(
            "The information criterion gives the full model a {}% probability of being the better one.",
            format_sig(w, digits)
        ));
    }
}

/// Nonlinear regression: the fit of each data set, the comparisons of models and of data sets.
fn nonlin_story(n: &mut Narrative, book: &ResultBook, digits: usize) {
    let f = |v: f64| format_sig(v, digits);
    if let Some(main) = book.tabs.first() {
        for (s, title) in main.columns.iter().enumerate() {
            let r2 = match section_value(main, "Goodness of Fit", "R squared", s) {
                Some(ResultValue::Number(x)) if x.is_finite() => Some(*x),
                _ => None,
            };
            let status = text_of(main.find("Status").and_then(|r| r.cells.get(s)));
            if r2.is_none() && status.is_none() {
                continue;
            }
            n.question(format!("How well does the curve fit {title}?"));
            let mut text = match r2 {
                Some(r2) => format!(
                    "The curve accounts for {} of the variance of Y (R squared = {})",
                    percent(r2),
                    f(r2)
                ),
                None => "The fit has no R squared".to_string(),
            };
            if let Some(st) = status {
                text.push_str(&format!("; status of the fit: {st}"));
            }
            text.push('.');
            n.say(text);
        }
    }
    if let Some(c) = book.tabs.iter().find(|t| t.name == "Comparison of models") {
        for (s, title) in c.columns.iter().enumerate() {
            let preferred = text_of(c.find("Preferred model").and_then(|r| r.cells.get(s)));
            let p = p_in(c, None, "P value", s);
            let probability = number_at(c, "Probability simpler model is correct (%)", s);
            if preferred.is_none() && p.is_none() && probability.is_none() {
                continue;
            }
            n.question(format!("Which model fits {title} best?"));
            if let Some(p) = p {
                n.test(
                    p,
                    "the simpler model were correct",
                    "a fit at least this much better with the more complex model",
                    "The improvement is",
                );
            } else if let Some(w) = probability {
                n.say(format!(
                    "The information criterion (AICc) gives the simpler model a {}% probability of being correct.",
                    f(w)
                ));
            }
            if let Some(m) = preferred {
                n.say(format!("Preferred model: {m}."));
            }
        }
    }
    if let Some(c) = book.tabs.iter().find(|t| t.name == "Comparison of data sets") {
        let question = c
            .rows
            .iter()
            .find(|r| r.style == RowStyle::Header)
            .map_or("Difference between the data sets", |r| r.label.as_str())
            .to_string();
        if let Some(p) = p_in(c, None, "P value", 0) {
            n.question(question);
            let null = text_of(c.find("Null hypothesis").and_then(|r| r.cells.first()))
                .map_or("the null hypothesis were true".to_string(), |h| {
                    format!("the null hypothesis were true ({})", h.to_lowercase())
                });
            n.test(p, &null, "differences this large (or larger)", "The difference is");
            if let Some(m) = text_of(c.find("Preferred model").and_then(|r| r.cells.first())) {
                n.say(format!("Preferred model: {m}."));
            }
        }
    }
}

/// ROC curve: the area under the curve and the best cutoff.
fn roc_story(n: &mut Narrative, book: &ResultBook, digits: usize, level: &str) {
    let Some(area) = book.tabs.iter().find(|t| t.name == "Area under the ROC curve") else {
        return;
    };
    let Some(auc) = number_in(area, "Area") else { return };
    n.question("Does the test discriminate the patients from the controls?");
    let interval = area
        .rows
        .iter()
        .find(|r| r.label.ends_with("% CI"))
        .and_then(|r| interval_of(r.cells.first()));
    n.say(format!(
        "The area under the ROC curve is {} (0.5: no discrimination, 1: perfect).",
        with_interval(auc, interval, level, digits)
    ));
    if let Some(p) = p_in(area, None, "P value", 0) {
        n.test(p, "the area were 0.5", "an area this far from 0.5", "The discrimination is");
    }
    if let (Some(j), Some(cut)) = (
        number_in(area, "Maximum Youden index"),
        text_of(area.find("Cutoff").and_then(|r| r.cells.first())),
    ) {
        n.say(format!(
            "The cutoff {cut} gives the largest Youden index (sensitivity + specificity − 1 = {}).",
            format_sig(j, digits)
        ));
    }
}

/// Number in column `col` of the row labelled `label`.
pub(crate) fn number_at(tab: &ResultTab, label: &str, col: usize) -> Option<f64> {
    tab.find(label).and_then(|r| r.cells.get(col)).and_then(|v| match v {
        ResultValue::Number(x) if x.is_finite() => Some(*x),
        _ => None,
    })
}

/// "1.23 (95% CI: 0.456 to 2.01)": a value with its interval, if any.
pub(crate) fn with_interval(
    value: f64,
    interval: Option<(f64, f64)>,
    level: &str,
    digits: usize,
) -> String {
    let f = |v: f64| format_sig(v, digits);
    match interval {
        Some((a, b)) if a.is_finite() || b.is_finite() => {
            format!("{} ({level}: {} to {})", f(value), f(a), f(b))
        }
        _ => f(value),
    }
}

/// The name of the test of a results tab: its last section title before the first P value.
pub(crate) fn test_name(tab: &ResultTab) -> Option<&str> {
    tab.rows
        .iter()
        .take_while(|r| r.label != "P value")
        .filter(|r| r.style == RowStyle::Header)
        .last()
        .map(|r| r.label.as_str())
}

/// Number in the first cell of the row labelled `label`.
pub(crate) fn number_in(tab: &ResultTab, label: &str) -> Option<f64> {
    tab.find(label).and_then(|r| r.cells.first()).and_then(|v| match v {
        ResultValue::Number(x) if x.is_finite() => Some(*x),
        _ => None,
    })
}

/// Narrative of a two- or three-way ANOVA from its ANOVA table (columns: SS, DF, MS, F,
/// P value, summary, share of the total variation). `factors` are the names of the factors, rows
/// first.
pub(crate) fn factorial_anova(
    anova: &ResultTab,
    params: &ParamSet,
    factors: &[&str],
    interaction: bool,
) -> Option<ResultTab> {
    let mut n = Narrative::new(params);
    let two = factors.len() == 2;
    if !interaction {
        n.question(if two { "Model without interaction" } else { "Model without interactions" });
        n.say(if two {
            format!(
                "This model has no interaction term: it supposes that any effect of {} is identical whatever the level of {}, and conversely.",
                factors[0], factors[1]
            )
        } else {
            "This model has no interaction terms: it supposes that any effect of a factor is identical whatever the levels of the others.".to_string()
        });
    }
    // An interaction found significant makes the main effects that follow hard to interpret.
    let (mut interacting, mut noted) = (false, false);
    let col = |name: &str| anova.columns.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (p_col, share_col) = (col("P value"), col("Share of the total variation (%)"));
    for r in &anova.rows {
        let Some(p) = (match r.cells.get(p_col) {
            Some(ResultValue::P(p)) if p.is_finite() => Some(*p),
            _ => None,
        }) else {
            continue;
        };
        let share = r.cells.get(share_col).and_then(|v| match v {
            ResultValue::Number(x) if x.is_finite() => Some(*x / 100.0),
            _ => None,
        });
        let accounts = |who: &str| {
            share.map(|s| format!("{who} explains {} of the total variance.", percent(s)))
        };
        let label = r.label.as_str();
        if label == "Subject" {
            n.matching(p);
        } else if label == "Interaction" || label.contains(" × ") {
            let parts: Vec<&str> = label.split(" × ").collect();
            n.question(match parts.len() {
                1 if two => {
                    format!(
                        "Is the effect of {} the same at every level of {}?",
                        factors[1], factors[0]
                    )
                }
                2 => format!(
                    "Does the effect of {} depend on {}? ({label} interaction)",
                    parts[0], parts[1]
                ),
                _ => format!("Is there a three-way interaction ({label})?"),
            });
            if let Some(a) = accounts(label) {
                n.say(a);
            }
            let null = if label == "Interaction" {
                "the factors do not interact".to_string()
            } else {
                format!("there is no {label} interaction overall")
            };
            n.test(p, &null, "so much interaction", "The interaction is");
            interacting |= n.significant(p);
        } else if factors.contains(&label) {
            if interacting && !noted {
                n.say(if two {
                    format!(
                        "The interaction being significant, the effects of {} and {} depend on each other: read their P values below with caution.",
                        factors[0], factors[1]
                    )
                } else {
                    "At least one interaction being significant, the main effects depend on other factors: read their P values below with caution.".to_string()
                });
                noted = true;
            }
            n.question(format!("Is there an effect of {label}?"));
            if let Some(a) = accounts(label) {
                n.say(a);
            }
            n.test(
                p,
                &format!("{label} has no overall effect"),
                "an effect at least this large",
                "The effect is",
            );
        }
    }
    if let Some(pm) = p_in(anova, Some("Effectiveness of the matching"), "P value", 0) {
        n.matching(pm);
    }
    n.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_p_values() {
        assert_eq!(verdict(0.00002, 0.05), "highly significant (P < 0.001)");
        assert_eq!(verdict(0.004, 0.05), "significant (P < 0.01)");
        assert_eq!(verdict(0.03, 0.05), "significant (P < 0.05)");
        assert_eq!(verdict(0.07, 0.05), "not significant at the 0.05 level, though P < 0.1");
        assert_eq!(verdict(0.07, 0.01), "not significant at the 0.01 level");
        assert_eq!(verdict(0.4, 0.05), "not significant at the 0.05 level");
        assert_eq!(chance(0.00001), "less than 0.01%");
        assert_eq!(chance(0.2345), "23%");
        assert_eq!(chance(0.0812), "8.1%");
        assert_eq!(chance(0.11), "11%");
        assert_eq!(chance(0.012), "1.2%");
        assert_eq!(percent(0.12345), "12.3%");
    }
}
