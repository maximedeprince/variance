//! Python script builder and companion UTF-8 CSV writer for `variance-pyexport`.

use crate::{Lang, Options};
use variance_core::results::{
    ResultBook, ResultRow, ResultTab, ResultValue, find_row, parse_shown,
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

/// Formats a list of strings as a Python list literal `["a", "b"]`.
pub(crate) fn pystr_list(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| pystr(s)).collect();
    format!("[{}]", inner.join(", "))
}

/// Formats a slice of `f64` values as a Python list literal.
pub(crate) fn pynum_list(values: &[f64]) -> String {
    let inner: Vec<String> = values.iter().map(|&v| pynum(v)).collect();
    format!("[{}]", inner.join(", "))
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

/// Extracts a numeric expected value from a [`ResultRow`] cell.
pub(crate) fn cell_num(row: Option<&ResultRow>, col: usize) -> Option<f64> {
    let row = row?;
    match row.cells.get(col) {
        Some(ResultValue::Number(v) | ResultValue::P(v)) => Some(*v),
        Some(ResultValue::Integer(i)) => Some(*i as f64),
        Some(ResultValue::Text(s)) => parse_shown(s),
        _ => None,
    }
}

/// Looks up a row by exact label inside a named results tab and returns column `col` as `f64`.
pub(crate) fn book_num(book: &ResultBook, tab: &str, label: &str, col: usize) -> Option<f64> {
    let t: &ResultTab = book.tabs.iter().find(|t| t.name == tab)?;
    cell_num(find_row(&t.rows, label), col)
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
             from scipy import stats\n",
        );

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
             \x20       rows = list(csv.reader(f, delimiter={sep}))\n\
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
        self.body.push_str(&format!("\n# --- {label} ---\n"));
    }

    /// Writes a bilingual explanatory comment.
    pub(crate) fn note(&mut self, fr: &str, en: &str) {
        let text = match self.lang {
            Lang::Fr => fr,
            Lang::En => en,
        };
        self.comment(text);
    }

    /// Writes one `#` comment line.
    fn comment(&mut self, line: &str) {
        self.body.push_str("# ");
        self.body.push_str(line);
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
             def add_check(label, variance_val, py_val, rtol=1e-4, atol=1e-6):\n\
             \x20   ok = close_enough(variance_val, py_val, rtol, atol)\n\
             \x20   comparison.append((label, fmt_val(variance_val), fmt_val(py_val), {yes} if ok else {no}))\n",
            yes = pystr(yes_lbl),
            no = pystr(no_lbl),
        ));
        let checks = std::mem::take(&mut self.checks);
        for c in &checks {
            self.code(&format!(
                "add_check({lbl}, {exp}, {expr}, rtol={rtol}, atol={atol})",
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
