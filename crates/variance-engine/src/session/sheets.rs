//! Sheet lifecycle: creation, deletion, renaming, duplication, reordering and repeating
//! analyses and graphs from an example table.

use super::{EngineResult, NewTable, Session, other};
use variance_analysis::find as find_analysis;
use variance_core::graph::{FormatParts, GraphKind, GraphSpec};
use variance_core::info::InfoSheet;
use variance_core::layout::LayoutSpec;
use variance_core::prefs::Preferences;
use variance_core::table::{CellValue, DataTable, TableKind, VariableType, YFormat};
use variance_core::{Project, Sheet, SheetContent, SheetId, SheetKind};

/// Suggested graph type for a data table, with structural hints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRecommendation {
    /// Suggested graph type (always valid for the evaluated [`TableKind`]).
    pub kind: GraphKind,
    /// Whether the table contains at least one plottable Y value.
    pub has_data: bool,
    /// Suggested table-type conversion before graphing (for example an `XY` table whose X
    /// column is completely empty).
    pub suggested_table_kind: Option<TableKind>,
    /// Concise explanation of why `kind` was suggested.
    pub reason: &'static str,
}

/// One graph to create in [`Session::new_graphs`], optionally converting its table type first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchGraphItem {
    /// Source data table.
    pub table: SheetId,
    /// Graph type to create.
    pub kind: GraphKind,
    /// Optional table-type conversion to apply before creating the graph.
    pub convert_table_to: Option<TableKind>,
}

/// Recommends a graph type for `table` in its current [`TableKind`].
#[must_use]
pub fn recommend_graph(table: &DataTable, prefs: &Preferences) -> GraphRecommendation {
    recommend_graph_for_kind(table, table.kind, prefs)
}

/// Recommends a graph type for `table` assuming it will be plotted as `effective_kind`.
#[must_use]
pub fn recommend_graph_for_kind(
    table: &DataTable,
    effective_kind: TableKind,
    prefs: &Preferences,
) -> GraphRecommendation {
    let has_data = table_has_plottable_data(table, effective_kind);
    let xy_missing_x = table.kind == TableKind::XY
        && has_data
        && (0..table.n_rows).all(|r| table.x_value(r).is_none());
    let suggested_table_kind = xy_missing_x.then_some(TableKind::Grouped);

    if let Some(kind) = prefs.default_graph(effective_kind) {
        return GraphRecommendation {
            kind,
            has_data,
            suggested_table_kind,
            reason: "Your default graph type for this table",
        };
    }

    let (kind, reason) = suggest_kind_from_data(table, effective_kind);
    GraphRecommendation { kind, has_data, suggested_table_kind, reason }
}

/// Whether `table` holds at least one plottable Y value for `effective_kind`.
fn table_has_plottable_data(table: &DataTable, effective_kind: TableKind) -> bool {
    if effective_kind == TableKind::MultipleVariables {
        table
            .datasets
            .iter()
            .any(|ds| ds.subcolumns.iter().any(|sc| sc.iter().any(|c| c.value != CellValue::Empty)))
    } else {
        table
            .datasets
            .iter()
            .any(|ds| ds.subcolumns.iter().any(|sc| sc.iter().any(|c| c.num().is_some())))
    }
}

/// Picks a data-driven default [`GraphKind`] (always in [`GraphKind::for_table`]).
fn suggest_kind_from_data(
    table: &DataTable,
    effective_kind: TableKind,
) -> (GraphKind, &'static str) {
    match effective_kind {
        TableKind::XY => suggest_xy_graph(table),
        TableKind::Column => suggest_column_graph(table),
        TableKind::Nested => {
            (GraphKind::NestedSuperPlot, "SuperPlot (replicate means over individual values)")
        }
        TableKind::Grouped => suggest_grouped_graph(table),
        TableKind::Contingency => (GraphKind::GroupedInterleaved, "Side-by-side count bars"),
        TableKind::Survival => (GraphKind::Survival, "Kaplan-Meier survival curve"),
        TableKind::PartsOfWhole => {
            if table.used_rows() > 6 {
                (GraphKind::PartsStacked, "Stacked bar for many categories")
            } else {
                (GraphKind::Pie, "Proportions as a pie chart")
            }
        }
        TableKind::MultipleVariables => {
            let numeric_cols = table
                .datasets
                .iter()
                .filter(|ds| {
                    !matches!(ds.var_type, VariableType::Label | VariableType::Categorical)
                        && ds.subcolumns.iter().any(|sc| sc.iter().any(|c| c.num().is_some()))
                })
                .count();
            if numeric_cols >= 4 {
                (GraphKind::MvHeatmap, "Heat map across multiple variables")
            } else {
                (GraphKind::Bubble, "Bubble plot of variables")
            }
        }
    }
}

/// Suggests an XY graph type from replicate structure and X monotonicity.
fn suggest_xy_graph(table: &DataTable) -> (GraphKind, &'static str) {
    if table.y_format != YFormat::Replicates {
        return (GraphKind::XyPointsLines, "Pre-summarized Y with error bars");
    }
    if table.replicates > 1 {
        return if table.used_rows() <= 15 && table.replicates <= 8 {
            (GraphKind::XyReplicatesMeans, "Individual replicates with connected means")
        } else {
            (GraphKind::XyPointsLines, "Mean with error bars across X")
        };
    }
    let xs: Vec<f64> = (0..table.used_rows()).filter_map(|r| table.x_value(r)).collect();
    if xs.len() >= 2 && !xs.windows(2).all(|w| w[1] > w[0]) {
        (GraphKind::XyPoints, "Scatter plot (repeated or unsorted X values)")
    } else {
        (GraphKind::XyPointsLines, "Connected X-Y curve")
    }
}

/// Suggests a One-factor (Column) graph type from summary format and sample size.
fn suggest_column_graph(table: &DataTable) -> (GraphKind, &'static str) {
    if table.y_format != YFormat::Replicates {
        return (GraphKind::ColumnBar, "Pre-summarized bars with error");
    }
    let max_n = table
        .datasets
        .iter()
        .map(|ds| {
            ds.subcolumns.iter().map(|sc| sc.iter().filter(|c| c.num().is_some()).count()).sum()
        })
        .max()
        .unwrap_or(0);
    if max_n > 60 {
        (GraphKind::ColumnViolin, "Violin plot for large groups")
    } else if max_n > 25 {
        (GraphKind::ColumnBox, "Box and whiskers for medium-large groups")
    } else {
        (GraphKind::ColumnScatter, "Individual values with summary line")
    }
}

/// Suggests a Two-factors (Grouped) graph type from replicate structure, sign, and matrix shape.
fn suggest_grouped_graph(table: &DataTable) -> (GraphKind, &'static str) {
    if table.y_format != YFormat::Replicates {
        return (GraphKind::GroupedInterleaved, "Pre-summarized side-by-side bars");
    }
    if table.replicates > 1 {
        if table.replicates > 12 {
            return (GraphKind::GroupedBox, "Side-by-side box plots for many replicates");
        }
        let has_negative = table.datasets.iter().any(|ds| {
            ds.subcolumns.iter().any(|sc| sc.iter().any(|c| c.num().is_some_and(|v| v < 0.0)))
        });
        return if has_negative {
            (GraphKind::GroupedScatter, "Side-by-side individual replicates")
        } else {
            (GraphKind::GroupedScatterBars, "Individual replicates on side-by-side bars")
        };
    }
    if table.used_rows() >= 5 && table.datasets.len() >= 5 {
        (GraphKind::GroupedHeatmap, "Heat map for a matrix of values")
    } else {
        (GraphKind::GroupedInterleaved, "Side-by-side bars")
    }
}

/// Builds a styled [`GraphSpec`] and sheet name for `source` using `prefs`.
fn build_graph_spec(
    project: &Project,
    prefs: &Preferences,
    source: SheetId,
    output: Option<usize>,
    kind: Option<GraphKind>,
) -> EngineResult<(String, GraphSpec)> {
    let table = project
        .table(source, output)
        .ok_or_else(|| other("this sheet has no data to graph"))?
        .clone();
    let name = project.sheet(source).map_or_else(|| "Graph".into(), |s| s.name.clone());
    let mut spec =
        GraphSpec::new(source, table.kind, &(0..table.datasets.len()).collect::<Vec<_>>());
    spec.source_output = output;
    spec.width = prefs.graph_width;
    spec.height = prefs.graph_height;
    let forest_output = output
        .and_then(|i| project.sheet(source)?.as_results()?.book.as_ref()?.outputs.get(i))
        .filter(|o| o.name.starts_with("Forest plot"))
        .map(|o| o.name.clone());
    if let Some(k) = kind {
        spec.set_kind(k);
    } else if let Some(k) = prefs.default_graph(table.kind).filter(|_| output.is_none()) {
        spec.set_kind(k);
    } else if let Some(forest) = forest_output {
        spec.set_kind(GraphKind::Forest);
        // Ratios on a logarithmic axis (reference 1), differences and means on a
        // linear one (reference 0).
        if forest.contains("ratio") {
            spec.y_axis.scale = variance_core::graph::AxisScale::Log10;
        }
        spec.legend.show = false;
    }
    spec.apply_color_scheme(&variance_core::style::find_scheme(
        &project.color_schemes,
        &prefs.color_scheme,
    ));
    // New Graphs preferences: font, scatter, symbols and lines of every data set.
    spec.font_family = prefs.font_family.clone();
    spec.scatter_style = prefs.scatter_style;
    for d in &mut spec.datasets {
        d.format.symbol_size = prefs.symbol_size;
        d.format.line.width = prefs.line_width;
    }
    let output_name = output
        .and_then(|i| project.sheet(source)?.as_results()?.book.as_ref()?.outputs.get(i))
        .map(|o| o.name.clone());
    default_axis_titles(&mut spec, Some(&table), output_name.as_deref());
    Ok((name, spec))
}

/// Prepends `prefix` to a sheet's name when `prefix` is non-empty.
fn apply_prefix(session: &mut Session, id: SheetId, prefix: &str) {
    if !prefix.is_empty()
        && let Some(name) = session.project.sheet(id).map(|x| x.name.clone())
    {
        let _ = session.rename(id, &format!("{prefix}{name}"));
    }
}

/// Whether `id` refers to a data table in `session`.
fn is_data_sheet(session: &Session, id: SheetId) -> bool {
    session.project.sheet(id).is_some_and(|x| x.kind() == SheetKind::Data)
}

impl Session {
    /// Creates a data table (with optional graph and info sheet). Returns (table, graph).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if the sheet limit of the project is exceeded.
    pub fn new_table(
        &mut self,
        name: &str,
        opts: &NewTable,
    ) -> EngineResult<(SheetId, Option<SheetId>)> {
        let mut table = if let Some(i) = opts.sample {
            crate::samples::sample(opts.kind, i).unwrap_or_else(|| {
                DataTable::new(opts.kind, opts.y_format, opts.replicates, opts.datasets, opts.rows)
            })
        } else {
            let mut t =
                DataTable::new(opts.kind, opts.y_format, opts.replicates, opts.datasets, opts.rows);
            if opts.kind.has_x() {
                t.set_x_format(opts.x_format);
            }
            t
        };
        table.ensure_rows(opts.rows.max(table.n_rows));
        let with_graph = opts.with_graph;
        let auto_info = self.prefs.auto_info_sheet;
        let constants = self.prefs.default_constants.clone();
        let (scheme, w, h) =
            (self.prefs.color_scheme.clone(), self.prefs.graph_width, self.prefs.graph_height);
        let res = self.modify("New table", &[], |p| {
            let kind = table.kind;
            let used = table.used_datasets();
            let datasets: Vec<usize> =
                if used.is_empty() { (0..table.datasets.len()).collect() } else { used };
            let id = p.add_sheet(name, SheetContent::Data(table))?;
            let graph = if with_graph {
                let mut spec = GraphSpec::new(id, kind, &datasets);
                spec.apply_color_scheme(&variance_core::style::find_scheme(
                    &p.color_schemes,
                    &scheme,
                ));
                spec.width = w;
                spec.height = h;
                default_axis_titles(&mut spec, p.table(id, None), None);
                Some(p.add_sheet(name, SheetContent::Graph(spec))?)
            } else {
                None
            };
            if auto_info {
                p.add_sheet(
                    &format!("Notes – {name}"),
                    SheetContent::Info(InfoSheet {
                        constants,
                        linked_table: Some(id),
                        ..Default::default()
                    }),
                )?;
            }
            Ok((id, graph))
        })?;
        self.current = Some(res.0);
        Ok(res)
    }

    /// Creates an info sheet.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if adding the sheet fails.
    pub fn new_info(&mut self) -> EngineResult<SheetId> {
        let constants = self.prefs.default_constants.clone();
        let id = self.modify("New notes sheet", &[], |p| {
            Ok(p.add_sheet(
                "Project notes",
                SheetContent::Info(InfoSheet { constants, ..Default::default() }),
            )?)
        })?;
        self.current = Some(id);
        Ok(id)
    }

    /// Creates a graph of an existing table (or results output).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] when `source` has no data table to graph, or
    /// [`super::EngineError::Core`] if adding the sheet fails.
    pub fn new_graph(
        &mut self,
        source: SheetId,
        output: Option<usize>,
        kind: Option<GraphKind>,
    ) -> EngineResult<SheetId> {
        let (name, spec) = build_graph_spec(&self.project, &self.prefs, source, output, kind)?;
        let id =
            self.modify("New graph", &[], |p| Ok(p.add_sheet(&name, SheetContent::Graph(spec))?))?;
        self.current = Some(id);
        Ok(id)
    }

    /// Creates graphs for multiple data tables in a single undoable step, optionally converting
    /// table types (such as an `XY` table with an empty X column to `Two factors`) beforehand.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if any target sheet is not a data table or is locked
    /// when a type conversion is requested, or [`super::EngineError::Core`] if adding a sheet fails.
    pub fn new_graphs(&mut self, items: &[BatchGraphItem]) -> EngineResult<Vec<SheetId>> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let mut touched: Vec<SheetId> = Vec::new();
        for item in items {
            let sheet = self
                .project
                .sheet(item.table)
                .ok_or_else(|| other("this sheet has no data to graph"))?;
            let table = sheet.as_table().ok_or_else(|| other("this sheet has no data to graph"))?;
            if let Some(target_kind) = item.convert_table_to
                && target_kind != table.kind
            {
                if sheet.frozen {
                    return Err(other("this sheet is locked"));
                }
                if !touched.contains(&item.table) {
                    touched.push(item.table);
                }
            }
        }
        let prefs = self.prefs.clone();
        let label = if items.len() == 1 { "New graph" } else { "Create graphs" };
        let created = self.modify(label, &touched, |p| {
            let mut ids = Vec::with_capacity(items.len());
            for item in items {
                if let Some(target_kind) = item.convert_table_to
                    && let Some(tb) = p.sheet_mut(item.table).and_then(Sheet::as_table_mut)
                    && tb.kind != target_kind
                {
                    tb.set_kind(target_kind);
                }
                let (name, spec) = build_graph_spec(p, &prefs, item.table, None, Some(item.kind))?;
                ids.push(p.add_sheet(&name, SheetContent::Graph(spec))?);
            }
            Ok(ids)
        })?;
        if let Some(&first) = created.first() {
            self.current = Some(first);
        }
        Ok(created)
    }

    /// Creates a layout with the given graphs arranged in a grid.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if adding the sheet fails.
    pub fn new_layout(
        &mut self,
        graphs: &[SheetId],
        rows: usize,
        cols: usize,
        landscape: bool,
    ) -> EngineResult<SheetId> {
        let mut l = LayoutSpec { landscape, ..Default::default() };
        l.arrange_grid(graphs, rows, cols);
        let id = self
            .modify("New layout", &[], |p| Ok(p.add_sheet("Layout", SheetContent::Layout(l))?))?;
        self.current = Some(id);
        Ok(id)
    }

    /// Deletes sheets.
    ///
    /// # Errors
    ///
    /// Propagates any error from the underlying project modification.
    pub fn delete_sheets(&mut self, ids: &[SheetId]) -> EngineResult<()> {
        let mut touched: Vec<SheetId> = ids.to_vec();
        for &id in ids {
            touched.extend(self.project.dependents(id));
        }
        touched.sort();
        touched.dedup();
        self.modify("Delete sheet", &touched, |p| {
            for &id in ids {
                p.remove_sheet(id);
            }
            Ok(())
        })?;
        if self.current.is_some_and(|c| ids.contains(&c)) {
            self.current = self.project.sheets.first().map(|s| s.id);
        }
        Ok(())
    }

    /// Renames a sheet.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] when `name` is blank or already used in the same
    /// section, or [`super::EngineError::Core`] if `id` does not exist.
    pub fn rename(&mut self, id: SheetId, name: &str) -> EngineResult<()> {
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(other("the name cannot be empty"));
        }
        // Names identify sheets in scripts, hooked constants and the command-line tool:
        // two sheets of a section never share one.
        let kind = self.project.get(id)?.kind();
        if self.project.sheets.iter().any(|s| s.id != id && s.kind() == kind && s.name == name) {
            return Err(other(format!(
                "another sheet of {} is already named \"{name}\"",
                kind.section()
            )));
        }
        self.modify("Rename sheet", &[id], |p| {
            if let Some(s) = p.sheet_mut(id) {
                s.name = name;
            }
            Ok(())
        })
    }

    /// Duplicates a sheet (data tables are copied with their values).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if `id` does not exist or adding the copy fails.
    pub fn duplicate_sheet(&mut self, id: SheetId) -> EngineResult<SheetId> {
        let sheet = self.project.get(id)?.clone();
        let new = self.modify("Duplicate sheet", &[], |p| {
            let new = p.add_sheet(&sheet.name, sheet.content.clone())?;
            copy_sheet_extras(p, &sheet, new);
            Ok(new)
        })?;
        self.recalc(new);
        self.current = Some(new);
        Ok(new)
    }

    /// Duplicates a whole family (data table, analyses, graphs, layouts), re-linking the
    /// copies to each other. With `clear`, the copied data tables are emptied (the
    /// "repeat analyses and graphs" workflow).
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Core`] if adding one of the copied sheets fails.
    pub fn duplicate_family(
        &mut self,
        id: SheetId,
        prefix: &str,
        clear: bool,
    ) -> EngineResult<Vec<SheetId>> {
        let fam: Vec<SheetId> = self.project.family(id).into_iter().collect();
        let originals: Vec<Sheet> =
            self.project.sheets.iter().filter(|s| fam.contains(&s.id)).cloned().collect();
        let created = self.modify("Duplicate linked sheets", &[], |p| {
            let mut map: Vec<(SheetId, SheetId)> = Vec::new();
            for s in &originals {
                let mut content = s.content.clone();
                if clear && let SheetContent::Data(t) = &mut content {
                    t.clear_values();
                }
                let name =
                    if prefix.is_empty() { s.name.clone() } else { format!("{prefix}{}", s.name) };
                let new = p.add_sheet(&name, content)?;
                copy_sheet_extras(p, s, new);
                map.push((s.id, new));
            }
            let remap = |old: SheetId| map.iter().find(|(o, _)| *o == old).map_or(old, |(_, n)| *n);
            for &(_, new) in &map {
                if let Some(s) = p.sheet_mut(new) {
                    match &mut s.content {
                        SheetContent::Results(r) => r.input = remap(r.input),
                        SheetContent::Graph(g) => {
                            g.source = remap(g.source);
                            for c in &mut g.curves {
                                c.results = remap(c.results);
                            }
                            if let Some(pw) = g.pairwise.as_mut() {
                                pw.results = remap(pw.results);
                            }
                            if let Some(l) = g.letters.as_mut() {
                                l.results = remap(l.results);
                            }
                        }
                        SheetContent::Layout(l) => {
                            for i in &mut l.items {
                                if !i.placeholder {
                                    i.graph = remap(i.graph);
                                }
                            }
                        }
                        SheetContent::Info(i) => i.linked_table = i.linked_table.map(remap),
                        SheetContent::Data(_) => {}
                    }
                }
            }
            Ok(map.into_iter().map(|(_, n)| n).collect::<Vec<_>>())
        })?;
        for &id in &created {
            if self.project.sheet(id).is_some_and(|s| s.kind() == SheetKind::Results) {
                self.recalc(id);
            }
        }
        Ok(created)
    }

    /// The data table at the start of the chain of a sheet (a results sheet analyses a table
    /// or another results sheet; a graph plots one of them).
    pub fn root_table(&self, mut id: SheetId) -> Option<SheetId> {
        for _ in 0..64 {
            match &self.project.sheet(id)?.content {
                SheetContent::Data(_) => return Some(id),
                SheetContent::Results(r) => id = r.input,
                SheetContent::Graph(g) => id = g.source,
                _ => return None,
            }
        }
        None
    }

    /// Whether an analysis or a graph can be repeated on a table of type `kind`: the analysis
    /// at the start of its chain accepts that type, a graph of a table has a type offered for
    /// it, an analysis or graph of results follows the analysis it comes from.
    fn example_fits(&self, id: SheetId, kind: TableKind) -> bool {
        let source_kind = |s: SheetId| self.project.sheet(s).map(Sheet::kind);
        match self.project.sheet(id).map(|s| &s.content) {
            Some(SheetContent::Results(r)) => match source_kind(r.input) {
                Some(SheetKind::Data) => {
                    find_analysis(&r.analysis).is_some_and(|d| d.accepts(kind))
                }
                Some(SheetKind::Results) => self.example_fits(r.input, kind),
                _ => false,
            },
            Some(SheetContent::Graph(g)) => match source_kind(g.source) {
                Some(SheetKind::Data) => GraphKind::for_table(kind).contains(&g.kind),
                Some(SheetKind::Results) => self.example_fits(g.source, kind),
                _ => false,
            },
            _ => false,
        }
    }

    /// Repeat analyses and graphs: the analyses and graphs of the other data tables that can be
    /// repeated on the data table `target`, grouped by the table they start from.
    pub fn examples_for(&self, target: SheetId) -> Vec<(SheetId, Vec<SheetId>)> {
        let Some(kind) = self
            .project
            .sheet(target)
            .filter(|s| s.kind() == SheetKind::Data)
            .and_then(|_| self.project.table(target, None))
            .map(|t| t.kind)
        else {
            return Vec::new();
        };
        let mut groups: Vec<(SheetId, Vec<SheetId>)> = Vec::new();
        for s in &self.project.sheets {
            if !matches!(s.kind(), SheetKind::Results | SheetKind::Graph)
                || !self.example_fits(s.id, kind)
            {
                continue;
            }
            let Some(root) = self.root_table(s.id).filter(|&r| r != target) else { continue };
            match groups.iter_mut().find(|(r, _)| *r == root) {
                Some(g) => g.1.push(s.id),
                None => groups.push((root, vec![s.id])),
            }
        }
        groups
    }

    /// The examples with the analyses whose outputs they use (repeated with them).
    pub fn with_parents(&self, examples: &[SheetId]) -> Vec<SheetId> {
        let mut all = examples.to_vec();
        let mut i = 0;
        while i < all.len() {
            let parent = match self.project.sheet(all[i]).map(|s| &s.content) {
                Some(SheetContent::Results(r)) => Some(r.input),
                Some(SheetContent::Graph(g)) => Some(g.source),
                _ => None,
            }
            .filter(|&p| self.project.sheet(p).is_some_and(|s| s.kind() == SheetKind::Results));
            if let Some(p) = parent.filter(|p| !all.contains(p)) {
                all.push(p);
            }
            i += 1;
        }
        all
    }

    /// Step 1 of [`Session::analyze_like`]: repeats graphs plotting the source data table directly.
    fn repeat_table_graphs(
        &mut self,
        target: SheetId,
        kind: TableKind,
        examples: &[Sheet],
        prefix: &str,
        created: &mut Vec<SheetId>,
        made: &mut Vec<(SheetId, SheetId)>,
    ) -> EngineResult<()> {
        for ex in examples {
            let Some(g) = ex.as_graph() else { continue };
            if !is_data_sheet(self, g.source) || !GraphKind::for_table(kind).contains(&g.kind) {
                continue;
            }
            let id = self.new_graph(target, None, Some(g.kind))?;
            let example = g.clone();
            self.edit_graph(id, "Format by example", |s| {
                s.apply_format_of(&example, FormatParts::ALL);
            })?;
            apply_prefix(self, id, prefix);
            created.push(id);
            made.push((ex.id, id));
        }
        Ok(())
    }

    /// Step 2 of [`Session::analyze_like`]: repeats analyses in dependency order.
    fn repeat_analyses(
        &mut self,
        target: SheetId,
        examples: &[Sheet],
        prefix: &str,
        created: &mut Vec<SheetId>,
        made: &mut Vec<(SheetId, SheetId)>,
        errors: &mut Vec<String>,
    ) {
        let mut pending: Vec<usize> =
            (0..examples.len()).filter(|&k| examples[k].as_results().is_some()).collect();
        loop {
            let mut progressed = false;
            let mut k = 0;
            while k < pending.len() {
                let ex = &examples[pending[k]];
                let Some(r) = ex.as_results() else {
                    pending.remove(k);
                    continue;
                };
                let input = if is_data_sheet(self, r.input) {
                    Some((target, None))
                } else {
                    made.iter().find(|(e, _)| *e == r.input).map(|&(_, n)| (n, r.input_output))
                };
                let Some((input, output)) = input else {
                    k += 1;
                    continue;
                };
                let count = self.project.table(input, output).map_or(0, |t| t.datasets.len());
                let datasets: Vec<usize> =
                    r.datasets.iter().copied().filter(|&d| d < count).collect();
                match self.add_analysis(&r.analysis, input, output, &datasets, &r.params) {
                    Ok(id) => {
                        apply_prefix(self, id, prefix);
                        created.push(id);
                        made.push((ex.id, id));
                    }
                    Err(e) => errors.push(format!("{}: {e}", ex.name)),
                }
                pending.remove(k);
                progressed = true;
            }
            if pending.is_empty() || !progressed {
                break;
            }
        }
    }

    /// Step 3 of [`Session::analyze_like`]: repeats graphs plotting analysis outputs.
    fn repeat_output_graphs(
        &mut self,
        examples: &[Sheet],
        prefix: &str,
        created: &mut Vec<SheetId>,
        made: &mut Vec<(SheetId, SheetId)>,
    ) -> EngineResult<()> {
        for ex in examples {
            let Some(g) = ex.as_graph() else { continue };
            let Some(&(_, results)) = made.iter().find(|(e, _)| *e == g.source) else { continue };
            if self.project.sheet(results).map(Sheet::kind) != Some(SheetKind::Results) {
                continue;
            }
            let existing = self
                .project
                .sheets
                .iter()
                .find(|s| {
                    !created.contains(&s.id)
                        && s.as_graph().is_some_and(|x| {
                            x.source == results && x.source_output == g.source_output
                        })
                })
                .map(|s| s.id);
            let id = match existing {
                Some(id) => id,
                None => self.new_graph(results, g.source_output, Some(g.kind))?,
            };
            let example = g.clone();
            self.edit_graph(id, "Format by example", |s| {
                s.set_kind(example.kind);
                s.apply_format_of(&example, FormatParts::ALL);
            })?;
            apply_prefix(self, id, prefix);
            created.push(id);
            made.push((ex.id, id));
        }
        Ok(())
    }

    /// Step 4 of [`Session::analyze_like`]: re-links pairwise, letter and risk-table annotations.
    fn repeat_graph_annotations(
        &mut self,
        examples: &[Sheet],
        made: &[(SheetId, SheetId)],
    ) -> EngineResult<()> {
        let follow = |id: SheetId| made.iter().find(|(e, _)| *e == id).map(|&(_, n)| n);
        let mut annotations = Vec::new();
        for &(example, new) in made {
            let Some(g) = examples.iter().find(|s| s.id == example).and_then(Sheet::as_graph)
            else {
                continue;
            };
            let pairwise = g.pairwise.clone().and_then(|mut p| {
                p.results = follow(p.results)?;
                Some(p)
            });
            let letters = g.letters.clone().and_then(|mut l| {
                l.results = follow(l.results)?;
                Some(l)
            });
            if pairwise.is_some() || letters.is_some() || g.risk_table.is_some() {
                annotations.push((new, pairwise, letters, g.risk_table.clone()));
            }
        }
        for (id, pairwise, letters, risk) in annotations {
            self.edit_graph(id, "Annotations by example", |s| {
                if pairwise.is_some() {
                    s.pairwise = pairwise;
                }
                if letters.is_some() {
                    s.letters = letters;
                }
                if risk.is_some() {
                    s.risk_table = risk;
                }
            })?;
        }
        Ok(())
    }

    /// Repeat analyses and graphs: repeats on the data table `target` the analyses and graphs
    /// `examples` of another table, in one undo step. A graph of the table becomes a graph of
    /// `target` with the same type and format; an analysis is repeated with the same
    /// parameters (and the analyses whose outputs it uses); a graph of an analysis' output
    /// becomes the graph of the same output of the repeated analysis. The names of the new
    /// sheets start with `prefix`. Returns the sheets created and the analyses that failed.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `target` is not a data table or if every
    /// repeated analysis fails and no sheet is created.
    pub fn analyze_like(
        &mut self,
        target: SheetId,
        examples: &[SheetId],
        prefix: &str,
    ) -> EngineResult<(Vec<SheetId>, Vec<String>)> {
        let kind = self
            .project
            .sheet(target)
            .filter(|s| s.kind() == SheetKind::Data)
            .and_then(|_| self.project.table(target, None))
            .map(|t| t.kind)
            .ok_or_else(|| other("choose the data table to analyze and graph"))?;
        let examples: Vec<Sheet> = self
            .with_parents(examples)
            .into_iter()
            .filter_map(|id| self.project.sheet(id).cloned())
            .collect();
        let mark = self.undo.mark();
        let mut created: Vec<SheetId> = Vec::new();
        // (example, sheet made from it).
        let mut made: Vec<(SheetId, SheetId)> = Vec::new();
        let mut errors = Vec::new();
        self.repeat_table_graphs(target, kind, &examples, prefix, &mut created, &mut made)?;
        self.repeat_analyses(target, &examples, prefix, &mut created, &mut made, &mut errors);
        self.repeat_output_graphs(&examples, prefix, &mut created, &mut made)?;
        self.repeat_graph_annotations(&examples, &made)?;
        self.undo.squash(mark, "Repeat analyses and graphs");
        if let Some(&first) = created.first() {
            self.current = Some(first);
        }
        if created.is_empty() && !errors.is_empty() {
            return Err(other(errors.join("; ")));
        }
        Ok((created, errors))
    }

    /// Moves a sheet within its section.
    ///
    /// # Errors
    ///
    /// Propagates any error from the underlying project modification.
    pub fn move_sheet(&mut self, id: SheetId, delta: i32) -> EngineResult<()> {
        self.modify("Reorder sheets", &[], |p| {
            p.move_sheet(id, delta);
            Ok(())
        })
    }
}

/// Default axis titles of a new graph of `table`. `output_name` is the name of the
/// analysis output table being plotted, if any: it describes the Y values of tables with
/// several data sets (e.g. "Percent survival", "Normalized data").
pub(super) fn default_axis_titles(
    spec: &mut GraphSpec,
    table: Option<&DataTable>,
    output_name: Option<&str>,
) {
    let Some(t) = table else { return };
    match t.kind {
        TableKind::XY => {
            spec.x_axis.title = t.x_title.clone();
            spec.y_axis.title = match (t.datasets.as_slice(), output_name) {
                ([only], _) => only.title.clone(),
                (_, Some(name)) => name.to_string(),
                _ => "Y".into(),
            };
            // A single data set is already named by the Y-axis title.
            if t.datasets.len() == 1 && !spec.kind.is_survival() {
                spec.legend.show = false;
            }
        }
        TableKind::Survival => {
            spec.x_axis.title = t.x_title.clone();
        }
        TableKind::Column | TableKind::Grouped | TableKind::Nested => {
            spec.y_axis.title = "Value".into();
        }
        TableKind::Contingency => {
            spec.y_axis.title = "Number of subjects".into();
        }
        _ => {}
    }
    // Survival curves from an analysis output: fixed 0–100 % (or 0–1) axis, as for raw
    // survival data.
    if spec.kind.is_survival() && t.kind == TableKind::XY {
        let top = t
            .datasets
            .iter()
            .enumerate()
            .flat_map(|(d, _)| (0..t.n_rows).filter_map(move |r| t.value(d, 0, r)))
            .fold(0.0, f64::max);
        spec.y_axis.auto_range = false;
        spec.y_axis.min = 0.0;
        spec.y_axis.max = if top > 1.5 { 100.0 } else { 1.0 };
    }
}

/// What goes with a copied sheet: highlight, frozen state, floating notes and attached files
/// (audio notes…).
fn copy_sheet_extras(p: &mut Project, from: &Sheet, to: SheetId) {
    if let Some(copy) = p.sheet_mut(to) {
        copy.highlight = from.highlight;
        copy.frozen = from.frozen;
        copy.notes = from.notes.clone();
    }
    let attached: Vec<_> = p.attachments.iter().filter(|a| a.sheet == from.id).cloned().collect();
    p.attachments.extend(
        attached.into_iter().map(|a| variance_core::project::Attachment { sheet: to, ..a }),
    );
}
