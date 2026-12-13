//! # variance-engine
//!
//! The application layer shared by the desktop application and the command-line tool.
//! A [`Session`] owns a project and offers every user-level operation (create tables,
//! run analyses, format graphs, import, export, run scripts…), each recorded for
//! undo/redo and followed by the recalculation of dependent analyses.

mod ops;
pub mod project_files;
pub mod samples;
mod script_host;
mod session;
pub mod system;

pub use ops::{OfficeImageFormat, OfficeKind, OfficeOptions, safe_file_name};
pub use script_host::run_script;
pub use session::{
    BatchGraphItem, EngineError, EngineResult, GraphRecommendation, NewTable, ScriptTrigger,
    Session, TableExportFormat, TableExportOptions, recommend_graph, recommend_graph_for_kind,
};

/// Re-exports for convenience.
pub use variance_analysis as analysis;
pub use variance_core as core;
pub use variance_io as io;
pub use variance_render as render;
pub use variance_stats as stats;
