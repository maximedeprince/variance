//! Exporting graphs, tables, info sheets and R verification scripts.

use super::{EngineResult, Session, other};
use std::path::{Path, PathBuf};
use variance_core::{Sheet, SheetContent, SheetId};
use variance_io::export::{ExcludedAs, ResultsExport, TableExport};
use variance_render::{ExportFormat, ExportSettings};

/// Output format for exporting a data table or results sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableExportFormat {
    /// Comma-separated values (`.csv`; uses semicolon when `decimal_comma` is enabled).
    #[default]
    Csv,
    /// Semicolon-separated values (`.csv`).
    SemicolonCsv,
    /// Tab-delimited text (`.txt`).
    Tsv,
    /// Structured XML (`.xml`).
    Xml,
    /// Standalone HTML table (`.html`).
    Html,
}

impl TableExportFormat {
    /// All supported table export formats.
    pub const ALL: [TableExportFormat; 5] = [
        TableExportFormat::Csv,
        TableExportFormat::SemicolonCsv,
        TableExportFormat::Tsv,
        TableExportFormat::Xml,
        TableExportFormat::Html,
    ];

    /// Human-readable label shown in dialogs.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            TableExportFormat::Csv => "CSV (comma-delimited)",
            TableExportFormat::SemicolonCsv => "CSV (semicolon-delimited)",
            TableExportFormat::Tsv => "Tab-delimited text (.txt)",
            TableExportFormat::Xml => "XML (.xml)",
            TableExportFormat::Html => "HTML (.html)",
        }
    }

    /// Default file extension for this format.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            TableExportFormat::Csv | TableExportFormat::SemicolonCsv => "csv",
            TableExportFormat::Tsv => "txt",
            TableExportFormat::Xml => "xml",
            TableExportFormat::Html => "html",
        }
    }

    /// Whether this format uses a character delimiter and line-ending controls.
    #[must_use]
    pub fn is_delimited(self) -> bool {
        matches!(
            self,
            TableExportFormat::Csv | TableExportFormat::SemicolonCsv | TableExportFormat::Tsv
        )
    }

    /// Field delimiter for delimited formats.
    #[must_use]
    pub fn delimiter(self) -> char {
        match self {
            TableExportFormat::Csv => ',',
            TableExportFormat::SemicolonCsv => ';',
            _ => '\t',
        }
    }
}

/// Complete options for exporting a data table or results sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableExportOptions {
    /// Target file format.
    pub format: TableExportFormat,
    /// Write decimal numbers with a comma instead of a point.
    pub decimal_comma: bool,
    /// Write column titles on the first row (data tables).
    pub titles: bool,
    /// Include the row-title column (data tables).
    pub row_titles: bool,
    /// Representation of excluded data values.
    pub excluded: ExcludedAs,
    /// Use Windows CRLF line endings instead of LF.
    pub crlf: bool,
    /// Export only one results tab (`Some(index)`) or every tab (`None`).
    pub selected_tab: Option<usize>,
    /// Append analysis output tables when exporting results as text.
    pub include_outputs: bool,
}

impl TableExportOptions {
    /// Default CSV options using `decimal_comma`.
    #[must_use]
    pub fn with_decimal_comma(decimal_comma: bool) -> Self {
        Self {
            format: TableExportFormat::Csv,
            decimal_comma,
            titles: true,
            row_titles: true,
            excluded: ExcludedAs::NumberAsterisk,
            crlf: cfg!(windows),
            selected_tab: None,
            include_outputs: true,
        }
    }
}

impl Session {
    /// Exports an info sheet: PDF (formatted page), Word document, or text with `<Info>`
    /// and `<Notes>` sections that "Import Text…" reads back.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `id` is not a notes sheet, or
    /// [`super::EngineError::Io`] if writing the output file fails.
    pub fn export_info(&self, id: SheetId, path: &Path) -> EngineResult<()> {
        let info = self
            .project
            .sheet(id)
            .and_then(Sheet::as_info)
            .ok_or_else(|| other("not a notes sheet"))?;
        let ext =
            path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let bytes = match ext.as_str() {
            "pdf" => self.document_pdf(&[id]),
            "docx" => variance_io::office::docx(&self.office_items(&[id])?)?,
            _ => variance_io::import::info_text(info).into_bytes(),
        };
        variance_io::fs::write(path, bytes)?;
        Ok(())
    }

    /// Exports a graph or layout to a file.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet produces nothing to export,
    /// [`super::EngineError::Export`] if rendering fails, or [`super::EngineError::Io`] if
    /// writing fails.
    pub fn export_sheet(
        &self,
        id: SheetId,
        path: &Path,
        format: ExportFormat,
        settings: ExportSettings,
    ) -> EngineResult<()> {
        let dl = if let Some(dl) = self.render(id) {
            dl
        } else {
            // Data tables, results and info sheets: their printed pages (all of them
            // in a PDF, the first one in an image).
            let pages = variance_render::print::sheet_pages(&self.project, id, self.render_options);
            if format == ExportFormat::Pdf {
                let pdf = variance_render::pdf::to_pdf_pages(&pages.iter().collect::<Vec<_>>());
                variance_io::fs::write(path, pdf)?;
                return Ok(());
            }
            pages.into_iter().next().ok_or_else(|| other("nothing to export"))?
        };
        let bytes = variance_render::export(&dl, format, settings)?;
        variance_io::fs::write(path, bytes)?;
        Ok(())
    }

    /// Exports a data table or a results sheet as delimited text (CSV/TXT), XML, or HTML,
    /// inferring the format from `path`'s extension and the user's decimal separator preference.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if `id` does not exist, [`super::EngineError::Other`]
    /// if the sheet cannot be exported or has no results (or `.pzfx`/`.prism` was requested), or
    /// [`super::EngineError::Io`] if writing fails.
    pub fn export_table(&self, id: SheetId, path: &Path) -> EngineResult<()> {
        let ext =
            path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if ext == "pzfx" {
            return Err(other(
                "Variance reads .pzfx files but does not write them: export as .xml",
            ));
        }
        if ext == "prism" || ext == "prismt" {
            return Err(other(
                "Variance reads .prism files but does not write them: export as .xml or .csv",
            ));
        }
        let format = match ext.as_str() {
            "xml" => TableExportFormat::Xml,
            "html" | "htm" => TableExportFormat::Html,
            "csv" => TableExportFormat::Csv,
            _ => TableExportFormat::Tsv,
        };
        let opts = TableExportOptions {
            format,
            crlf: false,
            ..TableExportOptions::with_decimal_comma(self.decimal_comma())
        };
        self.export_table_with(id, path, &opts)
    }

    /// Formats a data table or results sheet into text according to `opts` (used both for
    /// writing files and rendering live export previews).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if `id` does not exist, or
    /// [`super::EngineError::Other`] if the sheet is not a table/results sheet or has no results.
    pub fn export_table_text(
        &self,
        id: SheetId,
        opts: &TableExportOptions,
    ) -> EngineResult<String> {
        let sheet = self.project.get(id)?;
        let content = match (&sheet.content, opts.format) {
            (SheetContent::Data(_), TableExportFormat::Xml) => {
                variance_io::xml::export_xml(&self.project, Some(&[id]))
            }
            (SheetContent::Data(t), TableExportFormat::Html) => {
                variance_io::export::table_to_html(&sheet.name, t, opts.decimal_comma)
            }
            (SheetContent::Data(t), fmt) => variance_io::export::table_to_text(
                t,
                TableExport {
                    delimiter: fmt.delimiter(),
                    decimal_comma: opts.decimal_comma,
                    titles: opts.titles,
                    row_titles: opts.row_titles,
                    excluded: opts.excluded,
                    crlf: opts.crlf,
                },
            ),
            (SheetContent::Results(r), TableExportFormat::Html) => {
                variance_io::export::results_to_html(
                    &sheet.name,
                    r.book.as_ref().ok_or_else(|| other("no results"))?,
                )
            }
            (SheetContent::Results(r), TableExportFormat::Xml) => {
                variance_io::export::results_to_xml(
                    &sheet.name,
                    r.book.as_ref().ok_or_else(|| other("no results"))?,
                )
            }
            (SheetContent::Results(r), fmt) => variance_io::export::results_to_text_opts(
                r.book.as_ref().ok_or_else(|| other("no results"))?,
                ResultsExport {
                    delimiter: fmt.delimiter(),
                    decimal_comma: opts.decimal_comma,
                    selected_tab: opts.selected_tab,
                    include_outputs: opts.include_outputs,
                    crlf: opts.crlf,
                },
            ),
            _ => return Err(other("this sheet cannot be exported as a table")),
        };
        Ok(content)
    }

    /// Exports a data table or results sheet to `path` using explicit [`TableExportOptions`].
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if formatting fails or writing `path` fails.
    pub fn export_table_with(
        &self,
        id: SheetId,
        path: &Path,
        opts: &TableExportOptions,
    ) -> EngineResult<()> {
        let content = self.export_table_text(id, opts)?;
        variance_io::fs::write(path, content)?;
        Ok(())
    }

    /// Whether copying and exporting text should use a decimal comma, combining the user
    /// preference with the operating system's regional format when set to `System`.
    #[must_use]
    pub fn decimal_comma(&self) -> bool {
        self.prefs.use_decimal_comma(crate::system::decimal_comma())
    }

    /// Builds the files of the export for R of a results sheet (see [`Session::export_r`]),
    /// or explains why the export does not cover it.
    fn r_export(&self, id: SheetId, script_file: &str) -> EngineResult<variance_rexport::Export> {
        let sheet = self.project.get(id)?;
        let SheetContent::Results(r) = &sheet.content else {
            return Err(other("Only a results sheet can be checked in R."));
        };
        if r.frozen {
            return Err(other(
                "These results are locked: they may no longer match the data. Unlock the sheet \
                 to check its results in R.",
            ));
        }
        let book = r.book.as_ref().ok_or_else(|| {
            other("There are no results to check: the analysis could not be computed.")
        })?;
        let table = self
            .project
            .table(r.input, r.input_output)
            .ok_or_else(|| other("The data analysed by this sheet no longer exist."))?;
        let input_name = self.project.sheet(r.input).map_or_else(String::new, |s| s.name.clone());
        let opts = variance_rexport::Options {
            lang: if self.prefs.r_script_french {
                variance_rexport::Lang::Fr
            } else {
                variance_rexport::Lang::En
            },
            script_file: script_file.to_string(),
            data_file: variance_rexport::data_file_name(script_file),
            decimal_comma: self.decimal_comma(),
        };
        let req = variance_rexport::Request {
            analysis: &r.analysis,
            table,
            datasets: &r.datasets,
            params: &r.params,
            book,
            project: &self.project,
            sheet_name: &sheet.name,
            input_name: &input_name,
        };
        variance_rexport::export(&req, &opts).map_err(|e| other(e.to_string()))
    }

    /// Whether a results sheet can be checked in R (the message says why not).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] describing why `id` cannot be exported to R.
    pub fn r_export_check(&self, id: SheetId) -> EngineResult<()> {
        self.r_export(id, "results.R").map(|_| ())
    }

    /// Generates the in-memory R verification script and companion CSV for results sheet `id`.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if `id` is not a results sheet, is locked, failed to
    /// compute, or is not covered by R export.
    pub fn prepare_r_export(
        &self,
        id: SheetId,
        script_file: &str,
    ) -> EngineResult<variance_rexport::Export> {
        self.r_export(id, script_file)
    }

    /// Exports a results sheet for R: a commented R script that redoes the analysis with the
    /// same options and compares its results with Variance's (at `path`), and the data
    /// analysed, as a CSV file next to it (same name, `.csv`). The comments use the R script
    /// language preference. Returns the path of the data file.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `path` has no file name or the analysis is not
    /// covered by R export, or [`super::EngineError::Io`] if writing the script or CSV fails.
    pub fn export_r(&self, id: SheetId, path: &Path) -> EngineResult<PathBuf> {
        let script_file = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .ok_or_else(|| other("Choose a file name for the R script."))?;
        let files = self.r_export(id, &script_file)?;
        let data_path = path.with_file_name(variance_rexport::data_file_name(&script_file));
        variance_io::fs::write(path, files.script)?;
        variance_io::fs::write(&data_path, files.data)?;
        Ok(data_path)
    }

    /// Writes the R verification script and companion CSV for results sheet `id` into a fresh
    /// temporary folder, returning `(script_path, data_path)`.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if the sheet cannot be exported or if creating/writing
    /// the temporary files fails.
    pub fn export_r_to_temp(&self, id: SheetId) -> EngineResult<(PathBuf, PathBuf)> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let stem = self
            .project
            .sheet(id)
            .map_or_else(|| "results".to_string(), |s| crate::safe_file_name(&s.name));
        let script_file = format!("{stem}.R");
        let files = self.r_export(id, &script_file)?;
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = crate::system::temp_folder("variance-check-in-r")?.join(format!(
            "{}-{}-{seq}",
            std::process::id(),
            id.0
        ));
        std::fs::create_dir_all(&dir)?;
        let script_path = dir.join(&script_file);
        let data_path = dir.join(variance_rexport::data_file_name(&script_file));
        variance_io::fs::write(&script_path, files.script)?;
        variance_io::fs::write(&data_path, files.data)?;
        Ok((script_path, data_path))
    }

    /// Builds the Python verification script and companion CSV for results sheet `id`.
    fn python_export(
        &self,
        id: SheetId,
        script_file: &str,
    ) -> EngineResult<variance_pyexport::Export> {
        let sheet = self.project.get(id)?;
        let SheetContent::Results(r) = &sheet.content else {
            return Err(other("Only a results sheet can be checked in Python."));
        };
        if r.frozen {
            return Err(other(
                "These results are locked: they may no longer match the data. Unlock the sheet \
                 to check its results in Python.",
            ));
        }
        let book = r.book.as_ref().ok_or_else(|| {
            other("There are no results to check: the analysis could not be computed.")
        })?;
        let table = self
            .project
            .table(r.input, r.input_output)
            .ok_or_else(|| other("The data analysed by this sheet no longer exist."))?;
        let input_name = self.project.sheet(r.input).map_or_else(String::new, |s| s.name.clone());
        let opts = variance_pyexport::Options {
            lang: if self.prefs.python_script_french {
                variance_pyexport::Lang::Fr
            } else {
                variance_pyexport::Lang::En
            },
            script_file: script_file.to_string(),
            data_file: variance_pyexport::data_file_name(script_file),
            decimal_comma: self.decimal_comma(),
        };
        let req = variance_pyexport::Request {
            analysis: &r.analysis,
            table,
            datasets: &r.datasets,
            params: &r.params,
            book,
            project: &self.project,
            sheet_name: &sheet.name,
            input_name: &input_name,
        };
        variance_pyexport::export(&req, &opts).map_err(|e| other(e.to_string()))
    }

    /// Generates the in-memory Python verification script and companion CSV for results sheet `id`.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if `id` is not a results sheet, is locked, failed to
    /// compute, or is not covered by Python export.
    pub fn prepare_python_export(
        &self,
        id: SheetId,
        script_file: &str,
    ) -> EngineResult<variance_pyexport::Export> {
        self.python_export(id, script_file)
    }

    /// Saves the Python verification script at `path` and its companion `.csv` file next to it,
    /// returning the companion data path.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if the sheet cannot be exported or writing fails.
    pub fn export_python(&self, id: SheetId, path: &Path) -> EngineResult<PathBuf> {
        let script_file = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .ok_or_else(|| other("Choose a file name for the Python script."))?;
        let files = self.python_export(id, &script_file)?;
        let data_path = path.with_file_name(variance_pyexport::data_file_name(&script_file));
        variance_io::fs::write(path, files.script)?;
        variance_io::fs::write(&data_path, files.data)?;
        Ok(data_path)
    }

    /// Writes the Python verification script and companion CSV into a fresh temporary folder,
    /// returning `(script_path, data_path)`.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError`] if exporting or writing the temporary files fails.
    pub fn export_python_to_temp(&self, id: SheetId) -> EngineResult<(PathBuf, PathBuf)> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let stem = self
            .project
            .sheet(id)
            .map_or_else(|| "results".to_string(), |s| crate::safe_file_name(&s.name));
        let script_file = format!("{stem}.py");
        let files = self.python_export(id, &script_file)?;
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = crate::system::temp_folder("variance-check-in-python")?.join(format!(
            "{}-{}-{seq}",
            std::process::id(),
            id.0
        ));
        std::fs::create_dir_all(&dir)?;
        let script_path = dir.join(&script_file);
        let data_path = dir.join(variance_pyexport::data_file_name(&script_file));
        variance_io::fs::write(&script_path, files.script)?;
        variance_io::fs::write(&data_path, files.data)?;
        Ok((script_path, data_path))
    }
}
