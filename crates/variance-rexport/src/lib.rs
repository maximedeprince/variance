//! # variance-rexport
//!
//! Export of a results sheet for R, so that a researcher can confirm Variance's results
//! with another program: the data the analysis used, as a CSV file, and a commented R
//! script that redoes the analysis with the options chosen, step by step, then puts every
//! result of R next to the value Variance shows.
//!
//! The script calls R's own functions (`t.test`, `aov`, `TukeyHSD`, `chisq.test`,
//! `survival::survdiff`…) with the options that match the methods documented in Variance's
//! guide. When Variance documents a method that R does not provide (Hodges-Lehmann
//! interval from order statistics, Gehan-Breslow-Wilcoxon weights…), the script writes the
//! documented formula with R's primitives and explains it. The R code of each analysis
//! follows the reference computations of the validation bench (`validation/r/reference.R`),
//! which agree with Variance on every case of its campaigns.
//!
//! Covered: all 49 registered analyses across data processing, descriptive statistics,
//! normality & PCA, group comparisons (t tests, one-sample, one-/two-/three-way ANOVA with
//! repeated measures and mixed-effects models, nested tests, multiple t tests), correlation
//! and regression (linear, Deming, multiple linear/Poisson, logistic, Cox, nonlinear &
//! interpolation, splines & functions), contingency/diagnostic/ROC, survival, clustering,
//! and simulations (including Monte Carlo).

mod analyses;
mod book;
mod data;
mod rcode;
mod script;

use variance_core::{DataTable, ParamSet, Project, ResultBook};

/// Why a results sheet cannot be exported for R; the message is shown to the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RExportError {
    /// The analysis is not in the registry.
    #[error("Unknown analysis '{0}'.")]
    UnknownAnalysis(String),
    /// The export does not cover this analysis (named by the analysis' name).
    #[error("The R export does not cover this analysis yet ({0}).")]
    NotCovered(&'static str),
    /// The export does not cover an option of a covered analysis (described in words).
    #[error("The R export does not cover {0} yet.")]
    OptionNotCovered(String),
    /// The data do not suit the analysis.
    #[error("{0}")]
    Data(String),
}

/// Language of the comments of the script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// French.
    Fr,
    /// English.
    En,
}

/// What to export: a results sheet and the data it analyses.
pub struct Request<'a> {
    /// Identifier of the analysis in the registry (`"ttest"`, `"anova1"`…).
    pub analysis: &'a str,
    /// Data table analysed.
    pub table: &'a DataTable,
    /// Data sets analysed (empty = all).
    pub datasets: &'a [usize],
    /// Parameters of the results sheet (merged here with the analysis defaults).
    pub params: &'a ParamSet,
    /// Results computed by Variance (their values are copied into the script).
    pub book: &'a ResultBook,
    /// Project (user equations, info constants, target sheets).
    pub project: &'a Project,
    /// Name of the results sheet.
    pub sheet_name: &'a str,
    /// Name of the data table.
    pub input_name: &'a str,
}

/// Options of the export.
#[derive(Debug, Clone)]
pub struct Options {
    /// Language of the comments.
    pub lang: Lang,
    /// File name of the script (shown in the instructions of the script).
    pub script_file: String,
    /// File name of the data file, read by the script from its own folder.
    pub data_file: String,
    /// Decimal comma and semicolon separator in the CSV file (read by `read.csv2`).
    pub decimal_comma: bool,
}

/// The two files of an export.
#[derive(Debug, Clone, PartialEq)]
pub struct Export {
    /// The R script (UTF-8).
    pub script: String,
    /// The data (CSV, UTF-8 with a byte order mark so that spreadsheets read the accents).
    pub data: String,
}

/// Analyses the export covers, with a short description used in the messages.
pub const COVERED: &[&str] = &[
    "transform",
    "transform_conc",
    "normalize",
    "baseline",
    "fraction_total",
    "prune",
    "transpose",
    "outliers",
    "extract",
    "select_transform",
    "descriptive",
    "normality",
    "pca",
    "row_stats",
    "frequency",
    "compare_expected",
    "smooth",
    "auc",
    "pstack",
    "ttest",
    "one_sample",
    "equivalence",
    "anova1",
    "anova2",
    "anova3",
    "ancova",
    "nested_t",
    "nested_anova",
    "multiple_t",
    "correlation",
    "partial_corr",
    "linear",
    "deming",
    "passing_bablok",
    "multiple_linear",
    "logistic_simple",
    "multiple_logistic",
    "cox",
    "nonlin",
    "interpolate",
    "spline",
    "plot_function",
    "contingency",
    "mcnemar",
    "cochran_q",
    "cmh",
    "kappa",
    "fleiss_kappa",
    "icc",
    "ccc",
    "cronbach",
    "bland_altman",
    "roc",
    "roc_compare",
    "survival",
    "hclust",
    "kmeans",
    "sim_xy",
    "sim_column",
    "sim_contingency",
    "monte_carlo",
];

/// Builds the data file and the R script of a results sheet, or explains why the R export
/// does not cover it.
///
/// # Errors
///
/// [`RExportError`]: an unknown analysis, an analysis or an option the export does not
/// cover, or data that do not suit the analysis.
pub fn export(req: &Request<'_>, opts: &Options) -> Result<Export, RExportError> {
    let Some(def) = variance_analysis::find(req.analysis) else {
        return Err(RExportError::UnknownAnalysis(req.analysis.to_string()));
    };
    if !COVERED.contains(&req.analysis) {
        return Err(RExportError::NotCovered(def.name));
    }
    let params = def.default_params().merged(req.params);
    let datasets: Vec<usize> = if req.datasets.is_empty() {
        (0..req.table.datasets.len()).collect()
    } else {
        req.datasets.iter().copied().filter(|&d| d < req.table.datasets.len()).collect()
    };
    let input = variance_analysis::AnalysisInput {
        table: req.table,
        datasets,
        params: &params,
        project: req.project,
        input_name: req.input_name,
        input_id: None,
    };
    let ctx = analyses::Ctx {
        input: &input,
        params: &params,
        book: book::Book::new(req.book),
        def_name: def.name,
        sheet_name: req.sheet_name,
        input_name: req.input_name,
        opts,
    };
    analyses::export(req.analysis, &ctx)
}

/// File name of the data file that goes with a script: same stem, `.csv`.
pub fn data_file_name(script_file: &str) -> String {
    let stem = script_file
        .strip_suffix(".R")
        .or_else(|| script_file.strip_suffix(".r"))
        .unwrap_or(script_file);
    format!("{stem}.csv")
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_core::table::{GridCol, TableKind, YFormat};

    fn two_groups() -> DataTable {
        let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 5);
        t.datasets[0].title = "Control".into();
        t.datasets[1].title = "Treated, \"high\"".into();
        for (r, (a, b)) in [(4.1, 5.0), (3.9, 5.6), (4.5, 6.1), (4.0, 5.2)].iter().enumerate() {
            t.set_number(GridCol::Y(0, 0), r, *a);
            t.set_number(GridCol::Y(1, 0), r, *b);
        }
        t.set_number(GridCol::Y(1, 0), 4, 5.9);
        t
    }

    fn run(
        analysis: &str,
        t: &DataTable,
        params: &ParamSet,
        lang: Lang,
    ) -> Result<Export, RExportError> {
        let def = variance_analysis::find(analysis).unwrap();
        let project = Project::new();
        let book = variance_analysis::run(def, t, &[], params, &project, "Data 1", None)
            .map_err(|e| RExportError::Data(e.to_string()))?;
        let req = Request {
            analysis,
            table: t,
            datasets: &[],
            params,
            book: &book,
            project: &project,
            sheet_name: "Results 1",
            input_name: "Data 1",
        };
        let opts = Options {
            lang,
            script_file: "check.R".into(),
            data_file: data_file_name("check.R"),
            decimal_comma: false,
        };
        export(&req, &opts)
    }

    #[test]
    fn unpaired_t_test_script_and_data() {
        let e = run("ttest", &two_groups(), &ParamSet::new(), Lang::Fr).unwrap();
        assert!(e.data.starts_with('\u{feff}'));
        assert!(e.data.contains("Control,\"Treated, \"\"high\"\"\"\r\n4.1,5\r\n"));
        assert!(e.data.contains("\r\n,5.9\r\n"), "missing value of the shorter column: {}", e.data);
        let s = &e.script;
        assert!(s.contains("t.test(b, a, var.equal = TRUE, alternative = \"two.sided\""));
        assert!(s.contains("data[[\"Treated, \\\"high\\\"\"]]"));
        assert!(s.contains("read.csv(data_file"));
        assert!(s.contains("check(\"P value\", results$p, "));
        assert!(s.contains("Comparaison avec Variance"));
        assert!(s.contains("Rscript \"check.R\""));
        let en = run("ttest", &two_groups(), &ParamSet::new(), Lang::En).unwrap();
        assert!(en.script.contains("Comparison with Variance"));
        assert_eq!(en.data, e.data);
    }

    #[test]
    fn every_registered_analysis_is_covered_and_unknown_is_explained() {
        for def in variance_analysis::registry() {
            assert!(
                COVERED.contains(&def.id),
                "registered analysis '{}' ({}) is missing from COVERED",
                def.id,
                def.name
            );
        }
        assert_eq!(COVERED.len(), variance_analysis::registry().len());
        let t = two_groups();
        let project = Project::new();
        let req = Request {
            analysis: "nonexistent_analysis",
            table: &t,
            datasets: &[],
            params: &ParamSet::new(),
            book: &ResultBook::default(),
            project: &project,
            sheet_name: "Results 1",
            input_name: "Data 1",
        };
        let opts = Options {
            lang: Lang::En,
            script_file: "check.R".into(),
            data_file: "check.csv".into(),
            decimal_comma: false,
        };
        let e = export(&req, &opts).unwrap_err().to_string();
        assert!(e.contains("Unknown analysis 'nonexistent_analysis'"), "{e}");
    }

    #[test]
    fn data_file_has_the_stem_of_the_script() {
        assert_eq!(data_file_name("my test.R"), "my test.csv");
        assert_eq!(data_file_name("x.r"), "x.csv");
        assert_eq!(data_file_name("noext"), "noext.csv");
    }
}
