//! User preferences (persisted as JSON by the application).

use crate::format::PValueStyle;
use crate::graph::{ErrorKind, ScatterStyle};
use crate::info::InfoConstant;
use serde::{Deserialize, Serialize};

/// Length units used by rulers and dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Units {
    /// Centimeters.
    #[default]
    Centimeters,
    /// Inches.
    Inches,
}

/// Interpretation of ambiguous dates like 1-2-2030.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DateOrder {
    /// Day first (1 February).
    #[default]
    DayMonth,
    /// Month first (2 January).
    MonthDay,
}

/// Visual theme of the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Theme {
    /// Follow the system.
    System,
    /// Light.
    #[default]
    Light,
    /// Dark.
    Dark,
}

/// User interface language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    /// Follow the operating system's display language (French on French systems, English elsewhere).
    #[default]
    System,
    /// English interface.
    English,
    /// French interface.
    French,
}

/// Decimal separator used when copying or exporting text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DecimalSeparator {
    /// Follow the operating system's regional setting.
    #[default]
    System,
    /// Always use a decimal point (`.`).
    Point,
    /// Always use a decimal comma (`,`).
    Comma,
}

/// All preferences.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    // View
    /// Interface language.
    pub language: Language,
    /// Theme.
    pub theme: Theme,
    /// Units.
    pub units: Units,
    /// Date order.
    pub date_order: DateOrder,
    /// Table font size.
    pub table_font_size: f32,
    /// Show tooltips.
    pub tooltips: bool,
    /// Autocomplete titles.
    pub autocomplete: bool,
    /// Use a true minus sign (−) instead of a hyphen in graphs.
    pub true_minus: bool,
    /// Show the combined Data + Results folder in the navigator.
    pub combined_folder: bool,
    // File & printer
    /// Auto-save every N minutes (0 = never).
    pub autosave_minutes: u32,
    /// Auto-save when switching sheets.
    pub autosave_on_sheet_change: bool,
    /// Offer to recover unsaved work at startup.
    pub recover_unsaved: bool,
    /// Decimal separator used when copying or exporting text.
    pub decimal_separator: DecimalSeparator,
    // New graphs
    /// Default color scheme.
    pub color_scheme: String,
    /// Default font.
    pub font_family: String,
    /// Show the Inspector panel (right); elements are otherwise edited by double-clicking.
    pub show_inspector: bool,
    /// Graph type created by default for each table type ("Set as default").
    pub default_graphs: Vec<(crate::table::TableKind, crate::graph::GraphKind)>,
    /// Format of new data tables of each type ("Save as default").
    pub table_defaults: Vec<TableDefault>,
    /// Default plotting-area width (points).
    pub graph_width: f32,
    /// Default plotting-area height (points).
    pub graph_height: f32,
    /// Default error bars.
    pub error_kind: ErrorKind,
    /// Default scatter style.
    pub scatter_style: ScatterStyle,
    /// Default symbol size.
    pub symbol_size: f32,
    /// Default line width.
    pub line_width: f32,
    // Analysis
    /// Default P value style.
    pub p_style: PValueStyle,
    /// Default significant digits.
    pub digits: usize,
    // Info
    /// Create an info sheet with each new data table.
    pub auto_info_sheet: bool,
    /// Default constants of new info sheets.
    pub default_constants: Vec<InfoConstant>,
    // File locations
    /// Default folder for projects.
    pub project_folder: String,
    /// Default folder for exports.
    pub export_folder: String,
    // Services
    /// Extended diagnostic log.
    pub extended_log: bool,
    /// Recently opened files.
    pub recent_files: Vec<String>,
    /// Suppressed alerts (identifiers).
    pub suppressed_alerts: Vec<String>,
    /// Recently used analyses (identifiers, most recent first).
    pub recent_analyses: Vec<String>,
    /// Choices made the default for future analyses (analysis identifier, parameters).
    pub analysis_defaults: Vec<(String, crate::params::ParamSet)>,
    /// The guide is read in English (in French otherwise).
    pub guide_english: bool,
    /// Generate R verification scripts with French comments (English by default).
    pub r_script_french: bool,
    /// Generate Python verification scripts with French comments (English by default).
    pub python_script_french: bool,
    /// Default folder for scripts.
    pub script_folder: String,
    /// Default folder for templates and examples.
    pub template_folder: String,
}

/// Format of the new data tables of one type, chosen with "Save as default".
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TableDefault {
    /// Table type.
    pub kind: crate::table::TableKind,
    /// X values (XY tables) or times (survival tables).
    pub x_format: crate::table::XFormat,
    /// Y values.
    pub y_format: crate::table::YFormat,
    /// Replicates or subcolumns.
    pub replicates: usize,
    /// Unit of the times computed from dates.
    #[serde(default)]
    pub date_unit: crate::table::DateUnit,
}

impl TableDefault {
    /// Format of a table.
    pub fn of(t: &crate::table::DataTable) -> Self {
        Self {
            kind: t.kind,
            x_format: t.x_format,
            y_format: t.y_format,
            replicates: t.replicates,
            date_unit: t.date_unit,
        }
    }
}

impl Preferences {
    /// Format chosen as the default for the new tables of a type.
    pub fn table_default(&self, kind: crate::table::TableKind) -> Option<TableDefault> {
        self.table_defaults.iter().find(|d| d.kind == kind).copied()
    }

    /// Makes a format the default for the new tables of type `kind` (`None`: the format
    /// Variance proposes).
    pub fn set_table_default(
        &mut self,
        kind: crate::table::TableKind,
        format: Option<TableDefault>,
    ) {
        self.table_defaults.retain(|d| d.kind != kind);
        self.table_defaults.extend(format.filter(|f| f.kind == kind));
    }

    /// Graph type chosen as the default for a table type.
    pub fn default_graph(&self, table: crate::table::TableKind) -> Option<crate::graph::GraphKind> {
        self.default_graphs
            .iter()
            .find(|(t, g)| *t == table && crate::graph::GraphKind::for_table(table).contains(g))
            .map(|(_, g)| *g)
    }

    /// Makes `graph` the default graph type of `table`.
    pub fn set_default_graph(
        &mut self,
        table: crate::table::TableKind,
        graph: crate::graph::GraphKind,
    ) {
        self.default_graphs.retain(|(t, _)| *t != table);
        self.default_graphs.push((table, graph));
    }

    /// Whether the user interface should display French, given the OS display language.
    #[must_use]
    pub fn is_french(&self, system_french: bool) -> bool {
        match self.language {
            Language::System => system_french,
            Language::English => false,
            Language::French => true,
        }
    }

    /// Whether copying and exporting text should write decimal commas, given the OS setting.
    #[must_use]
    pub fn use_decimal_comma(&self, system_comma: bool) -> bool {
        match self.decimal_separator {
            DecimalSeparator::System => system_comma,
            DecimalSeparator::Point => false,
            DecimalSeparator::Comma => true,
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::System,
            theme: Theme::Light,
            units: Units::Centimeters,
            date_order: DateOrder::DayMonth,
            table_font_size: 13.0,
            tooltips: true,
            autocomplete: true,
            true_minus: true,
            combined_folder: false,
            autosave_minutes: 5,
            autosave_on_sheet_change: false,
            recover_unsaved: true,
            decimal_separator: DecimalSeparator::System,
            color_scheme: "Standard".into(),
            font_family: "Arial".into(),
            show_inspector: false,
            default_graphs: Vec::new(),
            table_defaults: Vec::new(),
            graph_width: 260.0,
            graph_height: 200.0,
            error_kind: ErrorKind::Sd,
            scatter_style: ScatterStyle::Standard,
            symbol_size: 6.0,
            line_width: 1.0,
            p_style: PValueStyle::Standard,
            digits: 4,
            auto_info_sheet: false,
            default_constants: crate::info::InfoSheet::default().constants,
            project_folder: String::new(),
            export_folder: String::new(),
            extended_log: false,
            recent_files: Vec::new(),
            suppressed_alerts: Vec::new(),
            recent_analyses: Vec::new(),
            analysis_defaults: Vec::new(),
            guide_english: false,
            r_script_french: false,
            python_script_french: false,
            script_folder: String::new(),
            template_folder: String::new(),
        }
    }
}

impl Preferences {
    /// Adds an analysis at the top of the recently used list (max 8 entries).
    pub fn add_recent_analysis(&mut self, id: &str) {
        self.recent_analyses.retain(|a| a != id);
        self.recent_analyses.insert(0, id.to_string());
        self.recent_analyses.truncate(8);
    }

    /// Adds a file at the top of the recent list (max 10 entries).
    pub fn add_recent(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_string());
        self.recent_files.truncate(10);
    }
}
