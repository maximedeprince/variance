//! The model fitted: a library or custom equation, the constraints on its parameters, and
//! their initial values (automatic rules or values typed by the user).

use crate::equations::{self, LibEquation, eval_rule};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_expr::Equation;

/// The equation fitted when none is chosen.
pub(crate) const DEFAULT_EQUATION: &str = "Agonist, log dose, variable slope (4PL)";

/// Constraint of one parameter: fixed (to a value, to a constant of each data set or to the column
/// title), shared between the data sets, or bounded.
#[derive(Debug, Clone, Default)]
pub(super) struct Rule {
    pub(super) fixed: Option<f64>,
    /// Library rule computing a constant from each data set (`MeanX`, `Time0`, `X0`…).
    pub(super) fixed_from_data: Option<&'static str>,
    pub(super) column_title: bool,
    pub(super) shared: bool,
    pub(super) lo: f64,
    pub(super) hi: f64,
}

/// A resolved model: equation plus its library metadata.
pub(crate) struct Model {
    pub eq: Equation,
    pub lib: Option<&'static LibEquation>,
    pub name: String,
    /// Initial value rules of a saved user equation (parameter, expression).
    pub user_init: Vec<(String, String)>,
}

/// The equation named by the option `key`: the custom equation of the option `custom_key` when it
/// is filled, else an equation saved in the project, else one of the library.
pub(crate) fn resolve_model(
    input: &AnalysisInput<'_>,
    key: &str,
    custom_key: &str,
) -> AnalysisResult<Model> {
    let custom = input.params.str(custom_key, "").trim().to_string();
    if !custom.is_empty() {
        let eq =
            Equation::parse(&custom).map_err(|e| input_err(format!("custom equation: {e}")))?;
        return Ok(Model { eq, lib: None, name: "Custom equation".into(), user_init: Vec::new() });
    }
    let name = input.params.str(key, DEFAULT_EQUATION).to_string();
    if let Some(u) = input.project.equations.iter().find(|e| e.name.eq_ignore_ascii_case(&name)) {
        let eq = Equation::parse(&u.source).map_err(|e| input_err(format!("{}: {e}", u.name)))?;
        return Ok(Model {
            eq,
            lib: None,
            name: u.name.clone(),
            user_init: u.initial_rules.clone(),
        });
    }
    let lib =
        equations::find(&name).ok_or_else(|| input_err(format!("unknown equation '{name}'")))?;
    let eq = Equation::parse(lib.source).map_err(|e| input_err(format!("{}: {e}", lib.name)))?;
    Ok(Model { eq, lib: Some(lib), name: lib.name.to_string(), user_init: Vec::new() })
}

/// Constraints of the parameters. With `lenient`, lines naming another parameter are skipped
/// (constraints written for another model).
pub(super) fn parse_rules(model: &Model, text: &str, lenient: bool) -> AnalysisResult<Vec<Rule>> {
    let names = model.eq.parameters();
    let mut rules: Vec<Rule> = names
        .iter()
        .map(|_| Rule { lo: f64::NEG_INFINITY, hi: f64::INFINITY, ..Default::default() })
        .collect();
    if let Some(lib) = model.lib {
        for (i, n) in names.iter().enumerate() {
            if lib.column_title.iter().any(|c| c.eq_ignore_ascii_case(n)) {
                rules[i].column_title = true;
            }
            if lib.fixed.iter().any(|c| c.eq_ignore_ascii_case(n)) {
                // Computed from each data set when the problem is built.
                rules[i].fixed_from_data = Some(
                    lib.init
                        .iter()
                        .find(|(p, _)| p.eq_ignore_ascii_case(n))
                        .map_or("0", |(_, r)| *r),
                );
            }
        }
    }
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let lower = line.to_ascii_lowercase();
        let idx = names.iter().position(|n| {
            lower.starts_with(&n.to_ascii_lowercase())
                && lower[n.len()..].trim_start().starts_with(['=', '<', '>', 's', 'c'])
        });
        let Some(i) = idx else {
            if lenient {
                continue;
            }
            return Err(input_err(format!("constraint '{line}': unknown parameter")));
        };
        let rest = line[names[i].len()..].trim();
        let rest_l = rest.to_ascii_lowercase();
        if rest_l.starts_with("shared") {
            rules[i].shared = true;
        } else if rest_l.contains("column title") {
            rules[i].column_title = true;
        } else if let Some(v) = rest.strip_prefix('=') {
            rules[i].fixed = Some(
                variance_expr::eval_constant(v)
                    .map_err(|e| input_err(format!("constraint '{line}': {e}")))?,
            );
            rules[i].column_title = false;
        } else if let Some(v) = rest.strip_prefix('>').map(|s| s.trim_start_matches('=')) {
            rules[i].lo = variance_expr::eval_constant(v)
                .map_err(|e| input_err(format!("constraint '{line}': {e}")))?;
        } else if let Some(v) = rest.strip_prefix('<').map(|s| s.trim_start_matches('=')) {
            rules[i].hi = variance_expr::eval_constant(v)
                .map_err(|e| input_err(format!("constraint '{line}': {e}")))?;
        } else {
            return Err(input_err(format!("constraint '{line}' not understood")));
        }
    }
    Ok(rules)
}

/// Initial value rule of a parameter that has no rule of its own, guessed from its name (bottom,
/// top, EC50, slope…).
pub(crate) fn generic_rule(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("bottom") || n.contains("min") || n == "y0" {
        "YMIN"
    } else if n.contains("top")
        || n.contains("max")
        || n.contains("plateau")
        || n.contains("amplitude")
        || n.contains("span")
    {
        "YMAX"
    } else if n.contains("ec50")
        || n.contains("ic50")
        || n.starts_with("kd")
        || n.starts_with("km")
        || n.contains("center")
        || n.contains("mean")
    {
        "XATYMID"
    } else if n.contains("hill") {
        "1"
    } else if n.contains("slope") {
        "SLOPE"
    } else if n.contains("intercept") {
        "INTERCEPT"
    } else if n.starts_with('k') {
        "1/XRANGE"
    } else {
        "1"
    }
}

/// Initial value of the parameter `name`: the value entered by the user (`overrides`), else the
/// rule of the saved equation, of the library or guessed from the name, computed from the summary
/// `values` of the data set.
pub(super) fn initial_value(model: &Model, name: &str, overrides: &str, values: &[f64; 16]) -> f64 {
    for line in overrides.lines() {
        if let Some((n, v)) = line.split_once('=')
            && n.trim().eq_ignore_ascii_case(name)
            && let Ok(x) = variance_expr::eval_constant(v)
        {
            return x;
        }
    }
    if let Some((_, r)) = model.user_init.iter().find(|(p, _)| p.eq_ignore_ascii_case(name))
        && let Some(v) = eval_rule(r, values).or_else(|| variance_expr::eval_constant(r).ok())
    {
        return v;
    }
    let rule = model
        .lib
        .and_then(|l| l.init.iter().find(|(p, _)| p.eq_ignore_ascii_case(name)).map(|(_, r)| *r))
        .unwrap_or_else(|| generic_rule(name));
    eval_rule(rule, values).unwrap_or(1.0)
}

/// Value of a library constant computed from the data of one data set.
pub(super) fn data_constant(rule: &str, values: &[f64; 16]) -> f64 {
    eval_rule(rule, values).or_else(|| rule.parse().ok()).unwrap_or(0.0)
}
