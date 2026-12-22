//! Assembly of the R script: a header with the instructions, numbered sections of comments
//! and code, and a last section that puts each result of R next to Variance's value.

use crate::Lang;
use crate::rcode::{rnum, rstr};

/// Value of a quantity in Variance's results.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Expected {
    /// Number stored with full precision (NaN for an empty cell: not computable).
    Value(f64),
    /// Number Variance only shows as text, with this many significant digits.
    Shown(f64, u8),
    /// Variance does not show this quantity: no comparison.
    Missing,
}

impl Expected {
    /// The number, if Variance shows the quantity.
    pub fn value(self) -> Option<f64> {
        match self {
            Expected::Value(v) | Expected::Shown(v, _) => Some(v),
            Expected::Missing => None,
        }
    }
}

/// One quantity compared at the end of the script.
#[derive(Debug, Clone)]
struct Check {
    label: String,
    expr: String,
    expected: Expected,
    rel: Option<f64>,
    /// Absolute tolerance (R expression).
    abs: Option<String>,
}

/// Information shown in the header of the script.
pub struct Header<'a> {
    /// Title of the analysis (localized), e.g. "Comparaison de deux groupes".
    pub title: String,
    /// Name of the analysis in Variance's menus.
    pub def_name: &'a str,
    /// Name of the results sheet.
    pub sheet_name: &'a str,
    /// Name of the data table.
    pub input_name: &'a str,
    /// File name of the script.
    pub script_file: &'a str,
    /// File name of the data.
    pub data_file: &'a str,
    /// Chapter of the guide that documents the methods: (number, French title, English
    /// title).
    pub chapter: (u32, &'a str, &'a str),
}

/// Script being written.
pub struct Script {
    /// Language of the comments.
    pub lang: Lang,
    body: Vec<String>,
    section: usize,
    checks: Vec<Check>,
    packages: Vec<&'static str>,
}

/// Maximum width of wrapped comment lines and section dividers.
const WIDTH: usize = 80;

/// Absolute tolerance of the P values.
const P_FLOOR: f64 = 1e-14;

/// Largest trace that rounding leaves in the place of a zero, in standard errors.
pub const ROUNDING: f64 = 1e-12;

/// Whether a label names a P value.
fn is_p_label(label: &str) -> bool {
    label.contains("P value") || label.ends_with(" P") || label.ends_with("q value")
}

impl Script {
    /// Empty script.
    pub fn new(lang: Lang) -> Self {
        Script { lang, body: Vec::new(), section: 0, checks: Vec::new(), packages: Vec::new() }
    }

    /// The text in the language of the script.
    pub fn tr<'a>(&self, fr: &'a str, en: &'a str) -> &'a str {
        match self.lang {
            Lang::Fr => fr,
            Lang::En => en,
        }
    }

    /// Starts a numbered section.
    pub fn section(&mut self, fr: &str, en: &str) {
        self.section += 1;
        let title = format!("# ---- {}. {} ", self.section, self.tr(fr, en));
        let pad = WIDTH.saturating_sub(title.chars().count());
        self.body.push(String::new());
        self.body.push(format!("{title}{}", "-".repeat(pad.max(4))));
    }

    /// Comment paragraph, wrapped.
    pub fn note(&mut self, fr: &str, en: &str) {
        let text = self.tr(fr, en).to_string();
        self.body.extend(wrap_comment(&text));
    }

    /// Code lines (the template's own line breaks are kept).
    pub fn code(&mut self, code: &str) {
        for line in code.trim_matches('\n').lines() {
            self.body.push(line.trim_end().to_string());
        }
    }

    /// Blank line.
    pub fn blank(&mut self) {
        self.body.push(String::new());
    }

    /// Package (outside base R) the script loads.
    pub fn package(&mut self, name: &'static str) {
        if !self.packages.contains(&name) {
            self.packages.push(name);
        }
    }

    /// Compares the R expression `expr` with Variance's value at the end of the script.
    pub fn check(&mut self, label: impl Into<String>, expr: impl Into<String>, expected: Expected) {
        if expected == Expected::Missing {
            return;
        }
        let label = label.into();
        // P values: Variance does not show P values below 0.0001 with their digits, and
        // some of its computations keep only 1e-16 in absolute terms far in the tails.
        let abs = is_p_label(&label).then(|| rnum(P_FLOOR));
        self.checks.push(Check { label, expr: expr.into(), expected, rel: None, abs });
    }

    /// Like [`Script::check`], for a quantity that can be zero in exact arithmetic: rounding
    /// leaves a trace that differs in R. `se` is the R expression of the standard error, `None`
    /// for the statistic of a test.
    pub fn check_or_zero(
        &mut self,
        label: impl Into<String>,
        expr: impl Into<String>,
        expected: Expected,
        se: Option<&str>,
    ) {
        if expected == Expected::Missing {
            return;
        }
        let rounding = rnum(ROUNDING);
        let abs = se.map_or_else(|| rounding.clone(), |se| format!("{rounding} * {se}"));
        self.checks.push(Check {
            label: label.into(),
            expr: expr.into(),
            expected,
            rel: None,
            abs: Some(abs),
        });
    }

    /// Like [`Script::check`], with a relative tolerance and an absolute one (results of R
    /// functions documented as less precise than Variance's computation).
    pub fn check_tol(
        &mut self,
        label: impl Into<String>,
        expr: impl Into<String>,
        expected: Expected,
        rel: f64,
        abs: f64,
    ) {
        if expected == Expected::Missing {
            return;
        }
        let label = label.into();
        let abs = if is_p_label(&label) { abs.max(P_FLOOR) } else { abs };
        self.checks.push(Check {
            label,
            expr: expr.into(),
            expected,
            rel: Some(rel),
            abs: (abs > 0.0).then(|| rnum(abs)),
        });
    }

    /// Number of quantities compared so far.
    #[cfg(test)]
    pub fn checks(&self) -> usize {
        self.checks.len()
    }

    /// The complete script.
    pub fn finish(mut self, h: &Header<'_>) -> String {
        let mut out = self.banner_lines(h);
        self.usage_lines(h, &mut out);
        self.packages_and_guide_lines(h, &mut out);
        out.append(&mut self.body);
        self.comparison(&mut out);
        out.extend([
            String::new(),
            self.tr(
                "# Versions de R et des paquets utilisés",
                "# R and package versions used for this run",
            )
            .into(),
            "print(utils::sessionInfo())".into(),
        ]);
        let mut s = out.join("\n");
        s.push('\n');
        s
    }

    /// Top banner with analysis title, sheet names, file name and version.
    fn banner_lines(&self, h: &Header<'_>) -> Vec<String> {
        // The names come from the project file: a line break in one would end its comment
        // and turn the rest of the name into R code, run by "Run in R now".
        let (title, def_name) = (one_line(&h.title), one_line(h.def_name));
        let (sheet_name, input_name) = (one_line(h.sheet_name), one_line(h.input_name));
        let data_file = one_line(h.data_file);
        let mut out = Vec::new();
        let rule = format!("# {}", "=".repeat(WIDTH - 2));
        out.push(rule.clone());
        out.push(format!(
            "# {}",
            self.tr("Variance - vérification dans R", "Variance - checking in R")
        ));
        match self.lang {
            Lang::Fr => {
                out.push(format!("# Analyse : {title}"));
                out.push(format!("# Feuille de résultats : « {sheet_name} » ({def_name})"));
                out.push(format!("# Données analysées : « {input_name} » (fichier {data_file})"));
            }
            Lang::En => {
                out.push(format!("# Analysis: {title}"));
                out.push(format!("# Results sheet: \"{sheet_name}\" ({def_name})"));
                out.push(format!("# Data analysed: \"{input_name}\" (file {data_file})"));
            }
        }
        out.push(format!(
            "# {} {}",
            self.tr("Exporté par Variance", "Exported by Variance"),
            variance_core::APP_VERSION
        ));
        out.push(rule);
        out.push("#".into());
        out
    }

    /// Introductory explanation and numbered instructions for running the script in R.
    fn usage_lines(&self, h: &Header<'_>, out: &mut Vec<String>) {
        let intro = self
            .tr(
                "Ce script refait dans R, pas à pas, l'analyse calculée par Variance, avec les \
                 mêmes options. Chaque étape est expliquée en commentaire. La dernière section \
                 met chaque résultat de R à côté de la valeur affichée par Variance.",
                "This script redoes in R, step by step, the analysis computed by Variance, \
                 with the same options. Each step is explained in a comment. The last section \
                 puts each result of R next to the value Variance shows.",
            )
            .to_string();
        out.extend(wrap_comment(&intro));
        out.push("#".into());
        out.push(format!("# {}", self.tr("Utilisation", "How to use it")));
        let steps: Vec<String> = match self.lang {
            Lang::Fr => vec![
                format!(
                    "1. Gardez ce script et le fichier de données « {} » dans le même dossier.",
                    h.data_file
                ),
                "2. Dans RStudio, ouvrez ce script et cliquez sur « Source ». Dans la console de \
                 R, tapez source(\"chemin/vers/le/script.R\")."
                    .into(),
                format!("   En ligne de commande, tapez Rscript \"{}\"", h.script_file),
                "3. Le tableau final « Comparaison avec Variance » indique « oui » quand R et \
                 Variance donnent la même valeur."
                    .into(),
            ],
            Lang::En => vec![
                format!(
                    "1. Keep this script and the data file \"{}\" in the same folder.",
                    h.data_file
                ),
                "2. In RStudio, open this script and click \"Source\". In R's console, type \
                 source(\"path/to/the/script.R\")."
                    .into(),
                format!("   From a command line, type Rscript \"{}\"", h.script_file),
                "3. The final table \"Comparison with Variance\" says \"yes\" when R and \
                 Variance give the same value."
                    .into(),
            ],
        };
        for s in steps {
            out.extend(wrap_comment_indent(&s, 3));
        }
        out.push("#".into());
    }

    /// Required R packages and guide chapter reference.
    fn packages_and_guide_lines(&self, h: &Header<'_>, out: &mut Vec<String>) {
        let pk = if self.packages.is_empty() {
            self.tr(
                "Paquets nécessaires : aucun en dehors de R lui-même (version 4.2 ou plus récente).",
                "Packages needed: none besides R itself (version 4.2 or later).",
            )
            .to_string()
        } else {
            format!(
                "{} {} {}",
                self.tr("Paquets nécessaires :", "Packages needed:"),
                self.packages.join(", "),
                self.tr(
                    "(installez-les une fois avec install.packages() s'ils manquent ; R 4.2 ou \
                     plus récent).",
                    "(install them once with install.packages() if they are missing; R 4.2 or \
                     later).",
                )
            )
        };
        out.extend(wrap_comment(&pk));
        let guide = match self.lang {
            Lang::Fr => format!(
                "Les méthodes sont décrites dans le guide de Variance, chapitre {} « {} ».",
                h.chapter.0, h.chapter.1
            ),
            Lang::En => format!(
                "The methods are described in Variance's guide, chapter {} \"{}\".",
                h.chapter.0, h.chapter.2
            ),
        };
        out.extend(wrap_comment(&guide));
    }

    /// Last section: the helper `check()` and the table of the comparisons.
    fn comparison(&mut self, out: &mut Vec<String>) {
        self.section += 1;
        let title = format!(
            "# ---- {}. {} ",
            self.section,
            self.tr("Comparaison avec Variance", "Comparison with Variance")
        );
        let pad = WIDTH.saturating_sub(title.chars().count());
        out.push(String::new());
        out.push(format!("{title}{}", "-".repeat(pad.max(4))));
        let explain = self
            .tr(
                "check() met une valeur calculée par R à côté de celle que Variance affichait \
                 au moment de l'export (copiée ci-dessous). Les deux concordent quand leur écart \
                 relatif est inférieur à un millionième. Une case vide dans Variance (valeur non calculable) correspond \
                 à NA, NaN ou une valeur infinie dans R. Pour une valeur P, un écart absolu \
                 inférieur à 1e-14 est aussi accepté : Variance n'affiche pas les chiffres \
                 de P aussi petites (« < 0,0001 »). Une grandeur nulle (la différence de deux \
                 moyennes égales, par exemple) garde une trace des arrondis : un écart \
                 inférieur à 1e-12 erreur type est aussi accepté.",
                "check() puts a value computed by R next to the one Variance showed when the \
                 script was exported (copied below). They agree when their relative difference \
                 is below one millionth. An empty cell in \
                 Variance (value not computable) corresponds to NA, NaN or an infinite \
                 value in R. For a P value, an absolute difference below 1e-14 is also \
                 accepted: Variance does not show the digits of such small P values \
                 (\"< 0.0001\"). A quantity equal to zero (the difference of two equal \
                 means, for example) keeps a trace of the rounding: a difference below \
                 1e-12 standard errors is also accepted.",
            )
            .to_string();
        out.extend(wrap_comment(&explain));
        let (quantity, agreement, yes, no) = match self.lang {
            Lang::Fr => ("Grandeur", "Accord", "oui", "NON"),
            Lang::En => ("Quantity", "Agreement", "yes", "NO"),
        };
        out.push(self.check_helper_code(quantity, agreement, yes, no));
        out.push(String::new());
        if self.checks.is_empty() {
            out.push("comparison <- NULL".into());
            return;
        }
        self.append_comparison_rows(out);
        self.append_comparison_summary(out, agreement, yes);
    }

    /// R definition of `check()` used by the final comparison table.
    fn check_helper_code(&self, quantity: &str, agreement: &str, yes: &str, no: &str) -> String {
        crate::rcode::fill(
            r#"check <- function(quantity, r, variance, digits = NA, tolerance = 1e-6, absolute = 0) {
  r <- suppressWarnings(as.numeric(r))
  r <- if (length(r) == 0) NA_real_ else r[1]
  if (is.finite(r) && is.finite(variance)) {
    margin <- tolerance * max(abs(r), abs(variance)) + max(0, absolute[is.finite(absolute)])
    if (!is.na(digits) && variance != 0) {
      margin <- margin + 0.5 * 10^(floor(log10(abs(variance))) - digits + 1)
    }
    agree <- abs(r - variance) <= margin
  } else {
    # @empty@
    agree <- !is.finite(r) && !is.finite(variance) &&
      (is.na(variance) || (!is.na(r) && r == variance))
  }
  data.frame(@quantity@ = quantity,
             Variance = format(variance, digits = 7),
             R = format(r, digits = 7),
             @agreement@ = if (agree) "@yes@" else "@no@",
             check.names = FALSE)
}"#,
            &[
                ("quantity", quantity),
                ("agreement", agreement),
                ("yes", yes),
                ("no", no),
                (
                    "empty",
                    self.tr(
                        "Case vide dans Variance (NaN) : pas de valeur finie dans R non plus.",
                        "Empty cell in Variance (NaN): no finite value in R either.",
                    ),
                ),
            ],
        )
    }

    /// Appends the `comparison <- rbind(...)` calls for every recorded check.
    fn append_comparison_rows(&self, out: &mut Vec<String>) {
        out.push("comparison <- rbind(".into());
        let n = self.checks.len();
        for (i, c) in self.checks.iter().enumerate() {
            let (gv, digits) = match c.expected {
                Expected::Value(v) => (v, None),
                Expected::Shown(v, d) => (v, Some(d)),
                Expected::Missing => continue,
            };
            let mut args = vec![rstr(&c.label), c.expr.clone(), rnum(gv)];
            if let Some(d) = digits {
                args.push(format!("digits = {d}"));
            }
            if let Some(r) = c.rel {
                args.push(format!("tolerance = {}", rnum(r)));
            }
            if let Some(a) = &c.abs {
                args.push(format!("absolute = {a}"));
            }
            let sep = if i + 1 < n { "," } else { "" };
            out.push(format!("  check({}){sep}", args.join(", ")));
        }
        out.push(")".into());
        out.push(String::new());
    }

    /// Appends the R statements that print the comparison table and agreement summary.
    fn append_comparison_summary(&self, out: &mut Vec<String>, agreement: &str, yes: &str) {
        let tail = crate::rcode::fill(
            r#"cat("\n@title@\n\n")
print(comparison, row.names = FALSE, right = FALSE)
if (all(comparison$@agreement@ == "@yes@")) {
  cat("\n@all_ok@", nrow(comparison), "@values@).\n", sep = "")
} else {
  cat("\n@some_bad@", sum(comparison$@agreement@ != "@yes@"), "@differ@\n", sep = "")
}"#,
            &[
                ("title", self.tr("Comparaison avec Variance", "Comparison with Variance")),
                ("agreement", agreement),
                ("yes", yes),
                (
                    "all_ok",
                    self.tr(
                        "R et Variance concordent sur toutes les valeurs comparées (",
                        "R and Variance agree on every value compared (",
                    ),
                ),
                ("values", self.tr(" valeurs", " values")),
                ("some_bad", self.tr("Attention : ", "Warning: ")),
                (
                    "differ",
                    self.tr(
                        " valeur(s) diffèrent (lignes « NON »).",
                        " value(s) differ (rows marked NO).",
                    ),
                ),
            ],
        );
        out.extend(tail.lines().map(str::to_string));
    }
}

/// Text made safe for one `#` comment line: line breaks and other control characters become
/// spaces.
fn one_line(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c })
        .collect()
}

/// Comment lines of at most [`WIDTH`] characters.
pub fn wrap_comment(text: &str) -> Vec<String> {
    wrap_comment_indent(text, 0)
}

/// Comment lines, continuation lines indented by `indent` spaces.
fn wrap_comment_indent(text: &str, indent: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let lead = text.len() - text.trim_start().len();
    let first_prefix = format!("# {}", " ".repeat(lead));
    let next_prefix = format!("# {}", " ".repeat(lead + indent));
    let mut cur = first_prefix.clone();
    let mut empty = true;
    for word in text.split_whitespace() {
        let len = cur.chars().count() + usize::from(!empty) + word.chars().count();
        if !empty && len > WIDTH {
            lines.push(cur);
            cur = next_prefix.clone();
            empty = true;
        }
        if !empty {
            cur.push(' ');
        }
        cur.push_str(word);
        empty = false;
    }
    lines.push(cur.trim_end().to_string());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line break in a name from the project file stays inside its comment instead of
    /// starting a line of R code.
    #[test]
    fn names_cannot_leave_comments() {
        let payload = "system('calc')";
        let sheet = format!("Sheet\n{payload}");
        let input = format!("Input\r{payload}");
        let data = format!("data\n{payload}.csv");
        let h = Header {
            title: format!("Title\u{2028}{payload}"),
            def_name: "Unpaired t test",
            sheet_name: &sheet,
            input_name: &input,
            script_file: "check.R",
            data_file: &data,
            chapter: (14, "Comparer des groupes", "Comparing groups"),
        };
        let script = Script::new(Lang::En).finish(&h);
        assert!(!script.contains(['\r', '\u{2028}']));
        let lines: Vec<&str> = script.split('\n').filter(|l| l.contains(payload)).collect();
        assert!(lines.len() >= 4, "{script}");
        assert!(lines.iter().all(|l| l.starts_with('#')), "{lines:?}");
    }

    #[test]
    fn comments_are_wrapped() {
        let text = "word ".repeat(40);
        let lines = wrap_comment(&text);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|l| l.starts_with("# ") && l.chars().count() <= WIDTH));
    }

    #[test]
    fn missing_values_are_not_compared() {
        let mut s = Script::new(Lang::En);
        s.check("P value", "results$p", Expected::Value(0.5));
        s.check("t", "results$t", Expected::Missing);
        assert_eq!(s.checks(), 1);
    }
}
