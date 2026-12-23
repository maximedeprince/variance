//! One module per analysis: the data file, the R code and the quantities compared.

mod agreement;
mod ancova;
mod anova1;
mod anova2;
mod anova2_rm;
mod anova3;
mod cluster;
mod cmh;
mod cochran_q;
mod contingency;
mod correlation;
mod cox;
mod cronbach;
mod curves;
mod deming;
mod descriptive;
mod diagnostic;
mod equivalence;
mod explore_more;
mod linear;
mod logistic;
mod mc;
mod multiple_t;
mod multireg;
mod nested;
mod nonlin;
mod normality;
mod one_sample;
mod partial_corr;
mod pca;
mod processing;
mod processing_reshape;
mod roc_compare;
mod simulate;
mod survival;
mod ttest;

use crate::book::{Book, cell, interval};
use crate::script::{Header, Script};
use crate::{Export, Lang, Options, RExportError};
use variance_analysis::AnalysisInput;
use variance_core::ParamSet;
use variance_core::results::ResultRow;
use variance_core::table::DataTable;

/// Everything an analysis module needs.
pub struct Ctx<'a> {
    /// Input of the analysis (table, data sets analysed, parameters).
    pub input: &'a AnalysisInput<'a>,
    /// Parameters merged with the defaults.
    pub params: &'a ParamSet,
    /// Variance's results.
    pub book: Book<'a>,
    /// Name of the analysis in the menus.
    pub def_name: &'a str,
    /// Name of the results sheet.
    pub sheet_name: &'a str,
    /// Name of the data table.
    pub input_name: &'a str,
    /// Options of the export.
    pub opts: &'a Options,
}

impl Ctx<'_> {
    /// The data table.
    pub fn table(&self) -> &DataTable {
        self.input.table
    }

    /// New script in the language of the export.
    pub fn script(&self) -> Script {
        Script::new(self.opts.lang)
    }

    /// Confidence level (fraction).
    pub fn conf(&self) -> f64 {
        variance_analysis::spec::read_confidence(self.params)
    }

    /// Label of the confidence intervals ("95% CI").
    pub fn ci_label(&self) -> String {
        variance_analysis::build::ci_label(self.conf())
    }

    /// Text parameter.
    pub fn s(&self, key: &str, default: &'static str) -> String {
        self.params.str(key, default).to_string()
    }

    /// Alternative hypothesis in R's words.
    pub fn alternative(&self) -> &'static str {
        match self.params.str("tail", "two") {
            "greater" => "greater",
            "less" => "less",
            _ => "two.sided",
        }
    }

    /// Header of the script and the finished files.
    pub fn finish(
        &self,
        s: Script,
        title: String,
        chapter: (u32, &'static str, &'static str),
        data: String,
    ) -> Export {
        let header = Header {
            title,
            def_name: self.def_name,
            sheet_name: self.sheet_name,
            input_name: self.input_name,
            script_file: &self.opts.script_file,
            data_file: &self.opts.data_file,
            chapter,
        };
        Export { script: s.finish(&header), data }
    }

    /// Localized text.
    pub fn tr<'s>(&self, fr: &'s str, en: &'s str) -> &'s str {
        match self.opts.lang {
            Lang::Fr => fr,
            Lang::En => en,
        }
    }
}

/// Guide chapter for data processing.
pub const CH_PROCESS: (u32, &str, &str) = (12, "Traitement des données", "Data processing");
/// Guide chapter for descriptive statistics and exploration.
pub const CH_DESCRIBE: (u32, &str, &str) = (13, "Décrire et explorer", "Describing and exploring");
/// Guide chapter for comparing groups.
pub const CH_GROUPS: (u32, &str, &str) = (14, "Comparer des groupes", "Comparing groups");
/// Guide chapter for contingency tables.
pub const CH_CONTINGENCY: (u32, &str, &str) = (15, "Tables de contingence", "Contingency tables");
/// Guide chapter for correlation and linear regression.
pub const CH_REGRESSION: (u32, &str, &str) =
    (16, "Corrélation et régression", "Correlation and regression");
/// Guide chapter for curve fitting.
pub const CH_CURVES: (u32, &str, &str) = (17, "Ajustement de courbes", "Curve fitting");
/// Guide chapter for survival analysis.
pub const CH_SURVIVAL: (u32, &str, &str) = (18, "Analyse de survie", "Survival analysis");
/// Guide chapter for method comparison and ROC curves.
pub const CH_DIAGNOSTIC: (u32, &str, &str) =
    (19, "Comparaison de méthodes et courbes ROC", "Method comparison and ROC curves");
/// Guide chapter for multivariate analyses.
pub const CH_MULTIVARIATE: (u32, &str, &str) =
    (20, "Analyses multivariées", "Multivariate analyses");
/// Guide chapter for simulation.
pub const CH_SIMULATE: (u32, &str, &str) = (21, "Simulation", "Simulation");
/// Guide chapter for agreement between raters and reliability.
pub const CH_AGREEMENT: (u32, &str, &str) =
    (22, "Accord entre évaluateurs et fiabilité", "Agreement between raters and reliability");

/// Builds the export of an analysis.
pub fn export(analysis: &str, ctx: &Ctx<'_>) -> Result<Export, RExportError> {
    match analysis {
        "transform" => Ok(processing::export_transform(ctx)),
        "transform_conc" => Ok(processing::export_transform_conc(ctx)),
        "normalize" => Ok(processing::export_normalize(ctx)),
        "baseline" => Ok(processing::export_baseline(ctx)),
        "fraction_total" => Ok(processing::export_fraction_total(ctx)),
        "prune" => Ok(processing_reshape::export_prune(ctx)),
        "transpose" => Ok(processing_reshape::export_transpose(ctx)),
        "outliers" => processing_reshape::export_outliers(ctx),
        "extract" => Ok(processing_reshape::export_extract(ctx)),
        "select_transform" => Ok(processing_reshape::export_select_transform(ctx)),
        "descriptive" => descriptive::export(ctx),
        "normality" => normality::export(ctx),
        "pca" => pca::export(ctx),
        "row_stats" => Ok(explore_more::export_row_stats(ctx)),
        "frequency" => explore_more::export_frequency(ctx),
        "compare_expected" => explore_more::export_compare_expected(ctx),
        "smooth" => Ok(explore_more::export_smooth(ctx)),
        "auc" => Ok(explore_more::export_auc(ctx)),
        "pstack" => explore_more::export_pstack(ctx),
        "ttest" => ttest::export(ctx),
        "one_sample" => one_sample::export(ctx),
        "equivalence" => equivalence::export(ctx),
        "anova1" => anova1::export(ctx),
        "anova2" => anova2::export(ctx),
        "anova3" => anova3::export(ctx),
        "ancova" => Ok(ancova::export(ctx)),
        "nested_t" => nested::export(ctx, false),
        "nested_anova" => nested::export(ctx, true),
        "multiple_t" => multiple_t::export(ctx),
        "correlation" => correlation::export(ctx),
        "partial_corr" => partial_corr::export(ctx),
        "linear" => linear::export(ctx),
        "deming" => deming::export(ctx),
        "passing_bablok" => agreement::export_passing_bablok(ctx),
        "multiple_linear" => multireg::export(ctx),
        "logistic_simple" => logistic::export_simple(ctx),
        "multiple_logistic" => Ok(logistic::export_multiple(ctx)),
        "cox" => Ok(cox::export(ctx)),
        "nonlin" => nonlin::export(ctx, false),
        "interpolate" => nonlin::export(ctx, true),
        "spline" => curves::export_spline(ctx),
        "plot_function" => curves::export_plot_function(ctx),
        "contingency" => contingency::export(ctx),
        "mcnemar" => diagnostic::export_mcnemar(ctx),
        "cochran_q" => cochran_q::export(ctx),
        "cmh" => cmh::export(ctx),
        "kappa" => agreement::export_kappa(ctx),
        "fleiss_kappa" => agreement::export_fleiss_kappa(ctx),
        "icc" => agreement::export_icc(ctx),
        "ccc" => agreement::export_ccc(ctx),
        "cronbach" => cronbach::export(ctx),
        "bland_altman" => diagnostic::export_bland_altman(ctx),
        "roc" => diagnostic::export_roc(ctx),
        "roc_compare" => roc_compare::export(ctx),
        "survival" => survival::export(ctx),
        "hclust" => cluster::export_hclust(ctx),
        "kmeans" => cluster::export_kmeans(ctx),
        "sim_xy" => simulate::export_sim_xy(ctx),
        "sim_column" => simulate::export_sim_column(ctx),
        "sim_contingency" => simulate::export_sim_contingency(ctx),
        "monte_carlo" => Ok(simulate::export_monte_carlo(ctx)),
        other => Err(RExportError::UnknownAnalysis(other.to_string())),
    }
}

/// Checks the `k`-th row `r` of a table of coefficients: `b`, `se`, `ci_lo`, `ci_hi`, `p` and the
/// test statistic (its label and its name in the results).
pub fn check_coefficient(s: &mut Script, r: &ResultRow, k: usize, statistic: (&str, &str)) {
    let at = |name: &str| format!("results[['{name}.{k}']]");
    s.check_or_zero(format!("{}: estimate", r.label), at("b"), cell(Some(r), 0), Some(&at("se")));
    s.check(format!("{}: SE", r.label), at("se"), cell(Some(r), 1));
    let (lo, hi) = interval(Some(r), 2);
    s.check(format!("{}: CI lower", r.label), at("ci_lo"), lo);
    s.check(format!("{}: CI upper", r.label), at("ci_hi"), hi);
    let (label, name) = statistic;
    s.check_or_zero(format!("{}: {label}", r.label), at(name), cell(Some(r), 3), None);
    s.check(format!("{}: P value", r.label), at("p"), cell(Some(r), 4));
}

/// Refuses the tables entered as means and SDs (R needs the individual values).
pub fn need_raw_values(t: &DataTable) -> Result<(), RExportError> {
    if t.is_summary_format() {
        return Err(RExportError::OptionNotCovered(
            "data entered as mean, SD and N (R needs the individual values)".into(),
        ));
    }
    Ok(())
}

/// Values of a data set of a column table as an unpaired analysis reads them: one entry per
/// row (missing → `None`) when the data set has a single subcolumn, so that the CSV file
/// keeps the layout of the table; every value in reading order otherwise.
pub fn column_values(t: &DataTable, d: usize) -> Vec<Option<f64>> {
    if t.datasets[d].subcolumns.len() == 1 {
        (0..t.n_rows).map(|r| t.value(d, 0, r)).collect()
    } else {
        t.dataset_values(d).into_iter().map(Some).collect()
    }
}

/// Value of each row of a data set as a paired analysis reads it: the value, or the mean of
/// the replicates of the row.
pub fn row_values(t: &DataTable, d: usize) -> Vec<Option<f64>> {
    (0..t.n_rows).map(|r| variance_analysis::input::row_value(t, d, r)).collect()
}

/// Removes the trailing lines where every column is missing.
pub fn trim_rows(cols: &mut [Vec<Option<f64>>]) {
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
pub fn close_values<'v>(values: impl IntoIterator<Item = &'v f64>) -> bool {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in values {
        if v.is_finite() {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    lo > 0.0 && hi.is_finite() && (hi - lo) / hi < 1e-3
}

/// Whether values are large next to their spread (1e9 + a few units): a model fitted by R
/// on them would lose digits of their differences.
pub fn offset_values<'v>(values: impl IntoIterator<Item = &'v f64>) -> bool {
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

/// Defines `noise` and `clean()`: as Variance documents it, a sum of squares at the level
/// of the rounding noise of double precision, (64ε)² · Σ y² over the raw values `values`,
/// is zero (an exactly null effect, or groups without variability), where R's least squares
/// leave a noise of 1e-16, sometimes negative.
pub fn noise_rule(s: &mut Script, values: &str) {
    s.note(
        "Règle documentée dans le guide : une somme des carrés au niveau du bruit d'arrondi du \
         calcul en double précision, (64ε)² · Σ y², vaut exactement 0 (effet exactement nul, \
         groupes sans variabilité) ; les moindres carrés de R laissent à la place un bruit de \
         l'ordre de 1e-16, parfois négatif. clean() applique cette règle.",
        "Rule documented in the guide: a sum of squares at the level of the rounding noise of \
         the double precision computation, (64ε)² · Σ y², is exactly 0 (exactly null effect, \
         groups without variability); R's least squares leave instead a noise of about 1e-16, \
         sometimes negative. clean() applies this rule.",
    );
    s.code(&format!(
        "noise <- (64 * .Machine$double.eps)^2 * sum({values}^2, na.rm = TRUE)\nclean <- \
         function(ss) if (ss <= noise) 0 else ss"
    ));
}

/// Comment explaining why the values are centered before fitting a model.
pub fn center_note(s: &mut Script) {
    s.note(
        "Les valeurs sont grandes et proches les unes des autres : un modèle ajusté par R sur \
         les valeurs brutes perdrait des chiffres de leurs écarts. Retrancher une même valeur à \
         toutes les données ne change ni les écarts, ni les sommes des carrés, ni les tests ; \
         on retranche donc la moyenne, comme Variance le fait dans ses calculs.",
        "The values are large and close to each other: a model fitted by R on the raw values \
         would lose digits of their differences. Subtracting the same value from all the data \
         changes neither the differences, nor the sums of squares, nor the tests; the mean is \
         therefore subtracted, as Variance does in its computations.",
    );
}

/// R function `log10_rel()` (logarithms relative to a common value), with its explanation.
pub fn log10_rel_function(s: &mut Script) {
    s.note(
        "Les valeurs sont grandes et très proches les unes des autres : log10(x) ne garderait \
         que quelques chiffres de leurs écarts. Comme Variance, on prend les logarithmes \
         relativement à une valeur commune s, ce qui ne change pas les tests (ils ne dépendent \
         que des différences de logarithmes) : log10(x / s) = log1p((x − s) / s) / log(10), \
         calculé à partir de l'écart exact x − s.",
        "The values are large and very close to each other: log10(x) would keep only a few \
         digits of their differences. As Variance does, the logarithms are taken relatively \
         to a common value s, which does not change the tests (they only depend on differences \
         of logarithms): log10(x / s) = log1p((x − s) / s) / log(10), computed from the exact \
         difference x − s.",
    );
    s.code(
        r"log10_rel <- function(x, s) {
  r <- x / s
  ifelse(r >= 0.5 & r <= 2, log1p((x - s) / s) / log(10), log10(x) - log10(s))
}",
    );
}

/// R expression of a column of the data frame `data`.
pub fn col(name: &str) -> String {
    format!("data[[{}]]", crate::rcode::rstr(name))
}
