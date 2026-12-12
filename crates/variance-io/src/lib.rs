//! # variance-io
//!
//! File formats:
//!
//! * [`project`]: native project files (`.var`, a zip container holding JSON) and
//!   templates (`.vart`, same format with data cleared);
//! * [`import`]: delimited text (`.csv`, `.txt`, `.tsv`, `.dat`, `.prn`) and spreadsheets
//!   (`.xlsx`, `.xls`, `.xlsb`, `.ods`) into data tables, with filtering and placement
//!   options;
//! * [`xml`]: XML exchange format (tables, constants and notes); the reader also imports
//!   `.pzfx` exchange files written by other software (Variance does not write them);
//! * `prism`: read-only import of supported data tables and info sheets (notes and constants)
//!   from `.prism` archives, exposed through [`project::open`] and [`project::open_with_report`];
//! * [`export`]: data tables and results to CSV, tab-separated text, XML or HTML;
//! * [`office`]: Word (`.docx`) and PowerPoint (`.pptx`) documents.

pub mod export;
pub mod fs;
pub mod import;
pub mod office;
mod prism;
pub mod project;
pub mod xml;

use thiserror::Error;

/// I/O errors.
#[derive(Debug, Error)]
pub enum IoError {
    /// File system error.
    #[error("{0}")]
    Io(#[from] std::io::Error),
    /// Invalid or unsupported file content.
    #[error("invalid file: {0}")]
    Format(String),
    /// The file was written by a newer version.
    #[error("this file comes from a newer version of Variance ({0})")]
    TooNew(String),
}

impl From<zip::result::ZipError> for IoError {
    fn from(e: zip::result::ZipError) -> Self {
        IoError::Format(e.to_string())
    }
}

impl From<serde_json::Error> for IoError {
    fn from(e: serde_json::Error) -> Self {
        IoError::Format(e.to_string())
    }
}

/// Result alias.
pub type IoResult<T> = Result<T, IoError>;
