//! Declarative parameter schemas. The user interface builds every analysis dialog from
//! these descriptions, so adding an analysis never requires writing dialog code.

use variance_core::format::PValueStyle;
use variance_core::params::{ParamSet, ParamValue};

/// Kind and default of a parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamKind {
    /// Check box.
    Bool(bool),
    /// Real number within bounds.
    Number {
        /// Default.
        default: f64,
        /// Minimum.
        min: f64,
        /// Maximum.
        max: f64,
    },
    /// Integer within bounds.
    Integer {
        /// Default.
        default: i64,
        /// Minimum.
        min: i64,
        /// Maximum.
        max: i64,
    },
    /// Exclusive choice: `(identifier, label)` pairs.
    Choice {
        /// Default identifier.
        default: &'static str,
        /// Options.
        options: &'static [(&'static str, &'static str)],
    },
    /// Single-line text.
    Text(&'static str),
    /// Multi-line text (equations, constraint lists…).
    MultiText(&'static str),
    /// One data set of the input table (index).
    Dataset(usize),
    /// Several data sets of the input table (indices).
    Datasets,
    /// An equation of the library (by name) or a user equation.
    Equation(&'static str),
}

/// One parameter of an analysis dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamSpec {
    /// Key in the [`ParamSet`].
    pub key: &'static str,
    /// Label shown in the dialog.
    pub label: &'static str,
    /// Dialog tab.
    pub tab: &'static str,
    /// Kind and default.
    pub kind: ParamKind,
    /// Optional help text (tooltip).
    pub help: &'static str,
    /// Greyed out (and ignored by the analysis) while one of these choices has one of these
    /// values: `(key, values)`.
    pub disabled_when: &'static [(&'static str, &'static [&'static str])],
}

impl ParamSpec {
    /// Shorthand constructor.
    pub const fn new(
        key: &'static str,
        label: &'static str,
        tab: &'static str,
        kind: ParamKind,
    ) -> Self {
        Self { key, label, tab, kind, help: "", disabled_when: &[] }
    }

    /// The same parameter, greyed out while `key` has one of `values` (several calls add
    /// conditions; any of them disables it).
    #[must_use]
    pub const fn disabled_when(
        mut self,
        conditions: &'static [(&'static str, &'static [&'static str])],
    ) -> Self {
        self.disabled_when = conditions;
        self
    }

    /// Whether the parameter is greyed out with these parameter values.
    pub fn is_disabled(&self, params: &ParamSet) -> bool {
        self.disabled_when.iter().any(|(k, values)| {
            let v = match params.0.get(*k) {
                Some(ParamValue::Bool(b)) => {
                    if *b {
                        "true"
                    } else {
                        "false"
                    }
                }
                _ => params.str(k, ""),
            };
            values.contains(&v)
        })
    }

    /// Default value of this parameter.
    pub fn default_value(&self) -> ParamValue {
        match &self.kind {
            ParamKind::Bool(b) => ParamValue::Bool(*b),
            ParamKind::Number { default, .. } => ParamValue::Number(*default),
            ParamKind::Integer { default, .. } => ParamValue::Number(*default as f64),
            ParamKind::Choice { default, .. } => ParamValue::Text(default.to_string()),
            ParamKind::Text(s) | ParamKind::MultiText(s) | ParamKind::Equation(s) => {
                ParamValue::Text(s.to_string())
            }
            ParamKind::Dataset(i) => ParamValue::Number(*i as f64),
            ParamKind::Datasets => ParamValue::Numbers(Vec::new()),
        }
    }
}

/// Builds the default parameter set of a schema.
pub fn defaults(specs: &[ParamSpec]) -> ParamSet {
    let mut p = ParamSet::new();
    for s in specs {
        p.set(s.key, s.default_value());
    }
    p
}

/// The styles of the P values, by key.
const P_STYLES: &[(&str, &str)] = &[
    ("standard", "Standard: 4 decimals, * to ****"),
    ("detailed", "Detailed: 6 decimals, * to ****"),
    ("apa", "APA: no leading zero, * to ***"),
    ("nejm", "NEJM: 2 or 3 decimals, * to ***"),
];

/// Output options shared by every analysis (significant digits, P value style).
pub fn output_options() -> Vec<ParamSpec> {
    vec![
        ParamSpec::new(
            "digits",
            "Significant digits",
            "Options",
            ParamKind::Integer { default: 4, min: 1, max: 15 },
        ),
        ParamSpec::new(
            "p_style",
            "P value format",
            "Options",
            ParamKind::Choice { default: "standard", options: P_STYLES },
        ),
    ]
}

/// Confidence level parameter.
pub fn confidence_param() -> ParamSpec {
    ParamSpec::new(
        "confidence",
        "Confidence level (%)",
        "Options",
        ParamKind::Number { default: 95.0, min: 50.0, max: 99.99 },
    )
}

/// Significance level parameter.
pub fn alpha_param() -> ParamSpec {
    ParamSpec::new(
        "alpha",
        "Significance level (alpha)",
        "Options",
        ParamKind::Number { default: 0.05, min: 0.0001, max: 0.5 },
    )
}

/// Tail choice.
pub fn tail_param() -> ParamSpec {
    ParamSpec::new(
        "tail",
        "P value",
        "Options",
        ParamKind::Choice {
            default: "two",
            options: &[
                ("two", "Two-tailed"),
                ("greater", "One-tailed (second group greater)"),
                ("less", "One-tailed (second group smaller)"),
            ],
        },
    )
}

/// Reads the shared output options.
pub fn read_output(p: &ParamSet) -> (usize, PValueStyle) {
    (p.usize("digits", 4).clamp(1, 15), PValueStyle::from_key(p.str("p_style", "standard")))
}

/// Confidence level as a fraction (accepts 95 or 0.95).
pub fn read_confidence(p: &ParamSet) -> f64 {
    let c = p.f64("confidence", 95.0);
    if c > 1.0 { (c / 100.0).clamp(0.5, 0.9999) } else { c.clamp(0.5, 0.9999) }
}

/// Tail of the test.
pub fn read_tail(p: &ParamSet) -> variance_stats::Tail {
    match p.str("tail", "two") {
        "greater" => variance_stats::Tail::Greater,
        "less" => variance_stats::Tail::Less,
        _ => variance_stats::Tail::Two,
    }
}
