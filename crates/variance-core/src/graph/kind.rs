//! The kinds of graph and what each one needs: its family, the table types it can show,
//! its axes and its default formats.

use crate::table::TableKind;
use serde::{Deserialize, Serialize};

/// Graph type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GraphKind {
    // --- XY ---
    /// Symbols only.
    XyPoints,
    /// Symbols connected by lines.
    XyPointsLines,
    /// Lines only.
    XyLines,
    /// Spikes from the X axis.
    XySpikes,
    /// Filled area under the line.
    XyArea,
    /// Bars at each X value.
    XyBars,
    /// Every replicate as a symbol (individual replicates).
    XyReplicates,
    /// Every replicate as a symbol, each replicate (subcolumn) connected across X (repeated
    /// measures).
    XyReplicatesConnected,
    /// Every replicate as a symbol, the means (or medians) connected.
    XyReplicatesMeans,
    /// Staircase line.
    XyStaircase,
    // --- Column ---
    /// Scatter dot plot (one dot per value) with mean/median line.
    ColumnScatter,
    /// Scatter dots on top of bars.
    ColumnScatterBar,
    /// Bars (center ± error).
    ColumnBar,
    /// Box and whiskers.
    ColumnBox,
    /// Violin plot.
    ColumnViolin,
    /// Before-after (paired) plot.
    ColumnBeforeAfter,
    /// Mean ± error with means connected.
    ColumnMeanError,
    /// Floating bars from min to max.
    ColumnFloatingBar,
    /// Estimation plot (two groups and the difference with its CI).
    ColumnEstimation,
    /// Low-high: a line from the lowest to the highest value, a mark at the center.
    ColumnLowHigh,
    /// Violin plot with a box and whiskers inside.
    ColumnBoxViolin,
    /// Raincloud plot: half-violin density, slender box plot, and jittered raw values.
    ColumnRaincloud,
    /// `SuperPlot` (Lord et al.): technical replicates colored by biological replicate behind
    /// biological-replicate means and their grand mean with error bars.
    NestedSuperPlot,
    // --- Grouped ---
    /// Interleaved (side by side) bars.
    GroupedInterleaved,
    /// Stacked bars.
    GroupedStacked,
    /// Separated bars (one block per data set).
    GroupedSeparated,
    /// Interleaved scatter dot plot.
    GroupedScatter,
    /// Symbols and lines, rows on the X axis.
    GroupedPointsLines,
    /// Interleaved box plots.
    GroupedBox,
    /// Heat map of the table.
    GroupedHeatmap,
    /// Interleaved scatter dot plot on bars.
    GroupedScatterBars,
    /// Scatter dot plot of every data set at the same place (superimposed).
    GroupedSuperimposed,
    /// Scatter dot plot of each data set in a block of its own (separated).
    GroupedSeparatedScatter,
    /// Interleaved low-high lines.
    GroupedLowHigh,
    /// Interleaved violin plots.
    GroupedViolin,
    /// Areas, rows on the X axis.
    GroupedArea,
    /// Repeated measures: each replicate (subcolumn) connected across the rows.
    GroupedReplicatesConnected,
    // --- Parts of whole ---
    /// Pie chart.
    Pie,
    /// Donut chart.
    Donut,
    /// Single stacked bar.
    PartsStacked,
    /// 10 × 10 dot matrix.
    DotMatrix,
    // --- Survival ---
    /// Kaplan-Meier staircase with censoring ticks.
    Survival,
    /// Kaplan-Meier survival as points at each event.
    SurvivalPoints,
    /// Kaplan-Meier staircase with standard error bars.
    SurvivalErrors,
    // --- Multiple variables ---
    /// Forest plot: one estimate with its confidence interval per row (odds or hazard
    /// ratios, effect sizes), with a reference line.
    Forest,
    /// Dendrogram of the hierarchical clustering of the rows of a multiple-variables table.
    Dendrogram,
    /// Bubble plot (X, Y, color, size variables).
    Bubble,
    /// Heat map of variables with optional dendrograms.
    MvHeatmap,
}

impl GraphKind {
    /// Display name.
    #[expect(
        clippy::match_same_arms,
        reason = "one arm per kind in gallery order; kinds of two families share a label"
    )]
    pub fn label(self) -> &'static str {
        match self {
            GraphKind::XyPoints => "Points only",
            GraphKind::XyPointsLines => "Points joined by a line",
            GraphKind::XyLines => "Line only",
            GraphKind::XySpikes => "Spikes",
            GraphKind::XyArea => "Area fill",
            GraphKind::XyBars => "XY bars",
            GraphKind::XyReplicates => "Individual replicates",
            GraphKind::XyReplicatesConnected => "Repeated measures, each replicate connected",
            GraphKind::XyReplicatesMeans => "Individual replicates, means or medians connected",
            GraphKind::XyStaircase => "Staircase",
            GraphKind::ColumnLowHigh => "High-low",
            GraphKind::ColumnBoxViolin => "Box and violin",
            GraphKind::ColumnRaincloud => "Raincloud plot",
            GraphKind::NestedSuperPlot => "SuperPlot",
            GraphKind::GroupedScatterBars => "Side-by-side points and bars",
            GraphKind::GroupedSuperimposed => "Overlaid points",
            GraphKind::GroupedSeparatedScatter => "Points in separate blocks",
            GraphKind::GroupedLowHigh => "Side-by-side high-low",
            GraphKind::GroupedViolin => "Side-by-side violin plots",
            GraphKind::GroupedArea => "Area",
            GraphKind::GroupedReplicatesConnected => "Repeated measures, each replicate connected",
            GraphKind::SurvivalPoints => "Survival as points",
            GraphKind::SurvivalErrors => "Survival staircase with error bars",
            GraphKind::ColumnScatter => "Dot plot",
            GraphKind::ColumnScatterBar => "Dot plot with bar",
            GraphKind::ColumnBar => "Bar graph",
            GraphKind::ColumnBox => "Box and whiskers",
            GraphKind::ColumnViolin => "Violin plot",
            GraphKind::ColumnBeforeAfter => "Before-after",
            GraphKind::ColumnMeanError => "Mean with error, connected",
            GraphKind::ColumnFloatingBar => "Range bars (min-max)",
            GraphKind::ColumnEstimation => "Estimation plot",
            GraphKind::GroupedInterleaved => "Side-by-side bars",
            GraphKind::GroupedStacked => "Stacked bars",
            GraphKind::GroupedSeparated => "Bars in separate blocks",
            GraphKind::GroupedScatter => "Side-by-side points",
            GraphKind::GroupedPointsLines => "Points joined by lines",
            GraphKind::GroupedBox => "Side-by-side box plots",
            GraphKind::GroupedHeatmap => "Heat map",
            GraphKind::Pie => "Pie chart",
            GraphKind::Donut => "Donut chart",
            GraphKind::PartsStacked => "Stacked bar",
            GraphKind::DotMatrix => "Dot matrix (10×10)",
            GraphKind::Survival => "Survival curve (staircase)",
            GraphKind::Bubble => "Bubble plot",
            GraphKind::Forest => "Forest plot",
            GraphKind::Dendrogram => "Dendrogram",
            GraphKind::MvHeatmap => "Heat map of variables",
        }
    }

    /// Graph types available for a table type (first = default).
    pub fn for_table(kind: TableKind) -> &'static [GraphKind] {
        use GraphKind::{
            Bubble, ColumnBar, ColumnBeforeAfter, ColumnBox, ColumnBoxViolin, ColumnEstimation,
            ColumnFloatingBar, ColumnLowHigh, ColumnMeanError, ColumnRaincloud, ColumnScatter,
            ColumnScatterBar, ColumnViolin, Dendrogram, Donut, DotMatrix, Forest, GroupedArea,
            GroupedBox, GroupedHeatmap, GroupedInterleaved, GroupedLowHigh, GroupedPointsLines,
            GroupedReplicatesConnected, GroupedScatter, GroupedScatterBars, GroupedSeparated,
            GroupedSeparatedScatter, GroupedStacked, GroupedSuperimposed, GroupedViolin, MvHeatmap,
            NestedSuperPlot, PartsStacked, Pie, Survival, SurvivalErrors, SurvivalPoints, XyArea,
            XyBars, XyLines, XyPoints, XyPointsLines, XyReplicates, XyReplicatesConnected,
            XyReplicatesMeans, XySpikes, XyStaircase,
        };
        match kind {
            TableKind::XY => &[
                XyPointsLines,
                XyPoints,
                XyReplicates,
                XyReplicatesConnected,
                XyReplicatesMeans,
                XyLines,
                XySpikes,
                XyBars,
                XyArea,
                XyStaircase,
            ],
            TableKind::Column => &[
                ColumnScatter,
                ColumnBar,
                ColumnScatterBar,
                ColumnBox,
                ColumnViolin,
                ColumnBoxViolin,
                ColumnRaincloud,
                ColumnBeforeAfter,
                ColumnMeanError,
                ColumnFloatingBar,
                ColumnLowHigh,
                ColumnEstimation,
            ],
            TableKind::Nested => &[
                NestedSuperPlot,
                ColumnScatter,
                ColumnBar,
                ColumnScatterBar,
                ColumnBox,
                ColumnViolin,
                ColumnBoxViolin,
                ColumnRaincloud,
                ColumnBeforeAfter,
                ColumnMeanError,
                ColumnFloatingBar,
                ColumnLowHigh,
                ColumnEstimation,
            ],
            TableKind::Grouped => &[
                GroupedInterleaved,
                GroupedStacked,
                GroupedSeparated,
                GroupedScatter,
                GroupedScatterBars,
                GroupedSuperimposed,
                GroupedSeparatedScatter,
                GroupedPointsLines,
                GroupedLowHigh,
                GroupedArea,
                GroupedReplicatesConnected,
                GroupedBox,
                GroupedViolin,
                GroupedHeatmap,
                Forest,
            ],
            TableKind::Contingency => {
                &[GroupedInterleaved, GroupedStacked, GroupedSeparated, GroupedHeatmap]
            }
            TableKind::Survival => &[Survival, SurvivalPoints, SurvivalErrors],
            TableKind::PartsOfWhole => &[Pie, Donut, PartsStacked, DotMatrix],
            TableKind::MultipleVariables => &[Bubble, MvHeatmap, Dendrogram],
        }
    }

    /// Families of graph types that can show a table of type `table`, named by the table
    /// type whose graph types they are: the table's own family first, then the families that
    /// read its data another way (an XY table as columns or groups, a contingency table as
    /// parts of a whole…).
    pub fn families(table: TableKind) -> &'static [TableKind] {
        use TableKind::{
            Column, Contingency, Grouped, MultipleVariables, Nested, PartsOfWhole, Survival, XY,
        };
        match table {
            XY => &[XY, Column, Grouped],
            Column => &[Column, Grouped, PartsOfWhole],
            Grouped => &[Grouped, Column],
            Contingency => &[Contingency, PartsOfWhole],
            Survival => &[Survival],
            PartsOfWhole => &[PartsOfWhole, Column],
            MultipleVariables => &[MultipleVariables, Column],
            Nested => &[Nested, Grouped],
        }
    }

    /// Every family of graph types, in the order of the Graph family lists: any table can be
    /// shown by any of them (rows as X when the table has no X, values as parts…), its own
    /// family and the [`GraphKind::families`] reading it best come first in that order.
    pub fn all_families() -> &'static [TableKind] {
        &TableKind::ALL
    }

    /// Family of a graph type for a table: the first of the families of the table that has
    /// it, else the first family that has it.
    pub fn family_of(self, table: TableKind) -> TableKind {
        GraphKind::families(table)
            .iter()
            .chain(GraphKind::all_families())
            .copied()
            .find(|f| GraphKind::for_table(*f).contains(&self))
            .unwrap_or(table)
    }

    /// Whether a table of type `table` can be shown by this graph type.
    pub fn accepts(self, table: TableKind) -> bool {
        GraphKind::families(table).iter().any(|f| GraphKind::for_table(*f).contains(&self))
    }

    /// Whether the graph has category (non numeric) X positions.
    pub fn is_categorical(self) -> bool {
        !matches!(
            self,
            GraphKind::XyPoints
                | GraphKind::XyPointsLines
                | GraphKind::XyLines
                | GraphKind::XySpikes
                | GraphKind::XyArea
                | GraphKind::XyBars
                | GraphKind::XyReplicates
                | GraphKind::XyReplicatesConnected
                | GraphKind::XyReplicatesMeans
                | GraphKind::XyStaircase
                | GraphKind::Survival
                | GraphKind::SurvivalPoints
                | GraphKind::SurvivalErrors
                | GraphKind::Bubble
        )
    }

    /// Survival curve (staircase, points or with error bars).
    pub fn is_survival(self) -> bool {
        matches!(self, GraphKind::Survival | GraphKind::SurvivalPoints | GraphKind::SurvivalErrors)
    }

    /// Grouped graph kind that supports per-series stacking or superimposition overrides.
    pub fn supports_series_placement(self) -> bool {
        matches!(
            self,
            GraphKind::GroupedInterleaved
                | GraphKind::GroupedStacked
                | GraphKind::GroupedSeparated
                | GraphKind::GroupedScatter
                | GraphKind::GroupedScatterBars
                | GraphKind::GroupedSuperimposed
                | GraphKind::GroupedSeparatedScatter
                | GraphKind::GroupedPointsLines
                | GraphKind::GroupedBox
                | GraphKind::GroupedViolin
                | GraphKind::GroupedArea
                | GraphKind::GroupedLowHigh
                | GraphKind::GroupedReplicatesConnected
        )
    }

    /// Graph that shows every replicate value of the table instead of a summary.
    pub fn shows_replicates(self) -> bool {
        matches!(
            self,
            GraphKind::XyReplicates
                | GraphKind::XyReplicatesConnected
                | GraphKind::XyReplicatesMeans
                | GraphKind::GroupedReplicatesConnected
        )
    }

    /// Whether the graph has axes at all.
    pub fn has_axes(self) -> bool {
        !matches!(
            self,
            GraphKind::Pie
                | GraphKind::Donut
                | GraphKind::PartsStacked
                | GraphKind::DotMatrix
                | GraphKind::GroupedHeatmap
                | GraphKind::MvHeatmap
                | GraphKind::Dendrogram
        )
    }
}
