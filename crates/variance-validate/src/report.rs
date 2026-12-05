//! Validation report (Markdown and HTML): agreement per analysis and per variant, worst
//! deviations with the command that replays each case, and the list of discrepancies.

use crate::compare::{CaseCheck, REL_EXACT, REL_NUMERIC, Verdict};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Context of a campaign shown at the top of the report.
pub struct Context {
    /// Free lines (seed, number of cases, versions…).
    pub lines: Vec<String>,
    /// Path of the cases file, for the replay commands.
    pub cases_path: String,
    /// Notes on the discrepancies found and how each was resolved (Markdown), if any.
    pub resolutions: Option<String>,
}

/// Running agreement tally across a slice of case checks.
#[derive(Default)]
struct Tally {
    cases: usize,
    counts: BTreeMap<Verdict, usize>,
    worst: Option<(f64, String, String)>,
    keys_compared: usize,
}

impl Tally {
    /// Records one case check into the tally.
    fn add(&mut self, c: &CaseCheck) {
        self.cases += 1;
        *self.counts.entry(c.verdict).or_default() += 1;
        self.keys_compared += c.compared;
        if let Some((k, r)) = &c.worst
            && self.worst.as_ref().is_none_or(|w| *r > w.0)
        {
            self.worst = Some((*r, k.clone(), c.id.clone()));
        }
    }

    /// Number of cases with verdict `v`.
    fn n(&self, v: Verdict) -> usize {
        self.counts.get(&v).copied().unwrap_or(0)
    }

    /// Number of judged cases (excluding uncovered cases).
    fn judged(&self) -> usize {
        self.n(Verdict::Agree)
            + self.n(Verdict::BothRefuse)
            + self.n(Verdict::Differ)
            + self.n(Verdict::VarianceRefuses)
            + self.n(Verdict::ReferenceRefuses)
            + self.n(Verdict::Unreadable)
    }

    /// Agreement percentage formatted for the report.
    fn rate(&self) -> String {
        let judged = self.judged();
        if judged == 0 {
            return "-".into();
        }
        let ok = self.n(Verdict::Agree) + self.n(Verdict::BothRefuse);
        format!("{:.3}%", 100.0 * ok as f64 / judged as f64)
    }

    /// Worst deviation ratio and quantity name formatted for the report.
    fn worst_text(&self) -> String {
        match &self.worst {
            Some((r, k, _)) if r.is_finite() => format!("{r:.3} ({k})"),
            Some((_, k, _)) => format!("∞ ({k})"),
            None => "-".into(),
        }
    }
}

/// Formats a [`crate::num::Num`] with 10 significant digits in scientific notation.
fn fmt_num(n: crate::num::Num) -> String {
    match n {
        crate::num::Num::Value(v) => format!("{v:.10e}"),
        other => other.to_string(),
    }
}

/// Writes the summary table and tolerance explanation into `s`.
fn write_summary(s: &mut String, checks: &[CaseCheck]) {
    let mut by_analysis: BTreeMap<String, Tally> = BTreeMap::new();
    let mut total = Tally::default();
    for c in checks {
        by_analysis.entry(format!("{} ({})", c.analysis, c.oracle)).or_default().add(c);
        total.add(c);
    }
    let _ = writeln!(s, "## Summary\n");
    let _ = writeln!(
        s,
        "{} comparisons, {} numerical quantities compared. Agreement rate: {} (agreements and mutual refusals over judged cases).\n",
        total.cases,
        total.keys_compared,
        total.rate()
    );
    let _ = writeln!(
        s,
        "| Analysis (reference) | Cases | Agree | Both refuse | Differ | Variance refuses only | Reference refuses only | Unreadable | Not covered | Agreement rate | Worst deviation (× tolerance) |"
    );
    let _ = writeln!(s, "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|");
    for (a, t) in &by_analysis {
        let _ = writeln!(
            s,
            "| {a} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            t.cases,
            t.n(Verdict::Agree),
            t.n(Verdict::BothRefuse),
            t.n(Verdict::Differ),
            t.n(Verdict::VarianceRefuses),
            t.n(Verdict::ReferenceRefuses),
            t.n(Verdict::Unreadable),
            t.n(Verdict::NotCovered),
            t.rate(),
            t.worst_text()
        );
    }
    let _ = writeln!(s, "\n## Tolerances\n");
    let _ = writeln!(
        s,
        "- Allowed relative deviation: {REL_EXACT:e} for closed-form formulas, {REL_NUMERIC:e} for numerical integration or iterative optimization (studentized range, multivariate t, REML).\n\
- Absolute floor: 1000 × ε × n (double-precision rounding noise) times the quantity's scale: largest absolute data value for location quantities (mean, quantile, mean CI bound); data range for translation-invariant quantities (difference, SD, SE); n × range² for sums of squares; 1 for dimensionless quantities. A common data offset therefore never widens tolerances for quantities that do not depend on it.\n\
- NIST certified values: additionally accounts for unavoidable double-precision rounding of decimal inputs.\n\
- P values: relative agreement on the logarithmic scale is also accepted; any two P values below 1e-300 agree.\n\
- Display-rounded text values: half a unit in the last displayed digit (none in the covered analyses: t, df, F, and χ² are stored in numeric cells and compared at full precision).\n\
- NaN, NA, and infinities agree with each other (Variance leaves non-finite results blank), except +∞ against −∞.\n\
- \"Worst deviation\" is the ratio deviation / tolerance: values above 1 exceed tolerance."
    );
}

/// Writes the per-variant breakdown, shape summary and worst discrepancies of one analysis.
fn write_analysis_detail(s: &mut String, title: &str, list: &[&CaseCheck], cases_path: &str) {
    let _ = writeln!(s, "### {title}\n");
    let mut by_variant: BTreeMap<&str, Tally> = BTreeMap::new();
    let mut by_shape: BTreeMap<&str, Tally> = BTreeMap::new();
    for c in list {
        by_variant.entry(&c.variant).or_default().add(c);
        by_shape.entry(&c.shape).or_default().add(c);
    }
    let _ = writeln!(
        s,
        "| Variant | Cases | Agree | Both refuse | Discrepancies & single-side refusals | Not covered | Agreement rate | Worst deviation |"
    );
    let _ = writeln!(s, "|---|---:|---:|---:|---:|---:|---:|---|");
    for (v, t) in &by_variant {
        let bad = t.n(Verdict::Differ)
            + t.n(Verdict::VarianceRefuses)
            + t.n(Verdict::ReferenceRefuses)
            + t.n(Verdict::Unreadable);
        let _ = writeln!(
            s,
            "| {v} | {} | {} | {} | {bad} | {} | {} | {} |",
            t.cases,
            t.n(Verdict::Agree),
            t.n(Verdict::BothRefuse),
            t.n(Verdict::NotCovered),
            t.rate(),
            t.worst_text()
        );
    }
    let _ = writeln!(
        s,
        "\nBy data shape: {}\n",
        by_shape
            .iter()
            .map(|(k, t)| format!("{k} {} ({})", t.cases, t.rate()))
            .collect::<Vec<_>>()
            .join("; ")
    );
    write_discrepancies(s, list, cases_path);
}

/// Writes the discrepant-key summary and the 5 worst cases for one analysis.
fn write_discrepancies(s: &mut String, list: &[&CaseCheck], cases_path: &str) {
    let mut by_key: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for c in list.iter().filter(|c| c.verdict.is_discrepancy()) {
        if c.verdict == Verdict::Differ {
            for k in c.keys.iter().filter(|k| !k.ok) {
                let base = k.key.split('.').next().unwrap_or(&k.key).to_string();
                let e = by_key.entry(base).or_insert((0, c.id.clone()));
                e.0 += 1;
            }
        } else {
            let e = by_key.entry(format!("[{}]", c.verdict.label())).or_insert((0, c.id.clone()));
            e.0 += 1;
        }
    }
    if !by_key.is_empty() {
        let _ = writeln!(
            s,
            "Discrepant quantities: {}\n",
            by_key
                .iter()
                .map(|(k, (n, id))| format!("`{k}` ×{n} (e.g. `{id}`)"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    let mut worst: Vec<&&CaseCheck> = list.iter().filter(|c| c.verdict.is_discrepancy()).collect();
    worst.sort_by(|a, b| {
        let ra = a.worst.as_ref().map_or(f64::INFINITY, |w| w.1);
        let rb = b.worst.as_ref().map_or(f64::INFINITY, |w| w.1);
        rb.total_cmp(&ra)
    });
    if !worst.is_empty() {
        let _ = writeln!(s, "Worst cases:\n");
        for c in worst.iter().take(5) {
            let detail =
                match c.keys.iter().filter(|k| !k.ok).max_by(|a, b| a.ratio.total_cmp(&b.ratio)) {
                    Some(k) => format!(
                        "`{}`: Variance {} / {} {} ({})",
                        k.key,
                        fmt_num(k.variance),
                        c.oracle,
                        fmt_num(k.reference),
                        k.how
                    ),
                    None => c.message.clone(),
                };
            let _ = writeln!(
                s,
                "- `{}` - {} - {} - {detail}\n  `cargo run -p variance-validate --release -- replay --cases {} --id {}`",
                c.id,
                c.variant,
                c.verdict.label(),
                cases_path,
                c.id
            );
        }
        let _ = writeln!(s);
    }
}

/// Builds the Markdown report.
pub fn markdown(checks: &[CaseCheck], ctx: &Context) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# Variance Validation: Comparison Against R and NIST Certified Values\n");
    for l in &ctx.lines {
        let _ = writeln!(s, "- {l}");
    }
    let _ = writeln!(s);
    write_summary(&mut s, checks);
    let _ = writeln!(s, "\n## Details by Analysis\n");
    let mut groups: BTreeMap<String, Vec<&CaseCheck>> = BTreeMap::new();
    for c in checks {
        groups.entry(format!("{} ({})", c.analysis, c.oracle)).or_default().push(c);
    }
    for (title, list) in &groups {
        write_analysis_detail(&mut s, title, list, &ctx.cases_path);
    }
    if let Some(r) = &ctx.resolutions {
        let _ = writeln!(s, "\n## Discrepancies Found and Resolution\n\n{r}");
    }
    s
}

/// Escapes `&`, `<` and `>` for HTML output.
fn escape(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Renders inline backtick code spans inside HTML-escaped text.
fn inline(t: &str) -> String {
    let mut out = String::new();
    let mut code = false;
    for part in escape(t).split('`') {
        if code {
            let _ = write!(out, "<code>{part}</code>");
        } else {
            out.push_str(part);
        }
        code = !code;
    }
    out
}

/// Converts the report's Markdown (headings, tables, lists, paragraphs) to a standalone page.
pub fn html(md: &str) -> String {
    let mut body = String::new();
    let mut in_table = false;
    let mut in_list = false;
    let mut header_row = true;
    for line in md.lines() {
        let t = line.trim_end();
        if !t.starts_with('|') && in_table {
            body.push_str("</table>\n");
            in_table = false;
        }
        if !t.starts_with("- ") && !t.starts_with("  ") && in_list {
            body.push_str("</ul>\n");
            in_list = false;
        }
        if let Some(h) = t.strip_prefix("### ") {
            let _ = writeln!(body, "<h3>{}</h3>", inline(h));
        } else if let Some(h) = t.strip_prefix("## ") {
            let _ = writeln!(body, "<h2>{}</h2>", inline(h));
        } else if let Some(h) = t.strip_prefix("# ") {
            let _ = writeln!(body, "<h1>{}</h1>", inline(h));
        } else if t.starts_with('|') {
            if !in_table {
                body.push_str("<table>\n");
                in_table = true;
                header_row = true;
            }
            let cells: Vec<&str> = t.trim_matches('|').split('|').map(str::trim).collect();
            if cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':')) {
                header_row = false;
                continue;
            }
            let tag = if header_row { "th" } else { "td" };
            body.push_str("<tr>");
            for c in cells {
                let _ = write!(body, "<{tag}>{}</{tag}>", inline(c));
            }
            body.push_str("</tr>\n");
        } else if let Some(item) = t.strip_prefix("- ") {
            if !in_list {
                body.push_str("<ul>\n");
                in_list = true;
            }
            let _ = writeln!(body, "<li>{}</li>", inline(item));
        } else if let Some(cont) = t.strip_prefix("  ") {
            let _ = writeln!(body, "<div class=\"cmd\">{}</div>", inline(cont));
        } else if !t.is_empty() {
            let _ = writeln!(body, "<p>{}</p>", inline(t));
        }
    }
    if in_table {
        body.push_str("</table>\n");
    }
    if in_list {
        body.push_str("</ul>\n");
    }
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>Variance Validation</title><style>\
body{{font-family:system-ui,sans-serif;max-width:1200px;margin:24px auto;padding:0 16px;color:#1d1d1f;background:#fff}}\
table{{border-collapse:collapse;margin:8px 0 16px;font-size:13px;display:block;overflow-x:auto}}\
th,td{{border:1px solid #d0d0d6;padding:4px 8px;text-align:left}}th{{background:#f2f2f6}}\
code{{background:#f2f2f6;padding:1px 4px;border-radius:3px;font-size:12px}}.cmd{{margin:0 0 6px 24px;font-size:12px}}\
@media (prefers-color-scheme: dark){{body{{background:#161618;color:#e8e8ea}}th{{background:#26262a}}th,td{{border-color:#3a3a40}}code{{background:#26262a}}}}\
</style></head><body>\n{body}</body></html>\n"
    )
}
