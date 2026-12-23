//! Which settings each kind of graph draws. The Format Graph dialog, the menus and the
//! Inspector offer only those, and a test of the renderer changes every setting on every kind
//! of graph to check this list against the drawings.

use super::{GraphKind, GraphSpec, Orientation};

/// A setting that only some graphs draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Setting {
    // --- Look of a data set ---
    /// Its color.
    Color,
    /// Symbols shown or hidden.
    HideSymbols,
    /// Shape of the symbols.
    SymbolShape,
    /// Size of the symbols.
    SymbolSize,
    /// Open or filled symbols, with the color and the thickness of their border.
    SymbolFill,
    /// Fill color of bars, boxes, violins and areas.
    Fill,
    /// Pattern of bars.
    Pattern,
    /// Border thickness of bars and boxes.
    Border,
    /// Error bars: shown or not, direction, style, thickness, color.
    ErrorBars,
    /// Error bars drawn as a band.
    ErrorBand,
    /// Connecting line shown or hidden, and its own color.
    Line,
    /// Thickness of the lines.
    LineWidth,
    /// Dash pattern of the lines.
    LineDash,
    /// Straight or stepped connecting line.
    LineShape,
    /// Connecting line starting at the origin, or broken around the symbols.
    LineEnds,
    /// Bars, spikes or drop lines from the points to a baseline.
    DropLines,
    /// Area filled below or above the line.
    AreaFill,
    /// Row labels next to the points.
    PointLabels,
    // --- Place of a data set ---
    /// The list of the plotted data sets: order, hidden ones, adding and removing.
    DataSets,
    /// Placement of one data set on its own: stacked or superimposed.
    Placement,
    /// Shift of all the points of a data set.
    Shift,
    /// Second Y axis.
    SecondYAxis,
    /// Entry of a data set in the legend: listed or not, and its text.
    LegendEntry,
    // --- Whole graph ---
    /// Center plotted: mean, median or geometric mean.
    Center,
    /// What the error bars show.
    ErrorKind,
    /// Length of the whiskers of boxes.
    Whiskers,
    /// How the points of a scatter plot are spread.
    ScatterStyle,
    /// Width of the bars and of the groups.
    BarWidth,
    /// Values shown over bars and boxes.
    ShowPoints,
    /// Horizontal or vertical bars.
    Orientation,
    /// Replicates of a same X side by side.
    Stagger,
    /// Line Y = X.
    IdentityLine,
    /// Reversed rows, and rows swapped with columns.
    Rows,
    /// Labels on bars.
    BarLabels,
    /// Significance brackets and compact letters.
    Comparisons,
    /// Curves fitted by analyses.
    FittedCurves,
    /// Legend, or color scale, shown or hidden.
    Legend,
    /// Position, border and order of the legend.
    LegendLayout,
}

impl GraphKind {
    /// XY graph: points placed by numbers on both axes.
    pub fn is_xy(self) -> bool {
        matches!(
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
        )
    }

    /// Column graph: one category per data set.
    pub fn is_column(self) -> bool {
        matches!(
            self,
            GraphKind::ColumnScatter
                | GraphKind::ColumnScatterBar
                | GraphKind::ColumnBar
                | GraphKind::ColumnBox
                | GraphKind::ColumnViolin
                | GraphKind::ColumnBeforeAfter
                | GraphKind::ColumnMeanError
                | GraphKind::ColumnFloatingBar
                | GraphKind::ColumnEstimation
                | GraphKind::ColumnLowHigh
                | GraphKind::ColumnBoxViolin
                | GraphKind::ColumnRaincloud
                | GraphKind::NestedSuperPlot
        )
    }

    /// Grouped graph: rows by data sets, on axes (the heat map of a grouped table has none).
    pub fn is_grouped(self) -> bool {
        self.supports_series_placement()
    }

    /// Heat map, of a grouped table or of variables.
    pub fn is_heat_map(self) -> bool {
        matches!(self, GraphKind::GroupedHeatmap | GraphKind::MvHeatmap)
    }

    /// Parts of a whole: pie, donut, stacked bar or dot matrix.
    pub fn is_parts(self) -> bool {
        matches!(
            self,
            GraphKind::Pie | GraphKind::Donut | GraphKind::PartsStacked | GraphKind::DotMatrix
        )
    }

    /// Grouped graph that spreads the values of each row as points.
    fn is_grouped_scatter(self) -> bool {
        matches!(
            self,
            GraphKind::GroupedScatter
                | GraphKind::GroupedScatterBars
                | GraphKind::GroupedSuperimposed
                | GraphKind::GroupedSeparatedScatter
        )
    }

    /// Bars drawn from zero, or floating between two values.
    fn has_bars(self) -> bool {
        matches!(
            self,
            GraphKind::XyBars
                | GraphKind::ColumnBar
                | GraphKind::ColumnScatterBar
                | GraphKind::ColumnFloatingBar
                | GraphKind::GroupedInterleaved
                | GraphKind::GroupedStacked
                | GraphKind::GroupedSeparated
                | GraphKind::GroupedScatterBars
        )
    }

    /// XY graph whose points can be connected.
    fn connects_xy(self) -> bool {
        self.is_xy()
            && !matches!(self, GraphKind::XyPoints | GraphKind::XyBars | GraphKind::XySpikes)
    }

    /// Grouped graph whose rows are connected by lines.
    fn connects_rows(self) -> bool {
        matches!(
            self,
            GraphKind::GroupedPointsLines
                | GraphKind::GroupedArea
                | GraphKind::GroupedReplicatesConnected
        )
    }

    /// Whether error bars without a color of their own are black: those drawn over the points
    /// or over the bars of the data set. The others have its color.
    pub fn has_black_error_bars(self) -> bool {
        self.is_grouped_scatter()
            || matches!(
                self,
                GraphKind::ColumnScatter
                    | GraphKind::NestedSuperPlot
                    | GraphKind::GroupedInterleaved
                    | GraphKind::GroupedSeparated
            )
    }

    /// Whether this kind of graph draws the setting `s`, whatever its other options. For a
    /// graph that exists, [`GraphSpec::uses`] knows them.
    #[expect(clippy::too_many_lines, reason = "a declarative table, one entry per setting")]
    pub fn draws(self, s: Setting) -> bool {
        use GraphKind as K;
        let low_high = matches!(self, K::ColumnLowHigh | K::GroupedLowHigh);
        let xy_means = self.is_xy() && !self.shows_replicates();
        match s {
            Setting::Color => {
                (self.is_column() && self != K::NestedSuperPlot)
                    || self.is_xy()
                    || self.is_grouped()
                    || self.is_survival()
                    || self == K::Forest
            }
            Setting::HideSymbols => (self.is_xy() && self != K::XyBars) || self.connects_rows(),
            Setting::SymbolShape | Setting::SymbolFill => {
                self.draws(Setting::HideSymbols)
                    || self.is_grouped_scatter()
                    || matches!(
                        self,
                        K::ColumnScatter
                            | K::ColumnScatterBar
                            | K::ColumnRaincloud
                            | K::ColumnBeforeAfter
                            | K::ColumnMeanError
                            | K::ColumnEstimation
                            | K::SurvivalPoints
                    )
            }
            Setting::SymbolSize => {
                self.draws(Setting::SymbolShape) || matches!(self, K::NestedSuperPlot | K::Forest)
            }
            Setting::Fill => {
                self.has_bars()
                    || matches!(
                        self,
                        K::XyArea
                            | K::ColumnBox
                            | K::ColumnViolin
                            | K::ColumnBoxViolin
                            | K::ColumnRaincloud
                            | K::GroupedBox
                            | K::GroupedViolin
                            | K::GroupedArea
                    )
            }
            Setting::Pattern => self.has_bars(),
            Setting::Border => {
                self.has_bars() || matches!(self, K::ColumnBox | K::ColumnRaincloud | K::GroupedBox)
            }
            Setting::ErrorBars => self.draws(Setting::ErrorKind) || self == K::SurvivalErrors,
            Setting::ErrorBand => xy_means,
            Setting::Line => self.connects_xy() || self.connects_rows(),
            Setting::LineWidth => self.draws(Setting::LineDash) || self == K::XySpikes || low_high,
            Setting::LineDash => {
                self.draws(Setting::Line) || matches!(self, K::Survival | K::SurvivalErrors)
            }
            Setting::LineShape => self.connects_xy(),
            Setting::LineEnds => self.connects_xy() && self != K::XyReplicatesConnected,
            Setting::DropLines
            | Setting::PointLabels
            | Setting::Shift
            | Setting::SecondYAxis
            | Setting::IdentityLine => self.is_xy(),
            Setting::AreaFill => self.is_xy() && self != K::XyArea,
            Setting::DataSets => {
                self.is_xy()
                    || self.is_column()
                    || self.is_grouped()
                    || self.is_survival()
                    || self == K::GroupedHeatmap
            }
            Setting::Placement => self.supports_series_placement() && self != K::GroupedStacked,
            Setting::LegendEntry => self.is_xy() || self.is_grouped() || self.is_survival(),
            Setting::Center => {
                (self.is_xy() && self != K::XyReplicatesConnected)
                    || (self.is_grouped()
                        && !matches!(
                            self,
                            K::GroupedReplicatesConnected | K::GroupedBox | K::GroupedViolin
                        ))
                    || matches!(
                        self,
                        K::ColumnScatter
                            | K::ColumnBar
                            | K::ColumnScatterBar
                            | K::ColumnMeanError
                            | K::ColumnFloatingBar
                            | K::ColumnLowHigh
                            | K::NestedSuperPlot
                    )
            }
            Setting::ErrorKind => {
                xy_means
                    || self.is_grouped_scatter()
                    || matches!(
                        self,
                        K::ColumnScatter
                            | K::ColumnBar
                            | K::ColumnScatterBar
                            | K::ColumnMeanError
                            | K::NestedSuperPlot
                            | K::GroupedInterleaved
                            | K::GroupedSeparated
                            | K::GroupedPointsLines
                    )
            }
            Setting::Whiskers => matches!(
                self,
                K::ColumnBox | K::ColumnBoxViolin | K::ColumnRaincloud | K::GroupedBox
            ),
            Setting::ScatterStyle => {
                self.is_grouped_scatter()
                    || matches!(
                        self,
                        K::ColumnScatter
                            | K::ColumnScatterBar
                            | K::ColumnRaincloud
                            | K::ColumnEstimation
                            | K::NestedSuperPlot
                    )
            }
            Setting::BarWidth => {
                self == K::XyBars
                    || (self.is_column() && self != K::ColumnBeforeAfter)
                    || (self.is_grouped() && !self.connects_rows())
            }
            Setting::ShowPoints => matches!(
                self,
                K::ColumnBar
                    | K::ColumnBox
                    | K::ColumnViolin
                    | K::GroupedInterleaved
                    | K::GroupedSeparated
            ),
            Setting::Orientation => matches!(
                self,
                K::ColumnBar
                    | K::ColumnScatterBar
                    | K::ColumnBox
                    | K::ColumnFloatingBar
                    | K::GroupedInterleaved
                    | K::GroupedStacked
                    | K::GroupedSeparated
                    | K::GroupedBox
            ),
            Setting::Stagger => self.is_xy() && self.shows_replicates(),
            Setting::Rows => self.is_grouped(),
            Setting::BarLabels => matches!(
                self,
                K::ColumnBar
                    | K::ColumnScatterBar
                    | K::GroupedInterleaved
                    | K::GroupedStacked
                    | K::GroupedSeparated
            ),
            Setting::Comparisons => self.is_column(),
            Setting::FittedCurves => self.is_xy() || self.is_survival(),
            Setting::Legend => self.draws(Setting::LegendLayout) || self.is_heat_map(),
            Setting::LegendLayout => {
                self.draws(Setting::LegendEntry)
                    || self.is_parts()
                    || matches!(self, K::NestedSuperPlot | K::Bubble)
            }
        }
    }
}

impl GraphSpec {
    /// Whether changing the setting `s` changes the drawing of this graph.
    pub fn uses(&self, s: Setting) -> bool {
        let values_shown = self.show_points && self.kind.draws(Setting::ShowPoints);
        match s {
            // The series of a graph with swapped rows and columns are the rows of the table.
            Setting::LegendEntry if self.transpose && self.kind.is_grouped() => false,
            // Only the line that joins the means of the replicates follows the center.
            Setting::Center if self.kind == GraphKind::XyReplicates => {
                self.datasets.iter().any(|d| d.format.line.show)
            }
            // The bubbles take the color of their variable when they have one, and the legend
            // lists their colors and their sizes.
            Setting::Color if self.kind == GraphKind::Bubble => self.bubble.color.is_none(),
            Setting::Legend if self.kind == GraphKind::Bubble => {
                self.bubble.color.is_some() || self.bubble.size.is_some()
            }
            Setting::LegendLayout if self.kind == GraphKind::Bubble => self.bubble.color.is_some(),
            // The values shown over bars and boxes; those of grouped bars are open black
            // symbols, lined up.
            Setting::SymbolShape | Setting::SymbolSize if values_shown => true,
            Setting::SymbolFill | Setting::ScatterStyle if values_shown => self.kind.is_column(),
            // Brackets and letters are drawn above vertical graphs.
            Setting::Comparisons => {
                let horizontal = self.orientation == Orientation::Horizontal
                    && self.kind.draws(Setting::Orientation);
                self.kind.draws(s) && !horizontal
            }
            _ => self.kind.draws(s),
        }
    }
}
