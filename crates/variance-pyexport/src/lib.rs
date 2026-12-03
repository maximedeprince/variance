//! # variance-pyexport
//!
//! Export of a Variance results sheet for Python (`NumPy` / `SciPy`): the analysed data as a
//! UTF-8 CSV file alongside a standalone, commented `.py` script that reruns the analysis
//! independently and compares every value against Variance.

mod analyses;
mod regression;
mod script;

use variance_core::{DataTable, ParamSet, Project, ResultBook};

/// Why a results sheet cannot be exported for Python; shown directly to the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PyExportError {
    /// The analysis identifier is not registered.
    #[error("Unknown analysis '{0}'.")]
    UnknownAnalysis(String),
    /// The Python exporter does not yet cover this analysis.
    #[error("The Python export does not cover this analysis yet ({0}).")]
    NotCovered(&'static str),
    /// A specific option of a covered analysis is not yet supported in Python export.
    #[error("The Python export does not cover {0} yet.")]
    OptionNotCovered(String),
    /// The input data do not satisfy the analysis requirements.
    #[error("{0}")]
    Data(String),
}

/// Language of the comments inside the generated Python script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// English comments.
    En,
    /// French comments.
    Fr,
}

/// Input describing the results sheet to export for Python verification.
pub struct Request<'a> {
    /// Registered analysis identifier (for example `"ttest"`, `"anova1"`, `"nonlin"`).
    pub analysis: &'a str,
    /// Analysed data table.
    pub table: &'a DataTable,
    /// Selected data set indices (empty means all).
    pub datasets: &'a [usize],
    /// Analysis parameters merged over defaults.
    pub params: &'a ParamSet,
    /// Computed Variance results whose numbers are compared against Python.
    pub book: &'a ResultBook,
    /// Owning project (custom equations, constants).
    pub project: &'a Project,
    /// Display name of the results sheet.
    pub sheet_name: &'a str,
    /// Display name of the input table.
    pub input_name: &'a str,
}

/// Formatting and file naming options for the exported Python script and CSV.
#[derive(Debug, Clone)]
pub struct Options {
    /// Comment language (`En` or `Fr`).
    pub lang: Lang,
    /// File name of the `.py` script.
    pub script_file: String,
    /// Companion `.csv` file name loaded by the script from its own folder.
    pub data_file: String,
    /// Whether the CSV uses semicolons and decimal commas.
    pub decimal_comma: bool,
}

/// Exported standalone Python script and companion UTF-8 CSV file.
#[derive(Debug, Clone, PartialEq)]
pub struct Export {
    /// Standalone commented `.py` script (UTF-8).
    pub script: String,
    /// Companion CSV data file (UTF-8 with BOM).
    pub data: String,
}

/// Registered analysis identifiers covered by Python verification export.
pub const COVERED: &[&str] = &[
    "descriptive",
    "normality",
    "ttest",
    "one_sample",
    "anova1",
    "anova2",
    "nested_t",
    "nested_anova",
    "multiple_t",
    "correlation",
    "linear",
    "multiple_linear",
    "nonlin",
    "contingency",
    "mcnemar",
    "survival",
    "roc",
    "bland_altman",
    "pca",
    "auc",
];

/// Derives the companion `.csv` file name from a `.py` script file name.
#[must_use]
pub fn data_file_name(script_file: &str) -> String {
    let stem = script_file
        .strip_suffix(".py")
        .or_else(|| script_file.strip_suffix(".PY"))
        .unwrap_or(script_file);
    format!("{stem}.csv")
}

/// Generates the commented Python verification script and companion CSV for a results sheet.
///
/// # Errors
///
/// Returns [`PyExportError`] if the analysis is unknown, not yet covered by Python export, or its
/// input table/options cannot be exported.
pub fn export(req: &Request<'_>, opts: &Options) -> Result<Export, PyExportError> {
    let Some(def) = variance_analysis::find(req.analysis) else {
        return Err(PyExportError::UnknownAnalysis(req.analysis.to_string()));
    };
    if !COVERED.contains(&req.analysis) {
        return Err(PyExportError::NotCovered(def.name));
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
    let ctx = analyses::Ctx { req, input: &input, opts };
    analyses::dispatch(&ctx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_core::table::{Cell, TableKind, YFormat};

    #[test]
    fn generates_valid_python_for_ttest_and_anova1_in_en_and_fr() {
        let mut table = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 5);
        table.datasets[0].title = "Control".into();
        table.datasets[1].title = "Drug A".into();
        table.datasets[2].title = "Drug B".into();
        for (r, (a, b, c)) in [
            (10.0, 14.0, 18.0),
            (11.0, 15.0, 19.0),
            (9.5, 13.5, 17.5),
            (10.5, 16.0, 20.0),
            (10.2, 14.8, 18.7),
        ]
        .into_iter()
        .enumerate()
        {
            table.datasets[0].subcolumns[0][r] = Cell::number(a);
            table.datasets[1].subcolumns[0][r] = Cell::number(b);
            table.datasets[2].subcolumns[0][r] = Cell::number(c);
        }
        let project = Project::new();
        for analysis in ["ttest", "anova1", "descriptive", "normality"] {
            let def = variance_analysis::find(analysis).unwrap();
            let params = def.default_params();
            let ds = if analysis == "ttest" { vec![0, 1] } else { vec![0, 1, 2] };
            let book = variance_analysis::run(def, &table, &ds, &params, &project, "Data 1", None)
                .unwrap();
            for lang in [Lang::En, Lang::Fr] {
                let req = Request {
                    analysis,
                    table: &table,
                    datasets: &ds,
                    params: &params,
                    book: &book,
                    project: &project,
                    sheet_name: "Results",
                    input_name: "Data 1",
                };
                let opts = Options {
                    lang,
                    script_file: format!("{analysis}.py"),
                    data_file: format!("{analysis}.csv"),
                    decimal_comma: lang == Lang::Fr,
                };
                let out = export(&req, &opts).unwrap();
                assert!(out.script.contains("VARIANCE_COMPARISON_TSV"), "{analysis}");
                assert!(out.script.contains("add_check("), "{analysis}");
                assert!(out.data.contains("Control"), "{analysis}");
                verify_python_syntax(&out.script, analysis);
            }
        }
    }

    fn verify_python_syntax(script: &str, label: &str) {
        let Some(py) = ["python3", "python"].into_iter().find(|cmd| {
            std::process::Command::new(cmd)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        }) else {
            return;
        };
        let mut child = std::process::Command::new(py)
            .args(["-c", "import sys; compile(sys.stdin.read(), '<variance>', 'exec')"])
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn python");
        use std::io::Write;
        child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "Python syntax error for {label}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
