//! One module per family of analyses: the data file, the Python code and the quantities
//! compared with Variance.
//!
//! Each script reproduces Variance's documented method (the same one as the R export, which
//! the validation bench checks against R): when `NumPy` or `SciPy` compute a quantity another way
//! (exact or approximate P values, ties, zeros), the script writes the computation out. An
//! option the script cannot reproduce faithfully is refused with
//! [`PyExportError::OptionNotCovered`], which points to Check in R.

mod agreement;
mod ancova;
mod anova;
mod anova3;
mod cluster;
mod cmh;
mod cochran_q;
mod cox;
mod cronbach;
mod curves;
mod describe;
mod diagnostic;
mod equivalence;
mod explore;
mod explore_more;
mod groups;
mod logistic;
mod mc;
mod multireg;
mod nested;
mod nonlin;
mod partial_corr;
mod processing;
mod processing_reshape;
mod regression;
mod roc_compare;
mod simulate;
mod survival;
mod tables;

use crate::script::{Book, Csv, CsvField, PyScript};
use crate::{Export, Options, PyExportError, Request};
use variance_analysis::AnalysisInput;
use variance_core::table::DataTable;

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
    /// The data table.
    pub(crate) fn table(&self) -> &'a DataTable {
        self.input.table
    }

    /// Variance's results.
    pub(crate) fn book(&self) -> Book<'a> {
        Book { book: self.req.book }
    }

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

    /// Alternative hypothesis of the `tail` option in `SciPy`'s words.
    pub(crate) fn alt(&self) -> &'static str {
        match self.s("tail", "two") {
            "greater" => "greater",
            "less" => "less",
            _ => "two-sided",
        }
    }

    /// Confidence level (fraction).
    pub(crate) fn conf(&self) -> f64 {
        variance_analysis::spec::read_confidence(self.input.params)
    }

    /// Label of the confidence intervals ("95% CI").
    pub(crate) fn ci_label(&self) -> String {
        variance_analysis::build::ci_label(self.conf())
    }

    /// Starts a new [`PyScript`] initialized with the request metadata.
    pub(crate) fn script(&self, title_fr: &str, title_en: &str) -> PyScript {
        PyScript::new(title_fr, title_en, self.req.sheet_name, self.req.input_name, self.opts)
    }
}

/// Dispatches `ctx.req.analysis` to its Python script emitter.
pub(crate) fn dispatch(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    match ctx.req.analysis {
        "descriptive" => describe::export_descriptive(ctx),
        "normality" => describe::export_normality(ctx),
        "ttest" => groups::export_ttest(ctx),
        "one_sample" => groups::export_one_sample(ctx),
        "equivalence" => equivalence::export_equivalence(ctx),
        "multiple_t" => groups::export_multiple_t(ctx),
        "anova1" => anova::export_anova1(ctx),
        "anova2" => anova::export_anova2(ctx),
        "anova3" => anova3::export_anova3(ctx),
        "ancova" => Ok(ancova::export_ancova(ctx)),
        "nested_t" | "nested_anova" => nested::export_nested(ctx),
        "pstack" => explore_more::export_pstack(ctx),
        "contingency" => tables::export_contingency(ctx),
        "mcnemar" => tables::export_mcnemar(ctx),
        "cochran_q" => cochran_q::export(ctx),
        "cmh" => cmh::export(ctx),
        "kappa" => agreement::export_kappa(ctx),
        "fleiss_kappa" => agreement::export_fleiss_kappa(ctx),
        "icc" => agreement::export_icc(ctx),
        "ccc" => agreement::export_ccc(ctx),
        "cronbach" => cronbach::export_cronbach(ctx),
        "survival" => survival::export_survival(ctx),
        "correlation" => regression::export_correlation(ctx),
        "partial_corr" => partial_corr::export_partial_corr(ctx),
        "linear" => Ok(regression::export_linear(ctx)),
        "multiple_linear" => multireg::export_multiple_linear(ctx),
        "nonlin" => nonlin::export_nonlin(ctx, false),
        "interpolate" => nonlin::export_nonlin(ctx, true),
        "deming" => curves::export_deming(ctx),
        "passing_bablok" => agreement::export_passing_bablok(ctx),
        "logistic_simple" => logistic::export_simple(ctx),
        "multiple_logistic" => logistic::export_multiple(ctx),
        "cox" => cox::export_cox(ctx),
        "spline" => curves::export_spline(ctx),
        "plot_function" => curves::export_plot_function(ctx),
        "roc" => diagnostic::export_roc(ctx),
        "roc_compare" => roc_compare::export_roc_compare(ctx),
        "bland_altman" => diagnostic::export_bland_altman(ctx),
        "pca" => explore::export_pca(ctx),
        "hclust" => cluster::export_hclust(ctx),
        "kmeans" => cluster::export_kmeans(ctx),
        "auc" => explore::export_auc(ctx),
        "row_stats" => Ok(explore_more::export_row_stats(ctx)),
        "frequency" => explore_more::export_frequency(ctx),
        "compare_expected" => explore_more::export_compare_expected(ctx),
        "smooth" => Ok(explore_more::export_smooth(ctx)),
        "outliers" => explore_more::export_outliers(ctx),
        "transform" => Ok(processing::export_transform(ctx)),
        "transform_conc" => Ok(processing::export_transform_conc(ctx)),
        "normalize" => Ok(processing::export_normalize(ctx)),
        "baseline" => Ok(processing::export_baseline(ctx)),
        "fraction_total" => Ok(processing::export_fraction_total(ctx)),
        "prune" => Ok(processing_reshape::export_prune(ctx)),
        "transpose" => Ok(processing_reshape::export_transpose(ctx)),
        "extract" => Ok(processing_reshape::export_extract(ctx)),
        "select_transform" => Ok(processing_reshape::export_select_transform(ctx)),
        "sim_xy" => simulate::export_sim_xy(ctx),
        "sim_column" => simulate::export_sim_column(ctx),
        "sim_contingency" => simulate::export_sim_contingency(ctx),
        "monte_carlo" => Ok(simulate::export_monte_carlo(ctx)),
        other => Err(PyExportError::UnknownAnalysis(other.to_string())),
    }
}

/// Refuses the tables entered as means and SDs (the scripts need the individual values).
pub(crate) fn need_raw_values(t: &DataTable) -> Result<(), PyExportError> {
    if t.is_summary_format() {
        return Err(PyExportError::OptionNotCovered(
            "data entered as mean, SD and N (the script needs the individual values)".into(),
        ));
    }
    Ok(())
}

/// Builds a wide CSV with one column per data set (`names`), padding uneven lengths.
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

/// The Y columns of one data set in a wide XY file.
pub(crate) struct XyColumns {
    /// Title of the data set (unique).
    pub(crate) title: String,
    /// Names of its Y columns in the file.
    pub(crate) columns: Vec<String>,
}

/// Wide XY file: the column `X` (after `Row`, the label of each row, when `with_rows`), then
/// the Y columns of each data set (`title`, or `title [1]`, `title [2]`… with replicates; the
/// mean for data entered as mean, SD and N). One line per row of the table with a Y value and
/// an X value (or without X when `unknowns`: values to interpolate).
pub(crate) fn xy_wide_csv(
    t: &DataTable,
    datasets: &[usize],
    decimal_comma: bool,
    with_rows: bool,
    unknowns: bool,
) -> (String, Vec<XyColumns>) {
    let mut raw = vec!["X".to_string()];
    raw.extend(datasets.iter().map(|&d| t.datasets[d].title.clone()));
    let titles: Vec<String> = crate::script::unique_names(&raw).into_iter().skip(1).collect();
    let summary = t.is_summary_format();
    let mut header: Vec<String> =
        if with_rows { vec!["Row".into(), "X".into()] } else { vec!["X".into()] };
    let first = header.len();
    let mut counts = Vec::new();
    for (&d, title) in datasets.iter().zip(&titles) {
        let reps = if summary { 1 } else { t.datasets[d].subcolumns.len().max(1) };
        if reps == 1 {
            header.push(title.clone());
        } else {
            header.extend((1..=reps).map(|k| format!("{title} [{k}]")));
        }
        counts.push(reps);
    }
    // Names made unique over the whole header, then given back to their data sets.
    let header = crate::script::unique_names(&header);
    let mut sets = Vec::new();
    let mut at = first;
    for (title, n) in titles.iter().zip(counts) {
        sets.push(XyColumns { title: title.clone(), columns: header[at..at + n].to_vec() });
        at += n;
    }
    let mut csv = Csv::new(decimal_comma);
    csv.header(&header);
    for r in 0..t.n_rows {
        let x = t.x_value(r);
        if x.is_none() && !unknowns {
            continue;
        }
        let mut ys: Vec<Option<f64>> = Vec::new();
        for &d in datasets {
            if summary {
                ys.push(t.row_summary(d, r).map(|s| s.mean).filter(|v| v.is_finite()));
            } else {
                let reps = t.datasets[d].subcolumns.len().max(1);
                ys.extend((0..reps).map(|k| t.value(d, k, r)));
            }
        }
        if ys.iter().all(Option::is_none) {
            continue;
        }
        let label = t.row_label(r);
        let mut fields = Vec::new();
        if with_rows {
            fields.push(CsvField::Text(&label));
        }
        fields.push(CsvField::Num(x));
        fields.extend(ys.into_iter().map(CsvField::Num));
        csv.row(&fields);
    }
    (csv.finish(), sets)
}

/// Python function `row_means(names)`: the mean of the Y columns `names` of each line,
/// ignoring the missing values (NaN for a line without value).
pub(crate) const ROW_MEANS_PY: &str = r"def row_means(names):
    m = np.column_stack([col_nums(c) for c in names])
    count = np.sum(np.isfinite(m), axis=1)
    with np.errstate(invalid='ignore', divide='ignore'):
        return np.where(count > 0, np.nansum(m, axis=1) / count, np.nan)";

/// Values of a data set as an unpaired analysis reads them: one entry per row (missing →
/// `None`) when the data set has a single subcolumn, so that the CSV file keeps the layout of
/// the table; every value in reading order otherwise.
pub(crate) fn column_values(t: &DataTable, d: usize) -> Vec<Option<f64>> {
    if t.datasets[d].subcolumns.len() == 1 {
        (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()
    } else {
        t.dataset_values(d).into_iter().map(Some).collect()
    }
}

/// Value of each row of a data set as a paired analysis reads it: the value, or the mean of
/// the replicates of the row.
pub(crate) fn row_values(t: &DataTable, d: usize) -> Vec<Option<f64>> {
    (0..t.n_rows).map(|r| variance_analysis::input::row_value(t, d, r)).collect()
}

/// Removes the trailing lines where every column is missing.
pub(crate) fn trim_rows(cols: &mut [Vec<Option<f64>>]) {
    let n = cols
        .iter()
        .map(|c| c.iter().rposition(Option::is_some).map_or(0, |i| i + 1))
        .max()
        .unwrap_or(0);
    for c in cols.iter_mut() {
        c.truncate(n);
    }
}

/// Whether positive values share so many leading digits (1e9 + a few units) that their
/// base-10 logarithms must be taken relatively to a common value to keep the digits of
/// their differences, as Variance does.
pub(crate) fn close_values<'v>(values: impl IntoIterator<Item = &'v f64>) -> bool {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in values {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    lo > 0.0 && hi.is_finite() && (hi - lo) / hi < 1e-3
}

/// Whether values are large next to their spread (1e9 + a few units): sums of squares
/// computed on them would lose digits of their differences.
pub(crate) fn offset_values<'v>(values: impl IntoIterator<Item = &'v f64>) -> bool {
    let (mut lo, mut hi, mut big) = (f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
    for &v in values {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
            big = big.max(v.abs());
        }
    }
    hi > lo && big / (hi - lo) > 1e4
}

/// Defines `noise` and `clean()`: as Variance documents it, a sum of squares at the level of
/// the rounding noise of double precision, (64ε)² · Σ y² over the values `values`, is zero
/// (an exactly null effect, or groups without variability).
pub(crate) fn noise_rule(s: &mut PyScript, values: &str) {
    s.note(
        "Règle documentée dans le guide : une somme des carrés au niveau du bruit d'arrondi du \
         calcul en double précision, (64ε)² · Σ y², vaut exactement 0 (effet exactement nul, \
         groupes sans variabilité). clean() applique cette règle.",
        "Rule documented in the guide: a sum of squares at the level of the rounding noise of \
         the double precision computation, (64ε)² · Σ y², is exactly 0 (exactly null effect, \
         groups without variability). clean() applies this rule.",
    );
    s.code(&format!(
        "noise = (64 * np.finfo(float).eps) ** 2 * float(np.nansum(np.asarray({values}) ** 2))\n\
         def clean(ss):\n\
         \x20   return 0.0 if ss <= noise else float(ss)"
    ));
}

/// Comment explaining why the values are centered before computing sums of squares.
pub(crate) fn center_note(s: &mut PyScript) {
    s.note(
        "Les valeurs sont grandes et proches les unes des autres : on leur retranche leur \
         moyenne, ce qui ne change ni les écarts, ni les sommes des carrés, ni les tests, mais \
         garde tous les chiffres de leurs écarts, comme Variance le fait dans ses calculs.",
        "The values are large and close to each other: their mean is subtracted, which changes \
         neither the differences, nor the sums of squares, nor the tests, but keeps all the \
         digits of their differences, as Variance does in its computations.",
    );
}

/// Python function `log10_rel()` (logarithms relative to a common value), with its
/// explanation.
pub(crate) fn log10_rel_function(s: &mut PyScript) {
    s.note(
        "Les valeurs sont grandes et très proches les unes des autres : np.log10(x) ne \
         garderait que quelques chiffres de leurs écarts. Comme Variance, on prend les \
         logarithmes relativement à une valeur commune s, ce qui ne change pas les tests : \
         log10(x / s) = log1p((x − s) / s) / ln(10), calculé à partir de l'écart exact x − s.",
        "The values are large and very close to each other: np.log10(x) would keep only a few \
         digits of their differences. As Variance does, the logarithms are taken relatively to \
         a common value s, which does not change the tests: log10(x / s) = \
         log1p((x − s) / s) / ln(10), computed from the exact difference x − s.",
    );
    s.code(
        "def log10_rel(x, s):\n\
         \x20   x = np.asarray(x, dtype=float)\n\
         \x20   r = x / s\n\
         \x20   near = (r >= 0.5) & (r <= 2)\n\
         \x20   return np.where(near, np.log1p((x - s) / s) / math.log(10), np.log10(x) - np.log10(s))\n",
    );
}

/// Python function adjusting P values for multiple comparisons with the methods Variance
/// offers (its option keys: `bonferroni`, `sidak`, `holm_sidak`, `hochberg`, `fdr_bh`,
/// `fdr_by`, `fdr_bky`, `none`).
pub(crate) fn p_adjust_function(s: &mut PyScript) {
    s.note(
        "Bonferroni : min(1, m·P) ; Šídák : 1 − (1 − P)^m ; Holm-Šídák : la P de rang r devient \
         1 − (1 − P)^(m − r + 1), chacune au moins égale à la précédente ; Hochberg, \
         Benjamini-Hochberg (BH) et Benjamini-Yekutieli (BY) comme p.adjust() de R ; méthode \
         en deux étapes de Benjamini, Krieger et Yekutieli (BKY) : la valeur q est le plus \
         petit taux Q auquel la procédure déclare la comparaison découverte.",
        "Bonferroni: min(1, m·P); Šídák: 1 − (1 − P)^m; Holm-Šídák: the P value of rank r \
         becomes 1 − (1 − P)^(m − r + 1), each at least the previous one; Hochberg, \
         Benjamini-Hochberg (BH) and Benjamini-Yekutieli (BY) as R's p.adjust(); two-stage \
         method of Benjamini, Krieger and Yekutieli (BKY): the q value is the smallest rate Q \
         at which the procedure declares the comparison a discovery.",
    );
    s.code(
        r"def p_adjust(p, method):
    p = np.asarray(p, dtype=float)
    ok = np.isfinite(p)
    if not ok.all():  # undefined P values are left out of the family
        out = np.full(len(p), np.nan)
        out[ok] = p_adjust(p[ok], method)
        return out
    m = len(p)
    if m == 0 or method == 'none':
        return p.copy()
    order = np.argsort(p, kind='stable')
    ps = p[order]
    i = np.arange(1, m + 1)
    if method == 'bonferroni':
        adj = np.minimum(1.0, ps * m)
    elif method == 'holm':
        adj = np.minimum(1.0, np.maximum.accumulate((m - i + 1) * ps))
    elif method == 'sidak':
        adj = 1.0 - (1.0 - ps) ** m
    elif method == 'holm_sidak':
        adj = np.maximum.accumulate(1.0 - (1.0 - ps) ** (m - i + 1))
    elif method == 'hochberg':
        adj = np.minimum(1.0, np.minimum.accumulate(((m - i + 1) * ps)[::-1])[::-1])
    elif method == 'fdr_bh':
        adj = np.minimum(1.0, np.minimum.accumulate((m / i * ps)[::-1])[::-1])
    elif method == 'fdr_by':
        c = np.sum(1.0 / i)
        adj = np.minimum(1.0, np.minimum.accumulate((c * m / i * ps)[::-1])[::-1])
    elif method == 'fdr_bky':
        smin = np.minimum.accumulate((ps / i)[::-1])[::-1]
        def count_at(t):
            r1 = int(np.sum(smin * m <= t))
            if r1 == 0 or r1 == m:
                return r1
            return int(np.sum(smin * (m - r1) <= t))
        cands = np.unique(np.concatenate([smin * m, np.outer(smin, m - np.arange(1, m)).ravel()]))
        cands = cands[cands <= 0.5 + 1e-15]
        counts = np.array([count_at(t) for t in cands])
        adj = np.ones(m)
        for k in range(1, m + 1):
            ok = np.nonzero(counts >= k)[0]
            if len(ok):
                adj[k - 1] = min(1.0, cands[ok[0]] / (1 - cands[ok[0]]))
    else:
        raise ValueError(method)
    out = np.empty(m)
    out[order] = adj
    return out
",
    );
}
