//! Running, updating and recalculating analyses, automatic curves/graphs and saved equations.

use super::{EngineResult, Session, other};
use variance_analysis::{GraphHint, find as find_analysis, run as run_analysis};
use variance_core::graph::{GraphKind, LineFormat, PlottedCurve};
use variance_core::params::ParamSet;
use variance_core::results::ResultsSheet;
use variance_core::{Sheet, SheetContent, SheetId, SheetKind};

/// Parameters of an analysis that name an equation.
fn equation_keys(analysis: &str) -> Vec<&'static str> {
    find_analysis(analysis)
        .map(|d| {
            d.schema()
                .into_iter()
                .filter(|p| matches!(p.kind, variance_analysis::spec::ParamKind::Equation(_)))
                .map(|p| p.key)
                .collect()
        })
        .unwrap_or_default()
}

/// Name of an analysis without its parenthesized details: "Survival Curves
/// (Kaplan-Meier)" gives "Survival Curves".
pub(crate) fn short_name(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in name.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Session {
    /// Adds an analysis of `input` and computes it; creates the automatic graph.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `analysis` is unknown, `input` has no data or
    /// its table kind is unsupported, or [`super::EngineError::Core`] if adding the sheet fails.
    pub fn add_analysis(
        &mut self,
        analysis: &str,
        input: SheetId,
        input_output: Option<usize>,
        datasets: &[usize],
        params: &ParamSet,
    ) -> EngineResult<SheetId> {
        let def = find_analysis(analysis)
            .ok_or_else(|| other(format!("unknown analysis '{analysis}'")))?;
        let table = self
            .project
            .table(input, input_output)
            .ok_or_else(|| other("the input has no data"))?;
        if !def.accepts(table.kind) {
            return Err(other(format!(
                "'{}' cannot analyse a {} table",
                def.name,
                table.kind.label()
            )));
        }
        let mut params = def.default_params().merged(params);
        // The data sets compared ("A" and "B") are among the data sets chosen for the
        // analysis, so that its parameters show what is computed.
        if !datasets.is_empty() {
            let specs = (def.params)();
            for (ka, kb) in [("a", "b"), ("controls", "patients")] {
                let is_dataset = |k: &str| {
                    specs.iter().any(|s| {
                        s.key == k
                            && matches!(s.kind, variance_analysis::spec::ParamKind::Dataset(_))
                    })
                };
                if !(is_dataset(ka) && is_dataset(kb)) {
                    continue;
                }
                let a = params.usize(ka, usize::MAX);
                let a = if datasets.contains(&a) { a } else { datasets[0] };
                let b = params.usize(kb, usize::MAX);
                let b = if datasets.contains(&b) && b != a {
                    b
                } else {
                    datasets.iter().copied().find(|&d| d != a).unwrap_or(a)
                };
                params.set_f64(ka, a as f64);
                params.set_f64(kb, b as f64);
            }
        }
        self.seed_counter =
            self.seed_counter.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        params.set_f64("auto_seed", (self.seed_counter >> 11) as f64);
        let input_name = self.project.sheet(input).map_or_else(String::new, |s| s.name.clone());
        // Results are named after their data, then the analysis ("Table 1 – t test"); a
        // second analysis of the same data is numbered ("Table 1 – t test 2").
        let short = short_name(def.name);
        let taken = |n: &str| {
            self.project.sheets.iter().any(|s| s.kind() == SheetKind::Results && s.name == n)
        };
        let mut name = format!("{input_name} – {short}");
        let mut k = 2;
        while taken(&name) {
            name = format!("{input_name} – {short} {k}");
            k += 1;
        }
        let mut rs = ResultsSheet::new(analysis, input, params);
        rs.input_output = input_output;
        rs.datasets = datasets.to_vec();
        let mark = self.undo.mark();
        let id = self
            .modify("New analysis", &[], |p| Ok(p.add_sheet(&name, SheetContent::Results(rs))?))?;
        self.recalc(id);
        self.auto_graph(id, def.graph);
        // The analysis, its graph and its curves are undone together.
        self.undo.squash(mark, "New analysis");
        self.current = Some(id);
        Ok(id)
    }

    /// Shows the curves of an analysis (fits…) on the graphs of the data it analyses, the
    /// same output table when it analyses the results of another analysis; `create` makes a
    /// graph when there is none.
    pub(crate) fn show_curves(&mut self, results: SheetId, create: bool) {
        let Some(rs) = self.project.sheet(results).and_then(Sheet::as_results).cloned() else {
            return;
        };
        // Curves on the analyzed data only (those of the analysis' own outputs go on the
        // graphs of these outputs).
        let on_data: Vec<usize> = rs.book.as_ref().map_or_else(Vec::new, |b| {
            (0..b.curves.len()).filter(|&k| b.curves[k].on_output.is_none()).collect()
        });
        if on_data.is_empty() {
            return;
        }
        let (input, input_output) = (rs.input, rs.input_output);
        let mut graphs: Vec<SheetId> = self
            .project
            .sheets
            .iter()
            .filter(|s| {
                s.as_graph().is_some_and(|g| g.source == input && g.source_output == input_output)
            })
            .map(|s| s.id)
            .collect();
        if graphs.is_empty()
            && create
            && let Ok(g) = self.new_graph(input, input_output, None)
        {
            graphs.push(g);
        }
        let _ = self.modify("Add fitted curves", &graphs, |p| {
            for g in &graphs {
                if let Some(spec) = p.sheet_mut(*g).and_then(Sheet::as_graph_mut) {
                    spec.curves.retain(|c| c.results != results);
                    for &k in &on_data {
                        spec.curves.push(PlottedCurve {
                            results,
                            curve: k,
                            line: LineFormat { width: 1.5, ..Default::default() },
                            show_band: true,
                        });
                    }
                    // The curve goes through the points: no connecting line besides.
                    if matches!(spec.kind, GraphKind::XyPointsLines) {
                        spec.set_kind(GraphKind::XyPoints);
                    }
                }
            }
            Ok(())
        });
    }

    /// Creates the automatic graph or overlays fitted curves according to `hint`.
    fn auto_graph(&mut self, results: SheetId, hint: GraphHint) {
        let Some(book) =
            self.project.sheet(results).and_then(|s| s.as_results()).and_then(|r| r.book.clone())
        else {
            return;
        };
        match hint {
            GraphHint::Output(i, kind) if i < book.outputs.len() => {
                if let Ok(g) = self.new_graph(results, Some(i), Some(kind)) {
                    // Data sets on another scale: on the right Y axis.
                    let right: Vec<usize> =
                        book.right_axis.iter().filter(|(o, _)| *o == i).map(|(_, d)| *d).collect();
                    if !right.is_empty() {
                        let _ = self.edit_graph(g, "New graph", |spec| {
                            for d in spec.datasets.iter_mut().filter(|d| right.contains(&d.dataset))
                            {
                                d.format.axis = variance_core::graph::YAxisSide::Right;
                            }
                        });
                    }
                    // The lines that go with this output table (bias, limits, diagonal…).
                    let lines: Vec<usize> = (0..book.curves.len())
                        .filter(|&k| book.curves[k].on_output == Some(i))
                        .collect();
                    if !lines.is_empty() {
                        let _ = self.edit_graph(g, "New graph", |spec| {
                            for curve in lines {
                                let dashed = book.curves[curve].name.contains("limit");
                                spec.curves.push(PlottedCurve {
                                    results,
                                    curve,
                                    line: LineFormat {
                                        width: 1.0,
                                        dash: if dashed {
                                            variance_core::style::LineDash::Dash
                                        } else {
                                            variance_core::style::LineDash::Solid
                                        },
                                        ..Default::default()
                                    },
                                    show_band: false,
                                });
                            }
                        });
                    }
                }
                self.current = Some(results);
            }
            GraphHint::CurvesOnInput if !book.curves.is_empty() => {
                self.show_curves(results, true);
                self.current = Some(results);
            }
            _ => {}
        }
    }

    /// Saves an equation in the project, replacing one of the same name (whose initial value
    /// rules are kept): it is then offered under "Custom equations" by the curve
    /// fitting analyses.
    ///
    /// # Errors
    ///
    /// Propagates validation errors from [`Session::put_equation`].
    pub fn save_equation(&mut self, name: &str, source: &str) -> EngineResult<()> {
        let existing =
            self.project.equations.iter().find(|e| e.name.eq_ignore_ascii_case(name.trim()));
        let original = existing.map(|e| e.name.clone());
        let equation = variance_core::project::UserEquation {
            name: original.clone().unwrap_or_else(|| name.to_string()),
            source: source.to_string(),
            initial_rules: existing.map(|e| e.initial_rules.clone()).unwrap_or_default(),
        };
        self.put_equation(original.as_deref(), &equation)
    }

    /// Results sheets whose analysis uses the saved equation `name`.
    pub fn equation_users(&self, name: &str) -> Vec<SheetId> {
        self.project
            .sheets
            .iter()
            .filter(|s| {
                s.as_results().is_some_and(|r| {
                    equation_keys(&r.analysis).into_iter().any(|key| {
                        r.params.str(key, "").eq_ignore_ascii_case(name.trim())
                            && (key != "equation"
                                || r.params.str("custom_equation", "").trim().is_empty())
                    })
                })
            })
            .map(|s| s.id)
            .collect()
    }

    /// Saves a new equation (`original` = `None`) or the changes of the saved equation named
    /// `original`: its name, its text and the rules of the initial values of its parameters
    /// (empty rules are dropped: the automatic rule applies). The analyses that use it follow
    /// a new name and are recomputed.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the name is empty, collides with a library or
    /// existing user equation, or if the equation or any initial-value rule fails to parse.
    pub fn put_equation(
        &mut self,
        original: Option<&str>,
        equation: &variance_core::project::UserEquation,
    ) -> EngineResult<()> {
        let name = equation.name.trim().to_string();
        if name.is_empty() {
            return Err(other("give the equation a name"));
        }
        if variance_analysis::equations::find(&name).is_some() {
            return Err(other(format!(
                "'{name}' is the name of an equation of the library: choose another name"
            )));
        }
        let same = |e: &variance_core::project::UserEquation| {
            original.is_some_and(|o| e.name.eq_ignore_ascii_case(o))
        };
        if self.project.equations.iter().any(|e| e.name.eq_ignore_ascii_case(&name) && !same(e)) {
            return Err(other(format!("the project already has an equation named '{name}'")));
        }
        let parameters = variance_analysis::equation_parameters(&equation.source)
            .map_err(|e| other(format!("custom equation: {e}")))?;
        let mut rules = Vec::new();
        for (p, rule) in &equation.initial_rules {
            let rule = rule.trim();
            // Rules of parameters the equation no longer has are dropped.
            let Some(p) = parameters.iter().find(|n| n.eq_ignore_ascii_case(p.trim())) else {
                continue;
            };
            if rule.is_empty() {
                continue;
            }
            variance_analysis::equations::check_rule(rule)
                .map_err(|e| other(format!("initial value of {p}: {e}")))?;
            rules.push((p.clone(), rule.to_string()));
        }
        let users = original.map(|o| self.equation_users(o)).unwrap_or_default();
        let renamed = original.filter(|o| *o != name).map(str::to_string);
        let saved = variance_core::project::UserEquation {
            name: name.clone(),
            source: equation.source.trim().to_string(),
            initial_rules: rules,
        };
        let label = if original.is_some() { "Edit equation" } else { "Save equation" };
        self.record_only(label, &users, false, |p| {
            match p.equations.iter_mut().find(|e| same(e)) {
                Some(e) => *e = saved,
                None => p.equations.push(saved),
            }
            if let Some(old) = &renamed {
                for &id in &users {
                    if let Some(r) = p.sheet_mut(id).and_then(Sheet::as_results_mut) {
                        for key in equation_keys(&r.analysis) {
                            if r.params.str(key, "").eq_ignore_ascii_case(old) {
                                r.params.set_str(key, &name);
                            }
                        }
                    }
                }
            }
            Ok(())
        })?;
        for &id in &users {
            self.recalc(id);
            self.recalc_dependents(id);
        }
        Ok(())
    }

    /// Deletes a saved equation; refused while analyses use it.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the equation is in use or does not exist.
    pub fn delete_equation(&mut self, name: &str) -> EngineResult<()> {
        let users: Vec<String> = self
            .equation_users(name)
            .into_iter()
            .filter_map(|id| self.project.sheet(id).map(|s| format!("\"{}\"", s.name)))
            .collect();
        if !users.is_empty() {
            return Err(other(format!(
                "'{name}' is used by {}: choose another equation in these analyses first",
                users.join(", ")
            )));
        }
        if !self.project.equations.iter().any(|e| e.name.eq_ignore_ascii_case(name)) {
            return Err(other(format!("the project has no equation named '{name}'")));
        }
        self.modify("Delete equation", &[], |p| {
            p.equations.retain(|e| !e.name.eq_ignore_ascii_case(name));
            Ok(())
        })
    }

    /// Changes the parameters of an analysis and recomputes it.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if the sheet is locked or not a results sheet, or
    /// [`super::EngineError::Core`] if `id` does not exist.
    pub fn set_params(
        &mut self,
        id: SheetId,
        params: ParamSet,
        datasets: Option<Vec<usize>>,
    ) -> EngineResult<()> {
        if self.project.get(id)?.frozen {
            return Err(other("these results are locked: unlock them to change the analysis"));
        }
        self.modify_analysis("Edit analysis settings", id, &[id], |p| {
            let r = p
                .sheet_mut(id)
                .and_then(Sheet::as_results_mut)
                .ok_or_else(|| other("not a results sheet"))?;
            let seed = r.params.f64("auto_seed", 1.0);
            r.params = params;
            r.params.set_f64("auto_seed", seed);
            if let Some(d) = datasets {
                r.datasets = d;
            }
            Ok(())
        })
    }

    /// Re-simulates (new random numbers) a simulation or any analysis using random numbers.
    ///
    /// # Errors
    ///
    /// Returns [`super::EngineError::Other`] if `id` is not a results sheet.
    pub fn simulate_again(&mut self, id: SheetId) -> EngineResult<()> {
        self.seed_counter = self
            .seed_counter
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let seed = (self.seed_counter >> 11) as f64;
        self.modify_analysis("Simulate again", id, &[id], |p| {
            let r = p
                .sheet_mut(id)
                .and_then(Sheet::as_results_mut)
                .ok_or_else(|| other("not a results sheet"))?;
            r.params.set_f64("auto_seed", seed);
            Ok(())
        })
    }

    /// Recomputes one results sheet.
    pub fn recalc(&mut self, id: SheetId) {
        let Some(rs) = self.project.sheet(id).and_then(Sheet::as_results).cloned() else { return };
        if rs.frozen {
            return;
        }
        // The data analysed were deleted: the last results stay, marked as no longer updated
        // (they are lost only if there were none).
        if self.project.table(rs.input, rs.input_output).is_none() && rs.book.is_some() {
            if let Some(r) = self.project.sheet_mut(id).and_then(Sheet::as_results_mut) {
                r.orphaned = true;
                let note = "The data analysed were deleted: these results are no longer updated.";
                if let Some(book) =
                    r.book.as_mut().filter(|b| !b.warnings.iter().any(|w| w == note))
                {
                    book.warnings.push(note.to_string());
                }
            }
            return;
        }
        let outcome =
            match (find_analysis(&rs.analysis), self.project.table(rs.input, rs.input_output)) {
                (None, _) => Err(format!("unknown analysis '{}'", rs.analysis)),
                (_, None) => Err("the data analysed by this sheet no longer exist".to_string()),
                (Some(def), Some(table)) => {
                    let name =
                        self.project.sheet(rs.input).map_or_else(String::new, |s| s.name.clone());
                    run_analysis(
                        def,
                        table,
                        &rs.datasets,
                        &rs.params,
                        &self.project,
                        &name,
                        Some(rs.input),
                    )
                    .map_err(|e| e.to_string())
                }
            };
        if let Some(r) = self.project.sheet_mut(id).and_then(Sheet::as_results_mut) {
            match outcome {
                Ok(book) => {
                    r.book = Some(book);
                    r.error = None;
                    r.apply_exclusions();
                }
                Err(e) => {
                    r.book = None;
                    r.error = Some(e);
                }
            }
        }
    }

    /// Recomputes the analyses depending (transitively) on a sheet.
    pub fn recalc_dependents(&mut self, id: SheetId) {
        for d in self.project.downstream(id) {
            if self.project.sheet(d).is_some_and(|s| s.kind() == SheetKind::Results) {
                self.recalc(d);
            }
        }
    }

    /// Recomputes every analysis (in dependency order).
    pub fn recalc_all(&mut self) {
        let data: Vec<SheetId> = self.project.sheets_of(SheetKind::Data);
        let mut done: Vec<SheetId> = Vec::new();
        for d in data {
            for r in self.project.downstream(d) {
                if !done.contains(&r)
                    && self.project.sheet(r).is_some_and(|s| s.kind() == SheetKind::Results)
                {
                    self.recalc(r);
                    done.push(r);
                }
            }
        }
        for r in self.project.sheets_of(SheetKind::Results) {
            if !done.contains(&r) {
                self.recalc(r);
            }
        }
    }
}
