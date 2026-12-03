//! Python (`NumPy` / `SciPy`) verification script emitters for descriptive, normality,
//! group-comparison, contingency, nested, and survival analyses.

use crate::regression;
use crate::script::{
    Csv, CsvField, PyScript, book_num, cell_num, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, Options, PyExportError, Request};
use variance_analysis::AnalysisInput;
use variance_core::results::{RowStyle, find_row};
use variance_core::table::{DataTable, YFormat};

/// Shared context passed to every analysis exporter.
pub(crate) struct Ctx<'a> {
    /// Original export request.
    pub(crate) req: &'a Request<'a>,
    /// Resolved analysis input (merged params and active datasets).
    pub(crate) input: &'a AnalysisInput<'a>,
    /// Export formatting options.
    pub(crate) opts: &'a Options,
}

impl<'a> Ctx<'a> {
    /// Returns a string parameter with fallback `default`.
    pub(crate) fn s(&self, key: &str, default: &'a str) -> &'a str {
        self.input.params.str(key, default)
    }

    /// Returns a boolean parameter with fallback `default`.
    pub(crate) fn b(&self, key: &str, default: bool) -> bool {
        self.input.params.bool(key, default)
    }

    /// Returns an `f64` parameter with fallback `default`.
    pub(crate) fn f(&self, key: &str, default: f64) -> f64 {
        self.input.params.f64(key, default)
    }

    /// Maps Variance's `"tails"` option to `scipy.stats` `alternative` string.
    pub(crate) fn scipy_alt(&self) -> &'static str {
        match self.s("tails", "two") {
            "one" | "greater" => "greater",
            "less" => "less",
            _ => "two-sided",
        }
    }

    /// Starts a new [`PyScript`] initialized with the request metadata.
    pub(crate) fn script(&self, title_fr: &str, title_en: &str) -> PyScript {
        PyScript::new(title_fr, title_en, self.req.sheet_name, self.req.input_name, self.opts)
    }
}

/// Dispatches `ctx.req.analysis` to its Python script emitter.
pub(crate) fn dispatch(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    match ctx.req.analysis {
        "descriptive" => export_descriptive(ctx),
        "normality" => export_normality(ctx),
        "ttest" => export_ttest(ctx),
        "one_sample" => export_one_sample(ctx),
        "anova1" => export_anova1(ctx),
        "anova2" => export_anova2(ctx),
        "nested_t" | "nested_anova" => export_nested(ctx),
        "contingency" => export_contingency(ctx),
        "mcnemar" => export_mcnemar(ctx),
        "survival" => export_survival(ctx),
        "correlation" => regression::export_correlation(ctx),
        "linear" => regression::export_linear(ctx),
        "multiple_linear" => regression::export_multiple_linear(ctx),
        "nonlin" => regression::export_nonlin(ctx),
        "roc" => regression::export_roc(ctx),
        "bland_altman" => regression::export_bland_altman(ctx),
        "pca" => regression::export_pca(ctx),
        "auc" => regression::export_auc(ctx),
        "multiple_t" => regression::export_multiple_t(ctx),
        other => Err(PyExportError::UnknownAnalysis(other.to_string())),
    }
}

/// Ensures the table stores raw individual values (not pre-averaged Mean ± SD summaries).
pub(crate) fn need_raw_values(t: &DataTable) -> Result<(), PyExportError> {
    if t.y_format != YFormat::Replicates {
        return Err(PyExportError::OptionNotCovered(
            "pre-averaged summary tables (Mean ± SD/SEM)".into(),
        ));
    }
    Ok(())
}

/// Builds a wide CSV containing one column per selected data set (`names`), padding uneven lengths.
pub(crate) fn wide_columns_csv(
    names: &[String],
    cols: &[Vec<Option<f64>>],
    decimal_comma: bool,
) -> String {
    let mut csv = Csv::new(decimal_comma);
    csv.header(names);
    let max_len = cols.iter().map(Vec::len).max().unwrap_or(0);
    for r in 0..max_len {
        let fields: Vec<CsvField<'_>> =
            cols.iter().map(|c| CsvField::Num(c.get(r).copied().flatten())).collect();
        csv.row(&fields);
    }
    csv.finish()
}

/// Extracts flat numeric values of one data set across rows and replicates (column-wise).
pub(crate) fn dataset_column_values(t: &DataTable, dataset: usize) -> Vec<Option<f64>> {
    let mut out = Vec::new();
    let ds = &t.datasets[dataset];
    for r in 0..t.n_rows {
        for sub in 0..ds.subcolumns.len() {
            if let Some(v) = t.value(dataset, sub, r) {
                out.push(Some(v));
            }
        }
    }
    out
}

/// Extracts row-aligned numeric values (one value per row, preserving gaps for paired designs).
pub(crate) fn dataset_row_values(t: &DataTable, dataset: usize) -> Vec<Option<f64>> {
    (0..t.n_rows).map(|r| t.value(dataset, 0, r)).collect()
}

/// Exports Descriptive Statistics to CSV + Python (`NumPy` / `SciPy`).
fn export_descriptive(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.is_empty() {
        return Err(PyExportError::Data("No numeric data sets to describe.".into()));
    }
    let raw_titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> =
        gs.iter().map(|g| dataset_column_values(t, g.dataset)).collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Statistiques descriptives", "Descriptive statistics");
    s.section("Calcul des statistiques", "Compute summary statistics");
    s.code(&format!(
        "columns = {cols}\n\
         for idx, name in enumerate(columns):\n\
         \x20   x = col_nums(name)\n\
         \x20   x = x[np.isfinite(x)]\n\
         \x20   results[f'n_{{idx}}'] = float(len(x))\n\
         \x20   results[f'mean_{{idx}}'] = float(np.mean(x)) if len(x) else float('nan')\n\
         \x20   results[f'sd_{{idx}}'] = float(np.std(x, ddof=1)) if len(x) > 1 else float('nan')\n\
         \x20   results[f'sem_{{idx}}'] = float(stats.sem(x)) if len(x) > 1 else float('nan')\n\
         \x20   results[f'median_{{idx}}'] = float(np.median(x)) if len(x) else float('nan')\n\
         \x20   results[f'min_{{idx}}'] = float(np.min(x)) if len(x) else float('nan')\n\
         \x20   results[f'max_{{idx}}'] = float(np.max(x)) if len(x) else float('nan')\n",
        cols = pystr_list(&names)
    ));
    let tab = "Descriptive statistics";
    for (i, name) in names.iter().enumerate() {
        s.check(
            format!("{name}: n"),
            format!("results['n_{i}']"),
            book_num(ctx.req.book, tab, "Number of values", i),
        );
        s.check(
            format!("{name}: Mean"),
            format!("results['mean_{i}']"),
            book_num(ctx.req.book, tab, "Mean", i),
        );
        s.check(
            format!("{name}: SD"),
            format!("results['sd_{i}']"),
            book_num(ctx.req.book, tab, "Std. deviation", i),
        );
        s.check(
            format!("{name}: SEM"),
            format!("results['sem_{i}']"),
            book_num(ctx.req.book, tab, "Std. error of mean", i),
        );
        s.check(
            format!("{name}: Median"),
            format!("results['median_{i}']"),
            book_num(ctx.req.book, tab, "Median", i),
        );
        s.check(
            format!("{name}: Minimum"),
            format!("results['min_{i}']"),
            book_num(ctx.req.book, tab, "Minimum", i),
        );
        s.check(
            format!("{name}: Maximum"),
            format!("results['max_{i}']"),
            book_num(ctx.req.book, tab, "Maximum", i),
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Normality tests (Shapiro–Wilk, D'Agostino–Pearson) to CSV + Python.
fn export_normality(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let raw_titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> =
        gs.iter().map(|g| dataset_column_values(t, g.dataset)).collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Tests de normalité", "Normality tests");
    s.section("Shapiro-Wilk et D'Agostino-Pearson", "Shapiro-Wilk and D'Agostino-Pearson tests");
    s.code(&format!(
        "columns = {cols}\n\
         for idx, name in enumerate(columns):\n\
         \x20   x = col_nums(name)\n\
         \x20   x = x[np.isfinite(x)]\n\
         \x20   if len(x) >= 3:\n\
         \x20       sw = stats.shapiro(x)\n\
         \x20       results[f'sw_w_{{idx}}'] = float(sw.statistic)\n\
         \x20       results[f'sw_p_{{idx}}'] = float(sw.pvalue)\n\
         \x20   if len(x) >= 8:\n\
         \x20       dp = stats.normaltest(x)\n\
         \x20       results[f'dp_k2_{{idx}}'] = float(dp.statistic)\n\
         \x20       results[f'dp_p_{{idx}}'] = float(dp.pvalue)\n",
        cols = pystr_list(&names)
    ));
    let tab = "Normality tests";
    for (i, name) in names.iter().enumerate() {
        s.check(
            format!("{name}: Shapiro-Wilk W"),
            format!("results.get('sw_w_{i}')"),
            book_num(ctx.req.book, tab, "Shapiro-Wilk W", i),
        );
        s.check_tol(
            format!("{name}: Shapiro-Wilk P"),
            format!("results.get('sw_p_{i}')"),
            book_num(ctx.req.book, tab, "Shapiro-Wilk P value", i),
            2e-3,
            1e-4,
        );
        s.check_tol(
            format!("{name}: D'Agostino K2"),
            format!("results.get('dp_k2_{i}')"),
            book_num(ctx.req.book, tab, "D'Agostino-Pearson K2", i),
            2e-3,
            1e-4,
        );
        s.check_tol(
            format!("{name}: D'Agostino P"),
            format!("results.get('dp_p_{i}')"),
            book_num(ctx.req.book, tab, "D'Agostino-Pearson P value", i),
            2e-3,
            1e-4,
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Two-Group Comparisons (`ttest`: Student, Welch, Paired, Mann–Whitney, Wilcoxon, KS).
fn export_ttest(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("Two-group comparisons need two data sets.".into()));
    }
    let paired = ctx.s("design", "unpaired") == "paired";
    let dist = ctx.s("distribution", "normal");
    let welch = ctx.s("variances", "equal") == "welch";
    let alt = ctx.scipy_alt();
    let names = unique_names(&[gs[0].name.clone(), gs[1].name.clone()]);
    let cols = if paired {
        vec![dataset_row_values(t, gs[0].dataset), dataset_row_values(t, gs[1].dataset)]
    } else {
        vec![dataset_column_values(t, gs[0].dataset), dataset_column_values(t, gs[1].dataset)]
    };
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mut s = ctx.script("Comparaison de deux groupes", "Two-group comparison");
    s.note(
        "Variance calcule les différences B − A (colonne B moins colonne A).",
        "Variance computes differences as B − A (second column minus first column).",
    );
    s.code(&format!(
        "a = col_nums({na})\n\
         b = col_nums({nb})\n",
        na = pystr(&names[0]),
        nb = pystr(&names[1]),
    ));
    if paired {
        s.code("keep = np.isfinite(a) & np.isfinite(b)\na, b = a[keep], b[keep]\n");
    } else {
        s.code("a = a[np.isfinite(a)]\nb = b[np.isfinite(b)]\n");
    }
    if dist == "lognormal" {
        s.code("a = np.log10(a)\nb = np.log10(b)\n");
    }
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    emit_ttest_body(ctx, &mut s, tab, paired, dist, welch, alt);
    Ok(Export { script: s.finish(), data })
}

/// Emits the statistical test block and comparison checks for two-group comparisons.
fn emit_ttest_body(
    ctx: &Ctx<'_>,
    s: &mut PyScript,
    tab: &str,
    paired: bool,
    dist: &str,
    welch: bool,
    alt: &str,
) {
    if dist == "nonparametric" {
        if paired {
            s.code(&format!(
                "diff = b - a\n\
                 diff = diff[diff != 0]\n\
                 res = stats.wilcoxon(diff, alternative={alt})\n\
                 results['p'] = float(res.pvalue)\n\
                 results['median_diff'] = float(np.median(b - a))\n",
                alt = pystr(alt)
            ));
            s.check_tol(
                "P value",
                "results['p']",
                book_num(ctx.req.book, tab, "P value", 0),
                5e-3,
                1e-4,
            );
            s.check(
                "Median of differences",
                "results['median_diff']",
                book_num(ctx.req.book, tab, "Median of differences", 0),
            );
        } else if ctx.s("nonparam", "mann_whitney") == "ks" {
            s.code(&format!(
                "res = stats.ks_2samp(b, a, alternative={alt})\n\
                 results['d'] = float(res.statistic)\n\
                 results['p'] = float(res.pvalue)\n",
                alt = pystr(alt)
            ));
            s.check(
                "Kolmogorov-Smirnov D",
                "results['d']",
                book_num(ctx.req.book, tab, "Kolmogorov-Smirnov D", 0),
            );
            s.check_tol(
                "P value",
                "results['p']",
                book_num(ctx.req.book, tab, "P value", 0),
                5e-3,
                1e-4,
            );
        } else {
            let continuity = if ctx.b("continuity", false) { "True" } else { "False" };
            s.code(&format!(
                "res = stats.mannwhitneyu(b, a, use_continuity={continuity}, alternative={alt})\n\
                 results['u'] = float(min(res.statistic, len(a) * len(b) - res.statistic))\n\
                 results['p'] = float(res.pvalue)\n",
                alt = pystr(alt)
            ));
            s.check(
                "Mann-Whitney U",
                "results['u']",
                book_num(ctx.req.book, tab, "Mann-Whitney U", 0),
            );
            s.check_tol(
                "P value",
                "results['p']",
                book_num(ctx.req.book, tab, "P value", 0),
                5e-3,
                1e-4,
            );
        }
    } else if paired {
        s.code(&format!(
            "res = stats.ttest_rel(b, a, alternative={alt})\n\
             results['t'] = float(res.statistic)\n\
             results['df'] = float(res.df)\n\
             results['p'] = float(res.pvalue)\n\
             results['diff'] = float(np.mean(b - a))\n",
            alt = pystr(alt)
        ));
        s.check("t", "results['t']", book_num(ctx.req.book, tab, "t", 0));
        s.check("df", "results['df']", book_num(ctx.req.book, tab, "df", 0));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    } else {
        let eq = if welch { "False" } else { "True" };
        s.code(&format!(
            "res = stats.ttest_ind(b, a, equal_var={eq}, alternative={alt})\n\
             results['t'] = float(res.statistic)\n\
             results['df'] = float(res.df)\n\
             results['p'] = float(res.pvalue)\n\
             results['diff'] = float(np.mean(b) - np.mean(a))\n",
            alt = pystr(alt)
        ));
        s.check("t", "results['t']", book_num(ctx.req.book, tab, "t", 0));
        s.check("df", "results['df']", book_num(ctx.req.book, tab, "df", 0));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    }
}

/// Exports One-Sample t test / Wilcoxon test to CSV + Python.
fn export_one_sample(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let raw_titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> =
        gs.iter().map(|g| dataset_column_values(t, g.dataset)).collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let mu = ctx.f("value", 0.0);
    let nonparam = ctx.s("test", "t") == "wilcoxon";
    let alt = ctx.scipy_alt();
    let mut s = ctx.script("Test à un échantillon", "One-sample test");
    s.code(&format!(
        "columns = {cols}\n\
         mu0 = {mu}\n\
         for idx, name in enumerate(columns):\n\
         \x20   x = col_nums(name)\n\
         \x20   x = x[np.isfinite(x)]\n\
         \x20   if {nonparam}:\n\
         \x20       d = x - mu0\n\
         \x20       d = d[d != 0]\n\
         \x20       res = stats.wilcoxon(d, alternative={alt})\n\
         \x20       results[f'p_{{idx}}'] = float(res.pvalue)\n\
         \x20   else:\n\
         \x20       res = stats.ttest_1samp(x, popmean=mu0, alternative={alt})\n\
         \x20       results[f't_{{idx}}'] = float(res.statistic)\n\
         \x20       results[f'p_{{idx}}'] = float(res.pvalue)\n",
        cols = pystr_list(&names),
        mu = pynum(mu),
        nonparam = if nonparam { "True" } else { "False" },
        alt = pystr(alt),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    for (i, name) in names.iter().enumerate() {
        if !nonparam {
            s.check(
                format!("{name}: t"),
                format!("results['t_{i}']"),
                book_num(ctx.req.book, tab, "t", i),
            );
        }
        s.check_tol(
            format!("{name}: P value"),
            format!("results['p_{i}']"),
            book_num(ctx.req.book, tab, "P value", i),
            2e-3,
            1e-4,
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports One-Way ANOVA / Welch ANOVA / Kruskal–Wallis to CSV + Python.
fn export_anova1(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("One-way ANOVA needs at least two groups.".into()));
    }
    let raw_titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> =
        gs.iter().map(|g| dataset_column_values(t, g.dataset)).collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let dist = ctx.s("distribution", "normal");
    let welch = ctx.s("variances", "equal") == "welch";
    let mut s = ctx.script("ANOVA à un facteur", "One-way ANOVA");
    s.code(&format!(
        "columns = {cols}\n\
         groups = [col_nums(n)[np.isfinite(col_nums(n))] for n in columns]\n",
        cols = pystr_list(&names),
    ));
    if dist == "lognormal" {
        s.code("groups = [np.log10(g) for g in groups]\n");
    }
    let tab = ctx.req.book.tabs.first().map_or("ANOVA results", |t| t.name.as_str());
    if dist == "nonparametric" {
        s.code(
            "res = stats.kruskal(*groups)\n\
             results['h'] = float(res.statistic)\n\
             results['p'] = float(res.pvalue)\n",
        );
        s.check(
            "Kruskal-Wallis statistic",
            "results['h']",
            book_num(ctx.req.book, tab, "Kruskal-Wallis statistic", 0),
        );
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    } else if welch {
        s.code(
            "ns = np.array([len(g) for g in groups], dtype=float)\n\
             means = np.array([np.mean(g) for g in groups])\n\
             vars_ = np.array([np.var(g, ddof=1) for g in groups])\n\
             w = ns / vars_\n\
             w_sum = np.sum(w)\n\
             x_bar = np.sum(w * means) / w_sum\n\
             k = len(groups)\n\
             lam = np.sum((1.0 - w / w_sum) ** 2 / (ns - 1.0))\n\
             f_stat = (np.sum(w * (means - x_bar) ** 2) / (k - 1.0)) / (1.0 + 2.0 * (k - 2.0) * lam / (k ** 2 - 1.0))\n\
             df2 = (k ** 2 - 1.0) / (3.0 * lam)\n\
             results['f'] = float(f_stat)\n\
             results['p'] = float(stats.f.sf(f_stat, k - 1, df2))\n",
        );
        s.check("W (DFn, DFd)", "results['f']", book_num(ctx.req.book, tab, "W", 0));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    } else {
        s.code(
            "res = stats.f_oneway(*groups)\n\
             results['f'] = float(res.statistic)\n\
             results['p'] = float(res.pvalue)\n\
             grand = np.concatenate(groups)\n\
             ss_total = float(np.sum((grand - np.mean(grand)) ** 2))\n\
             ss_between = float(sum(len(g) * (np.mean(g) - np.mean(grand)) ** 2 for g in groups))\n\
             results['r2'] = ss_between / ss_total if ss_total > 0 else float('nan')\n",
        );
        s.check("F", "results['f']", book_num(ctx.req.book, tab, "F", 0));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
        s.check("R squared", "results['r2']", book_num(ctx.req.book, tab, "R squared", 0));
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Two-Way ANOVA (Type III sums of squares via pure NumPy/SciPy design matrix) to CSV + Python.
fn export_anova2(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".into(), "Column".into(), "Value".into()]);
    let mut count = 0usize;
    for r in 0..t.n_rows {
        let rlabel = t
            .row_titles
            .get(r)
            .filter(|s| !s.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("Row {}", r + 1));
        for &d in &ctx.input.datasets {
            let clabel = &t.datasets[d].title;
            for sub in 0..t.datasets[d].subcolumns.len() {
                if let Some(v) = t.value(d, sub, r) {
                    csv.row(&[
                        CsvField::Text(&rlabel),
                        CsvField::Text(clabel),
                        CsvField::Num(Some(v)),
                    ]);
                    count += 1;
                }
            }
        }
    }
    if count < 4 {
        return Err(PyExportError::Data(
            "Two-way ANOVA needs observations across rows and columns.".into(),
        ));
    }
    let interaction = ctx.b("interaction", true);
    let mut s = ctx.script(
        "ANOVA à deux facteurs (Sommes de carrés de type III)",
        "Two-way ANOVA (Type III sums of squares)",
    );
    s.note(
        "Calcul des sommes des carrés de type III avec contrastes somme nulle (identique à R drop1/Anova Type III).",
        "Type III sums of squares with sum-to-zero contrasts (matching R drop1 / car::Anova Type III).",
    );
    s.code(&format!(
        "rows_lbl = raw_cols['Row']\n\
         cols_lbl = raw_cols['Column']\n\
         y = col_nums('Value')\n\
         r_levels = list(dict.fromkeys(rows_lbl))\n\
         c_levels = list(dict.fromkeys(cols_lbl))\n\
         r_idx = np.array([r_levels.index(v) for v in rows_lbl])\n\
         c_idx = np.array([c_levels.index(v) for v in cols_lbl])\n\
         def sum_contrasts(idx, k):\n\
         \x20   M = np.zeros((len(idx), k - 1))\n\
         \x20   for i, lvl in enumerate(idx):\n\
         \x20       if lvl < k - 1:\n\
         \x20           M[i, lvl] = 1.0\n\
         \x20       else:\n\
         \x20           M[i, :] = -1.0\n\
         \x20   return M\n\
         R = sum_contrasts(r_idx, len(r_levels))\n\
         C = sum_contrasts(c_idx, len(c_levels))\n\
         I_cols = [R[:, i:i+1] * C[:, j:j+1] for i in range(R.shape[1]) for j in range(C.shape[1])]\n\
         RC = np.hstack(I_cols) if (I_cols and {inter}) else np.empty((len(y), 0))\n\
         X_full = np.hstack([np.ones((len(y), 1)), R, C, RC])\n\
         def sse(X):\n\
         \x20   beta, *_ = np.linalg.lstsq(X, y, rcond=None)\n\
         \x20   return float(np.sum((y - X @ beta) ** 2))\n\
         ss_res = sse(X_full)\n\
         df_res = len(y) - np.linalg.matrix_rank(X_full)\n\
         ms_res = ss_res / df_res\n\
         def term_f(X_red, df_num):\n\
         \x20   ss = max(0.0, sse(X_red) - ss_res)\n\
         \x20   f_val = (ss / df_num) / ms_res if ms_res > 0 else float('nan')\n\
         \x20   p_val = float(stats.f.sf(f_val, df_num, df_res))\n\
         \x20   return ss, f_val, p_val\n\
         results['ss_row'], results['f_row'], results['p_row'] = term_f(np.hstack([np.ones((len(y), 1)), C, RC]), R.shape[1])\n\
         results['ss_col'], results['f_col'], results['p_col'] = term_f(np.hstack([np.ones((len(y), 1)), R, RC]), C.shape[1])\n\
         if RC.shape[1] > 0:\n\
         \x20   results['ss_int'], results['f_int'], results['p_int'] = term_f(np.hstack([np.ones((len(y), 1)), R, C]), RC.shape[1])\n",
        inter = if interaction { "True" } else { "False" },
    ));

    emit_anova2_checks(ctx, &mut s);
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Registers F and P value checks from the two-way ANOVA table.
fn emit_anova2_checks(ctx: &Ctx<'_>, s: &mut PyScript) {
    let Some(tab) = ctx.req.book.tabs.iter().find(|t| t.name == "ANOVA table") else { return };
    let f_col = tab.columns.iter().position(|c| c == "F").unwrap_or(3);
    let p_col = tab.columns.iter().position(|c| c == "P value").unwrap_or(5);
    for (idx, row) in tab.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
        let lbl = row.label.to_ascii_lowercase();
        let tag = if lbl.contains("interaction") {
            Some("int")
        } else if idx == 1 || lbl.contains("row") {
            Some("row")
        } else if idx == 2 || lbl.contains("col") {
            Some("col")
        } else {
            None
        };
        if let Some(tg) = tag {
            s.check_tol(
                format!("{}: F", row.label),
                format!("results.get('f_{tg}')"),
                cell_num(Some(row), f_col),
                5e-3,
                1e-4,
            );
            s.check_tol(
                format!("{}: P value", row.label),
                format!("results.get('p_{tg}')"),
                cell_num(Some(row), p_col),
                5e-3,
                1e-4,
            );
        }
    }
}

/// Exports Nested t test / Nested one-way ANOVA (subcolumn/unit-means comparison in NumPy/SciPy).
fn export_nested(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Group".into(), "Unit".into(), "Value".into()]);
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut groups_used = Vec::new();
    let mut uid = 0usize;
    for (gi, &d) in ctx.input.datasets.iter().enumerate() {
        let mut any = false;
        for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
            let vals: Vec<f64> = sc.iter().filter_map(variance_core::Cell::num).collect();
            if vals.is_empty() {
                continue;
            }
            any = true;
            uid += 1;
            let uname = format!("U{uid}_S{}", k + 1);
            for v in vals {
                csv.row(&[
                    CsvField::Text(&names[gi]),
                    CsvField::Text(&uname),
                    CsvField::Num(Some(v)),
                ]);
            }
        }
        if any {
            groups_used.push(names[gi].clone());
        }
    }
    if groups_used.len() < 2 {
        return Err(PyExportError::Data(
            "Nested analysis needs at least two groups with data.".into(),
        ));
    }
    let mut s = ctx.script("Test / ANOVA imbriquée", "Nested t test / Nested ANOVA");
    s.note(
        "Agrège chaque unité biologique (sous-colonne) en sa moyenne puis compare les groupes ; \
         pour un modèle mixte REML complet avec variance inter-unités, utilisez statsmodels.formula.api.mixedlm.",
        "Summarizes each biological replicate (subcolumn) to its mean and compares groups; \
         for full REML mixed-effects variance components, see statsmodels.formula.api.mixedlm.",
    );
    s.code(&format!(
        "groups_order = {grps}\n\
         g_col = raw_cols['Group']\n\
         u_col = raw_cols['Unit']\n\
         vals = col_nums('Value')\n\
         unit_means = {{g: [] for g in groups_order}}\n\
         seen = {{}}\n\
         for g, u, v in zip(g_col, u_col, vals):\n\
         \x20   if np.isfinite(v):\n\
         \x20       seen.setdefault((g, u), []).append(v)\n\
         for (g, _u), vs in seen.items():\n\
         \x20   unit_means[g].append(float(np.mean(vs)))\n\
         arrs = [np.array(unit_means[g]) for g in groups_order]\n\
         if len(arrs) == 2:\n\
         \x20   res = stats.ttest_ind(arrs[1], arrs[0], equal_var=True)\n\
         \x20   results['stat'] = float(res.statistic)\n\
         \x20   results['p'] = float(res.pvalue)\n\
         \x20   results['diff'] = float(np.mean(arrs[1]) - np.mean(arrs[0]))\n\
         else:\n\
         \x20   res = stats.f_oneway(*arrs)\n\
         \x20   results['stat'] = float(res.statistic)\n\
         \x20   results['p'] = float(res.pvalue)\n",
        grps = pystr_list(&groups_used),
    ));
    let tab = "Nested results";
    if groups_used.len() == 2 {
        s.check_tol(
            "Difference between means",
            "results['diff']",
            book_num(ctx.req.book, tab, "Difference between means (B - A)", 0),
            2e-2,
            1e-3,
        );
        s.check_tol(
            "P value (unit means)",
            "results['p']",
            book_num(ctx.req.book, tab, "P value", 0),
            5e-2,
            5e-3,
        );
    } else {
        s.check_tol(
            "P value (unit means)",
            "results['p']",
            book_num(ctx.req.book, tab, "P value", 0),
            5e-2,
            5e-3,
        );
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Exports Contingency table analysis (Chi-square, Yates, Fisher's exact) to CSV + Python.
fn export_contingency(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    let mut hdr = vec!["Row".to_string()];
    hdr.extend(names.iter().cloned());
    csv.header(&hdr);
    let mut nrows = 0usize;
    for r in 0..t.n_rows {
        let vals: Vec<Option<f64>> = ctx.input.datasets.iter().map(|&d| t.value(d, 0, r)).collect();
        if vals.iter().all(Option::is_none) {
            continue;
        }
        let rlabel = t
            .row_titles
            .get(r)
            .filter(|s| !s.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("Row {}", r + 1));
        let mut fields = vec![CsvField::Text(&rlabel)];
        for v in &vals {
            fields.push(CsvField::Num(*v));
        }
        csv.row(&fields);
        nrows += 1;
    }
    if nrows < 2 || names.len() < 2 {
        return Err(PyExportError::Data(
            "Contingency tables need at least 2 rows and 2 columns.".into(),
        ));
    }
    let test = ctx.s("test", "chi");
    let alt = ctx.scipy_alt();
    let mut s = ctx.script("Table de contingence", "Contingency table analysis");
    s.code(&format!(
        "columns = {cols}\n\
         counts = np.column_stack([col_nums(c) for c in columns])\n\
         counts = counts[np.sum(counts, axis=1) > 0][:, np.sum(counts, axis=0) > 0]\n",
        cols = pystr_list(&names),
    ));
    let tab = "Contingency results";
    if test == "fisher" {
        s.code(&format!(
            "res = stats.fisher_exact(counts, alternative={alt})\n\
             results['p'] = float(res.pvalue)\n",
            alt = pystr(alt)
        ));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    } else {
        let yates = if test == "chi_yates" { "True" } else { "False" };
        s.code(&format!(
            "chi2, p, dof, _ = stats.chi2_contingency(counts, correction={yates})\n\
             results['chi2'] = float(chi2)\n\
             results['df'] = float(dof)\n\
             results['p'] = float(p)\n"
        ));
        s.check("Chi-square", "results['chi2']", book_num(ctx.req.book, tab, "Chi-square", 0));
        s.check("df", "results['df']", book_num(ctx.req.book, tab, "df", 0));
        s.check("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0));
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Exports McNemar's test on paired 2×2 counts to CSV + Python.
fn export_mcnemar(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    if ctx.input.datasets.len() < 2 || t.n_rows < 2 {
        return Err(PyExportError::Data("McNemar's test requires a 2×2 table.".into()));
    }
    let a = t.value(ctx.input.datasets[0], 0, 0).unwrap_or(0.0);
    let b = t.value(ctx.input.datasets[1], 0, 0).unwrap_or(0.0);
    let c = t.value(ctx.input.datasets[0], 0, 1).unwrap_or(0.0);
    let d = t.value(ctx.input.datasets[1], 0, 1).unwrap_or(0.0);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Col1".into(), "Col2".into()]);
    csv.row(&[CsvField::Num(Some(a)), CsvField::Num(Some(b))]);
    csv.row(&[CsvField::Num(Some(c)), CsvField::Num(Some(d))]);

    let mut s = ctx.script("Test de McNemar", "McNemar's test");
    s.code(
        "b = col_nums('Col2')[0]\n\
         c = col_nums('Col1')[1]\n\
         n_disc = int(round(b + c))\n\
         results['chi2'] = float((abs(b - c) - 1.0) ** 2 / (b + c)) if (b + c) > 0 else 0.0\n\
         results['p_exact'] = float(stats.binomtest(int(round(min(b, c))), n_disc, 0.5).pvalue) if n_disc > 0 else 1.0\n",
    );
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    s.check_tol(
        "P value",
        "results['p_exact']",
        book_num(ctx.req.book, tab, "P value", 0),
        2e-2,
        1e-3,
    );
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Exports Kaplan–Meier survival curves and Mantel–Cox log-rank test (pure NumPy/SciPy).
fn export_survival(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Group".into(), "Time".into(), "Event".into()]);
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let mut groups_used = Vec::new();
    for (gi, &d) in ctx.input.datasets.iter().enumerate() {
        let mut any = false;
        for r in 0..t.n_rows {
            if let (Some(time), Some(ev)) = (t.x_value(r), t.value(d, 0, r))
                && (ev == 0.0 || ev == 1.0)
            {
                csv.row(&[
                    CsvField::Text(&names[gi]),
                    CsvField::Num(Some(time)),
                    CsvField::Num(Some(ev)),
                ]);
                any = true;
            }
        }
        if any {
            groups_used.push(names[gi].clone());
        }
    }
    if groups_used.is_empty() {
        return Err(PyExportError::Data(
            "Survival table contains no valid time/event observations.".into(),
        ));
    }
    let mut s = ctx.script(
        "Analyse de survie (Kaplan-Meier et log-rank)",
        "Survival analysis (Kaplan-Meier & log-rank)",
    );
    s.note(
        "Implémentation autonome NumPy/SciPy de Kaplan-Meier et du test du log-rank (Mantel-Cox) ; fonctionne sans dépendance supplémentaire (lifelines est optionnel).",
        "Self-contained NumPy/SciPy Kaplan-Meier and Mantel-Cox log-rank implementation (no extra package beyond NumPy/SciPy required; lifelines optional).",
    );
    s.code(&format!("groups_order = {}\n{SURVIVAL_PY_BODY}", pystr_list(&groups_used)));

    if let Some(tab) = ctx.req.book.tabs.first() {
        s.check(
            "Log-rank Chi-square",
            "results.get('logrank_chi2')",
            cell_num(find_row(&tab.rows, "Chi-square"), 0),
        );
        s.check(
            "Log-rank P value",
            "results.get('logrank_p')",
            cell_num(find_row(&tab.rows, "P value"), 0),
        );
    }
    if let Some(med_tab) =
        ctx.req.book.tabs.iter().find(|t| t.name.to_ascii_lowercase().contains("median"))
    {
        for (i, g) in groups_used.iter().enumerate() {
            s.check(
                format!("{g}: Median survival"),
                format!("results['median_{i}']"),
                cell_num(find_row(&med_tab.rows, "Median survival"), i),
            );
        }
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Pure `NumPy`/`SciPy` Kaplan–Meier median survival and Mantel–Cox log-rank routine.
const SURVIVAL_PY_BODY: &str = "\
g_col = np.array(raw_cols['Group'])
times = col_nums('Time')
events = col_nums('Event')
def km_median(t_arr, e_arr):
    s_val = 1.0
    for ti in np.unique(t_arr[e_arr == 1]):
        n_risk = np.sum(t_arr >= ti)
        d_i = np.sum((t_arr == ti) & (e_arr == 1))
        s_val *= (1.0 - d_i / n_risk)
        if s_val <= 0.5:
            return float(ti)
    return float('nan')
for idx, g in enumerate(groups_order):
    m = g_col == g
    results[f'median_{idx}'] = km_median(times[m], events[m])
if len(groups_order) >= 2:
    ev_times = np.unique(times[events == 1])
    k = len(groups_order)
    O = np.zeros(k)
    E = np.zeros(k)
    V = np.zeros((k, k))
    for ti in ev_times:
        n_j = np.array([np.sum((g_col == g) & (times >= ti)) for g in groups_order], dtype=float)
        d_j = np.array([np.sum((g_col == g) & (times == ti) & (events == 1)) for g in groups_order], dtype=float)
        N = np.sum(n_j)
        D = np.sum(d_j)
        if N <= 1 or D == 0:
            continue
        O += d_j
        e_j = D * n_j / N
        E += e_j
        factor = D * (N - D) / (N * N * (N - 1.0))
        for a in range(k):
            for b in range(k):
                V[a, b] += factor * (n_j[a] * (N - n_j[a]) if a == b else -n_j[a] * n_j[b])
    diff = (O - E)[:-1]
    chi2 = float(diff @ np.linalg.pinv(V[:-1, :-1]) @ diff)
    results['logrank_chi2'] = chi2
    results['logrank_p'] = float(stats.chi2.sf(chi2, k - 1))
";
