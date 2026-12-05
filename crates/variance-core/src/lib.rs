//! # variance-core
//!
//! The domain model of Variance. A [`Project`] is an ordered collection of [`Sheet`]s
//! grouped in five sections:
//!
//! | Section | Content |
//! |---|---|
//! | Data tables | [`DataTable`] — eight table types (XY, Column, Grouped, Contingency, Survival, Parts of whole, Multiple variables, Nested) |
//! | Info | [`InfoSheet`] — named constants and notes |
//! | Results | [`ResultsSheet`] — an analysis, its parameters and its [`ResultBook`] |
//! | Graphs | [`GraphSpec`] — what is plotted and how it is formatted |
//! | Layouts | [`LayoutSpec`] — pages arranging several graphs |
//!
//! Sheets reference each other by [`SheetId`] (analysis input, graph source, layout
//! items); connected sheets form a *family*. The crate has no knowledge of statistics or
//! rendering: it only stores and edits state, which keeps it small and fully serializable.

pub mod base64;
pub mod format;
pub mod graph;
pub mod ids;
pub mod info;
pub mod layout;
pub mod markup;
pub mod nan_serde;
pub mod params;
pub mod prefs;
pub mod project;
pub mod results;
pub mod sheet;
pub mod style;
pub mod table;
pub mod undo;

pub use graph::GraphSpec;
pub use ids::SheetId;
pub use info::InfoSheet;
pub use layout::LayoutSpec;
pub use params::{ParamSet, ParamValue};
pub use project::Project;
pub use results::{ResultBook, ResultsSheet};
pub use sheet::{Sheet, SheetContent, SheetKind};
pub use table::{Cell, CellValue, DataTable, TableKind};

/// Application name.
pub const APP_NAME: &str = "Variance";

/// Application version (from Cargo).
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Zenodo Concept DOI representing all versions of Variance (always resolves to the latest release).
pub const CONCEPT_DOI: &str = "10.5281/zenodo.24693963";

/// Permanent URL of Variance's Zenodo Concept DOI.
pub const CONCEPT_DOI_URL: &str = "https://doi.org/10.5281/zenodo.24693963";

/// Maximum number of data tables in a project.
pub const MAX_DATA_TABLES: usize = 100;

/// Maximum number of layouts in a project.
pub const MAX_LAYOUTS: usize = 100;

/// Errors raised by model operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CoreError {
    /// The referenced sheet does not exist.
    #[error("sheet {0} not found")]
    SheetNotFound(SheetId),
    /// The sheet exists but has another kind.
    #[error("sheet {0} is not a {1}")]
    WrongKind(SheetId, &'static str),
    /// A project limit was reached.
    #[error("{0}")]
    Limit(String),
    /// Invalid edit.
    #[error("{0}")]
    Invalid(String),
}

/// Convenience alias.
pub type CoreResult<T> = Result<T, CoreError>;
