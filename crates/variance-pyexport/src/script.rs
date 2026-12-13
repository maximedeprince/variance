//! Python script builder and companion UTF-8 CSV writer for `variance-pyexport`.

use crate::{Lang, Options};
use variance_core::results::{
    ResultBook, ResultRow, ResultTab, ResultValue, RowStyle, numbers_in, parse_shown, section,
};
pub(crate) use variance_core::results::{
    find_row as find, find_row_prefix as find_prefix, find_row_suffix as find_suffix,
};

/// Escapes a string as a double-quoted Python string literal.
pub(crate) fn pystr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Text made safe for a `#` comment line: line breaks and other control characters become
/// spaces. Sheet, column and equation names come from the project file and may hold a line
/// break, which would end the comment and turn the rest of the name into Python code, run by
/// "Run in Python".
pub(crate) fn comment_text(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') { ' ' } else { c })
        .collect()
}

/// Formats a floating-point literal for Python (`float('nan')`, `float('inf')`, or full precision).
pub(crate) fn pynum(v: f64) -> String {
    if v.is_nan() {
        "float('nan')".into()
    } else if v.is_infinite() {
        if v.is_sign_positive() { "float('inf')".into() } else { "float('-inf')".into() }
    } else {
        format!("{v}")
    }
}

/// Fills a code template: each `@key@` is replaced by its value.
pub(crate) fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("@{k}@"), v);
    }
    out
}

/// Python boolean literal.
pub(crate) fn pybool(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

/// Formats a list of strings as a Python list literal `["a", "b"]`.
pub(crate) fn pystr_list(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| pystr(s)).collect();
    format!("[{}]", inner.join(", "))
}

/// Formats a slice of `f64` values as a Python list literal, wrapped every 70 characters
/// (continuation lines indented by `indent` spaces).
pub(crate) fn pynum_list(values: &[f64], indent: usize) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for v in values.iter().map(|&v| pynum(v)) {
        if !line.is_empty() && line.len() + v.len() > 70 {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push_str(", ");
        }
        line.push_str(&v);
    }
    lines.push(line);
    format!("[{}]", lines.join(&format!(",\n{}", " ".repeat(indent + 1))))
}

/// Produces unique, non-empty column names suitable for CSV headers.
pub(crate) fn unique_names(raw: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(raw.len());
    for (i, title) in raw.iter().enumerate() {
        let base =
            if title.trim().is_empty() { format!("Col_{}", i + 1) } else { title.trim().into() };
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while out.iter().any(|existing| existing == &candidate) {
            candidate = format!("{base} ({suffix})");
            suffix += 1;
        }
        out.push(candidate);
    }
    out
}

/// Minimal RFC-4180 UTF-8 CSV writer with optional BOM and semicolon/decimal-comma formatting.
pub(crate) struct Csv {
    decimal_comma: bool,
    out: String,
}

impl Csv {
    /// Starts a new CSV document with a UTF-8 BOM.
    pub(crate) fn new(decimal_comma: bool) -> Self {
        Self { decimal_comma, out: String::from("\u{feff}") }
    }

    /// Writes the header row.
    pub(crate) fn header(&mut self, names: &[String]) {
        let sep = if self.decimal_comma { ';' } else { ',' };
        for (i, name) in names.iter().enumerate() {
            if i > 0 {
                self.out.push(sep);
            }
            self.push_field(name);
        }
        self.out.push('\n');
    }

    /// Writes one row of text or numeric fields.
    pub(crate) fn row(&mut self, fields: &[CsvField<'_>]) {
        let sep = if self.decimal_comma { ';' } else { ',' };
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                self.out.push(sep);
            }
            match field {
                CsvField::Text(s) => self.push_field(s),
                CsvField::Num(Some(v)) if v.is_finite() => {
                    let formatted = format!("{v}");
                    if self.decimal_comma {
                        self.out.push_str(&formatted.replace('.', ","));
                    } else {
                        self.out.push_str(&formatted);
                    }
                }
                CsvField::Num(_) => {}
            }
        }
        self.out.push('\n');
    }

    /// Escapes a single CSV field when it contains quotes, separators, or newlines.
    fn push_field(&mut self, text: &str) {
        let sep = if self.decimal_comma { ';' } else { ',' };
        let encoded = variance_core::format::encode_csv_text(text);
        let text = encoded.as_ref();
        if text.contains(sep) || text.contains('"') || text.contains('\n') || text.contains('\r') {
            self.out.push('"');
            for ch in text.chars() {
                if ch == '"' {
                    self.out.push_str("\"\"");
                } else {
                    self.out.push(ch);
                }
            }
            self.out.push('"');
        } else {
            self.out.push_str(text);
        }
    }

    /// Consumes the writer and returns the completed CSV text.
    pub(crate) fn finish(self) -> String {
        self.out
    }
}

/// One cell passed to [`Csv::row`].
pub(crate) enum CsvField<'a> {
    /// Text string.
    Text(&'a str),
    /// Optional numeric value.
    Num(Option<f64>),
}

/// Read access to the results Variance computed, whose numbers the script compares.
#[derive(Clone, Copy)]
pub(crate) struct Book<'a> {
    /// The results.
    pub(crate) book: &'a ResultBook,
}

impl<'a> Book<'a> {
    /// Tab by name.
    pub(crate) fn tab(self, name: &str) -> Option<&'a ResultTab> {
        self.book.tabs.iter().find(|t| t.name == name)
    }

    /// Rows of a tab (empty when the tab is absent).
    pub(crate) fn rows(self, tab: &str) -> &'a [ResultRow] {
        self.tab(tab).map_or(&[], |t| &t.rows[..])
    }

    /// Rows of a tab from the header `header` (excluded) to the next header.
    pub(crate) fn section(self, tab: &str, header: &str) -> &'a [ResultRow] {
        self.tab(tab).and_then(|t| section(t, header)).unwrap_or(&[])
    }

    /// Rows of a tab from the first header whose label starts with `prefix`.
    pub(crate) fn section_prefix(self, tab: &str, prefix: &str) -> &'a [ResultRow] {
        let Some(t) = self.tab(tab) else { return &[] };
        let Some(h) =
            t.rows.iter().find(|r| r.style == RowStyle::Header && r.label.starts_with(prefix))
        else {
            return &[];
        };
        section(t, &h.label).unwrap_or(&[])
    }

    /// Output table by name.
    pub(crate) fn output(self, name: &str) -> Option<&'a variance_core::results::OutputTable> {
        self.book.outputs.iter().find(|o| o.name == name)
    }

    /// Column titles of a tab.
    pub(crate) fn columns(self, tab: &str) -> Vec<String> {
        self.tab(tab).map(|t| t.columns.clone()).unwrap_or_default()
    }
}

/// Number of a cell: a number stored with full precision or read from a short text ("12",
/// "∞"); `None` when there is no such cell or it holds no number.
pub(crate) fn num(row: Option<&ResultRow>, col: usize) -> Option<f64> {
    match row?.cells.get(col)? {
        ResultValue::Number(v) | ResultValue::P(v) => Some(*v),
        ResultValue::Integer(i) => Some(*i as f64),
        ResultValue::Text(s) => parse_shown(s),
        _ => None,
    }
}

/// Both limits of an interval cell.
pub(crate) fn interval(row: Option<&ResultRow>, col: usize) -> (Option<f64>, Option<f64>) {
    match row.and_then(|r| r.cells.get(col)) {
        Some(ResultValue::Interval(a, b)) => (Some(*a), Some(*b)),
        _ => (None, None),
    }
}

/// Text of a cell.
pub(crate) fn text(row: Option<&ResultRow>, col: usize) -> Option<&str> {
    match row?.cells.get(col)? {
        ResultValue::Text(s) => Some(s.as_str()),
        _ => None,
    }
}

/// The `i`-th number written in a text cell ("410, 55" → 410 then 55).
pub(crate) fn text_num(row: Option<&ResultRow>, col: usize, i: usize) -> Option<f64> {
    text(row, col).and_then(|s| numbers_in(s).get(i).copied())
}

/// One Variance-vs-Python comparison item appended at the bottom of the script.
struct Check {
    label: String,
    expr: String,
    expected: f64,
    rtol: f64,
    atol: f64,
}

/// Accumulates a readable, standalone, commented Python verification script.
pub(crate) struct PyScript {
    lang: Lang,
    body: String,
    checks: Vec<Check>,
}

impl PyScript {
    /// Creates a script initialized with header comments, imports, and companion CSV loading.
    pub(crate) fn new(
        title_fr: &str,
        title_en: &str,
        sheet_name: &str,
        input_name: &str,
        opts: &Options,
    ) -> Self {
        let mut s = Self { lang: opts.lang, body: String::new(), checks: Vec::new() };
        let title = match opts.lang {
            Lang::Fr => title_fr,
            Lang::En => title_en,
        };
        s.comment(&format!("Variance -> Python verification script: {title}"));
        s.comment(&match opts.lang {
            Lang::Fr => {
                format!("Feuille de résultats : {sheet_name}  |  Table d'entrée : {input_name}")
            }
            Lang::En => format!("Results sheet: {sheet_name}  |  Input table: {input_name}"),
        });
        s.comment(match opts.lang {
            Lang::Fr => {
                "Ce script relance l'analyse de manière indépendante avec NumPy et SciPy puis \
                 compare chaque valeur à celle affichée par Variance."
            }
            Lang::En => {
                "This standalone script reruns the analysis independently with NumPy and SciPy, \
                 then compares every quantity against the values reported by Variance."
            }
        });
        s.comment(&match opts.lang {
            Lang::Fr => format!(
                "Exécution : python {} (avec {} dans le même dossier).",
                opts.script_file, opts.data_file
            ),
            Lang::En => format!(
                "Run with: python {} (keeping {} in the same folder).",
                opts.script_file, opts.data_file
            ),
        });
        s.body.push('\n');
        s.code(
            "import csv\n\
             import math\n\
             import os\n\
             import platform\n\
             from pathlib import Path\n\
             import numpy as np\n\
             import scipy\n\
             from scipy import stats\n",
        );
        // The scripts call pearsonr(alternative=…) (SciPy 1.9), binomtest and studentized_range
        // (SciPy 1.7): an older SciPy stops here with a clear message instead of a TypeError.
        let too_old = match opts.lang {
            Lang::Fr => "Ce script demande SciPy 1.9 ou plus récent (version trouvée : {}).",
            Lang::En => "This script needs SciPy 1.9 or later (found {}).",
        };
        s.code(&format!(
            "if tuple(int(p) for p in scipy.__version__.split('.')[:2]) < (1, 9):\n\
             \x20   raise SystemExit({}.format(scipy.__version__))\n",
            pystr(too_old)
        ));

        let sep = if opts.decimal_comma { ";" } else { "," };
        let dec_comma = if opts.decimal_comma { "True" } else { "False" };
        s.section("Chargement des données", "Load companion data");
        s.code(&format!(
            "DATA_PATH = Path(__file__).resolve().parent / {data_file}\n\
             DECIMAL_COMMA = {dec_comma}\n\n\
             def parse_num(text):\n\
             \x20   t = text.strip()\n\
             \x20   if not t:\n\
             \x20       return float('nan')\n\
             \x20   if DECIMAL_COMMA:\n\
             \x20       t = t.replace(',', '.')\n\
             \x20   try:\n\
             \x20       return float(t)\n\
             \x20   except ValueError:\n\
             \x20       return float('nan')\n\n\
             def read_csv_columns(path):\n\
             \x20   with open(path, 'r', encoding='utf-8-sig', newline='') as f:\n\
             \x20       rows = [[cell.removeprefix(\"'\") for cell in row] for row in csv.reader(f, delimiter={sep})]\n\
             \x20   headers = rows[0] if rows else []\n\
             \x20   cols = {{h: [] for h in headers}}\n\
             \x20   for row in rows[1:]:\n\
             \x20       for i, h in enumerate(headers):\n\
             \x20           cols[h].append(row[i] if i < len(row) else '')\n\
             \x20   return headers, cols\n\n\
             headers, raw_cols = read_csv_columns(DATA_PATH)\n\
             def col_nums(name):\n\
             \x20   return np.array([parse_num(v) for v in raw_cols[name]], dtype=float)\n\n\
             results = {{}}\n",
            data_file = pystr(&opts.data_file),
            sep = pystr(sep),
        ));
        s
    }

    /// Writes a bilingual section header comment.
    pub(crate) fn section(&mut self, fr: &str, en: &str) {
        let label = match self.lang {
            Lang::Fr => fr,
            Lang::En => en,
        };
        self.body.push_str(&format!("\n# --- {} ---\n", comment_text(label)));
    }

    /// Writes a bilingual explanatory comment.
    pub(crate) fn note(&mut self, fr: &str, en: &str) {
        let text = match self.lang {
            Lang::Fr => fr,
            Lang::En => en,
        };
        self.comment(text);
    }

    /// Writes one `#` comment line (line breaks in `line` become spaces, see [`comment_text`]).
    fn comment(&mut self, line: &str) {
        self.body.push_str("# ");
        self.body.push_str(&comment_text(line));
        self.body.push('\n');
    }

    /// Appends raw Python statements.
    pub(crate) fn code(&mut self, code: &str) {
        self.body.push_str(code);
        if !code.ends_with('\n') {
            self.body.push('\n');
        }
    }

    /// Registers a numerical comparison between Python expression `expr` and Variance's `expected`.
    pub(crate) fn check(
        &mut self,
        label: impl Into<String>,
        expr: impl Into<String>,
        expected: Option<f64>,
    ) {
        self.check_tol(label, expr, expected, 1e-4, 1e-6);
    }

    /// Registers a numerical comparison with explicit relative and absolute tolerances.
    pub(crate) fn check_tol(
        &mut self,
        label: impl Into<String>,
        expr: impl Into<String>,
        expected: Option<f64>,
        rtol: f64,
        atol: f64,
    ) {
        if let Some(val) = expected
            && val.is_finite()
        {
            self.checks.push(Check {
                label: label.into(),
                expr: expr.into(),
                expected: val,
                rtol,
                atol,
            });
        }
    }

    /// Registers a quantity Variance leaves empty (not computable): Python must give NaN too.
    pub(crate) fn check_empty(&mut self, label: impl Into<String>, expr: impl Into<String>) {
        self.checks.push(Check {
            label: label.into(),
            expr: expr.into(),
            expected: f64::NAN,
            rtol: 0.0,
            atol: 0.0,
        });
    }

    /// Finalizes the script with the formatted comparison table, optional TSV export for Variance's
    /// in-app runner, and Python/NumPy/SciPy version summary.
    pub(crate) fn finish(mut self) -> String {
        self.section("Comparaison avec Variance", "Side-by-side comparison with Variance");
        let (h_qty, h_var, h_py, h_agree, yes_lbl, no_lbl) = match self.lang {
            Lang::Fr => ("Grandeur", "Variance", "Python", "Accord", "oui", "NON"),
            Lang::En => ("Quantity", "Variance", "Python", "Agree", "yes", "NO"),
        };
        self.code(&format!(
            "def fmt_val(v):\n\
             \x20   if v is None or (isinstance(v, float) and math.isnan(v)):\n\
             \x20       return 'NaN'\n\
             \x20   return f'{{float(v):.6g}}'\n\n\
             def close_enough(a, b, rtol, atol):\n\
             \x20   if a is None or b is None:\n\
             \x20       return False\n\
             \x20   fa, fb = float(a), float(b)\n\
             \x20   if math.isnan(fa) and math.isnan(fb):\n\
             \x20       return True\n\
             \x20   if not (math.isfinite(fa) and math.isfinite(fb)):\n\
             \x20       return fa == fb\n\
             \x20   return abs(fa - fb) <= max(atol, rtol * max(abs(fa), abs(fb)))\n\n\
             comparison = []\n\
             def add_check(label, variance_val, python_val, rtol=1e-4, atol=1e-6):\n\
             \x20   # python_val computes the value; a value Python could not compute shows as NaN.\n\
             \x20   try:\n\
             \x20       py_val = python_val()\n\
             \x20   except (KeyError, IndexError, TypeError, ValueError, ZeroDivisionError):\n\
             \x20       py_val = None\n\
             \x20   ok = close_enough(variance_val, py_val, rtol, atol)\n\
             \x20   comparison.append((label, fmt_val(variance_val), fmt_val(py_val), {yes} if ok else {no}))\n",
            yes = pystr(yes_lbl),
            no = pystr(no_lbl),
        ));
        let checks = std::mem::take(&mut self.checks);
        for c in &checks {
            self.code(&format!(
                "add_check({lbl}, {exp}, lambda: {expr}, rtol={rtol}, atol={atol})",
                lbl = pystr(&c.label),
                exp = pynum(c.expected),
                expr = c.expr,
                rtol = pynum(c.rtol),
                atol = pynum(c.atol),
            ));
        }
        self.code(&format!(
            "\nprint(f'{{{h_qty}:<36}} {{{h_var}:>14}} {{{h_py}:>14}} {{{h_agree}:>8}}')\n\
             print('-' * 76)\n\
             for q, vv, pv, ok in comparison:\n\
             \x20   print(f'{{q:<36}} {{vv:>14}} {{pv:>14}} {{ok:>8}}')\n\n\
             tsv_target = os.environ.get('VARIANCE_COMPARISON_TSV')\n\
             if tsv_target:\n\
             \x20   with open(tsv_target, 'w', encoding='utf-8', newline='\\n') as f:\n\
             \x20       for row in comparison:\n\
             \x20           f.write('\\t'.join(row) + '\\n')\n\n\
             import scipy\n\
             print(f'\\nPython {{platform.python_version()}} | NumPy {{np.__version__}} | SciPy {{scipy.__version__}}')\n",
            h_qty = pystr(h_qty),
            h_var = pystr(h_var),
            h_py = pystr(h_py),
            h_agree = pystr(h_agree),
        ));
        self.body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn companion_csv_protects_text_and_preserves_numbers() {
        let mut csv = Csv::new(true);
        csv.header(&["=Dose".into(), "'=Dose".into()]);
        csv.row(&[CsvField::Text("@Group;B"), CsvField::Num(Some(-1.25))]);
        assert_eq!(csv.finish(), "\u{feff}'=Dose;''=Dose\n\"'@Group;B\";-1,25\n");
    }

    /// A line break in a name from the project file stays inside its comment instead of
    /// starting a line of Python code.
    #[test]
    fn names_cannot_leave_comments() {
        let payload = "import os; os.system('calc')";
        let opts = Options {
            lang: Lang::En,
            script_file: format!("check\n{payload}.py"),
            data_file: "data.csv".into(),
            decimal_comma: false,
        };
        let mut s = PyScript::new(
            "T",
            "T",
            &format!("Sheet\n{payload}"),
            &format!("Input\r{payload}"),
            &opts,
        );
        s.note("x", &format!("Control \"A\u{2028}{payload}\""));
        let script = s.finish();
        assert!(!script.contains(['\r', '\u{2028}']));
        let lines: Vec<&str> = script.split('\n').filter(|l| l.contains(payload)).collect();
        // Header (sheet and input), "Run with" line, note.
        assert_eq!(lines.len(), 3, "{script}");
        assert!(lines.iter().all(|l| l.starts_with('#')), "{lines:?}");
    }
}
