//! Built-in demonstration project covering every table kind, typical analyses, annotated
//! graphs, a layout and formatted notes.

use super::{EngineResult, NewTable, Session};
use variance_core::graph::{
    BubbleSpec, ErrorKind, GraphKind, LetterCase, LettersSpec, PairwiseLabel, PairwiseSpec,
    RiskTableSpec,
};
use variance_core::params::ParamSet;
use variance_core::table::TableKind;
use variance_core::{ParamValue, Sheet, SheetId, SheetKind};

/// Text of the notes of the demonstration project.
const DEMO_NOTES: &str = "<b>Demonstration project</b>: every table type, with analyses, graphs and a layout.
Notes accept <i>italic</i>, <u>underline</u>, CO<sub>2</sub>, 10<sup>-6</sup> M, <size=13>sizes</size>, <color=#C00000>colors</color> and <mono>fixed-width text</mono>.
Table	Analysis	Graph
Dose-response	Nonlinear fit	XY with curve
Three groups	One-way ANOVA	Scatter with asterisks
Links open with Ctrl+click: https://example.org";

impl Session {
    /// Creates a demo table from sample `sample` of `kind`.
    fn demo_table(
        &mut self,
        name: &str,
        kind: TableKind,
        sample: usize,
    ) -> EngineResult<(SheetId, Option<SheetId>)> {
        self.new_table(name, &NewTable { sample: Some(sample), ..NewTable::of(kind) })
    }

    /// Adds the XY dose-response and Column (one-way ANOVA + paired t test) demo sheets.
    fn add_demo_xy_and_column(&mut self) -> EngineResult<()> {
        let (dose, dose_graph) = self.demo_table("Dose-response", TableKind::XY, 0)?;
        self.add_analysis(
            "nonlin",
            dose,
            None,
            &[],
            &ParamSet::new().with("bands", ParamValue::Text("confidence".into())),
        )?;
        if let Some(g) = dose_graph {
            self.edit_graph(g, "Demo", |s| {
                s.title = "Agonist with and without antagonist".into();
                s.y_axis.title = "Response (%)".into();
            })?;
        }
        let (groups, groups_graph) = self.demo_table("Three groups", TableKind::Column, 0)?;
        let anova = self.add_analysis("anova1", groups, None, &[], &ParamSet::new())?;
        if let Some(g) = groups_graph {
            self.edit_graph(g, "Demo", |s| {
                s.title = "One-way ANOVA with Tukey comparisons".into();
                s.pairwise = Some(PairwiseSpec {
                    results: anova,
                    label: PairwiseLabel::Asterisks,
                    threshold: None,
                    font_size: 10.0,
                    line_width: 1.0,
                    hidden: Vec::new(),
                    prefix: "P = ".into(),
                    color: None,
                    offsets: Vec::new(),
                });
                s.error_kind = ErrorKind::Sem;
            })?;
            let bars = self.duplicate_sheet(g)?;
            self.edit_graph(bars, "Demo", |s| {
                s.set_kind(GraphKind::ColumnBar);
                s.title = "Compact letter display".into();
                s.pairwise = None;
                s.letters = Some(LettersSpec {
                    results: anova,
                    font_size: 11.0,
                    outside: false,
                    style: LetterCase::default(),
                });
            })?;
        }
        let (paired, paired_graph) = self.demo_table("Before-after", TableKind::Column, 1)?;
        self.add_analysis(
            "ttest",
            paired,
            None,
            &[],
            &ParamSet::new().with("design", ParamValue::Text("paired".into())),
        )?;
        if let Some(g) = paired_graph {
            self.edit_graph(g, "Demo", |s| {
                s.set_kind(GraphKind::ColumnBeforeAfter);
                s.title = "Paired measurements".into();
            })?;
        }
        Ok(())
    }

    /// Adds the Grouped, Survival, Parts-of-Whole, Multiple-Variables, Contingency and Nested
    /// demo sheets.
    fn add_demo_other_tables(&mut self) -> EngineResult<()> {
        let (grouped, grouped_graph) = self.demo_table("Two-way design", TableKind::Grouped, 0)?;
        self.add_analysis("anova2", grouped, None, &[], &ParamSet::new())?;
        if let Some(g) = grouped_graph {
            self.edit_graph(g, "Demo", |s| s.title = "Side-by-side bars (mean ± SD)".into())?;
        }
        let (surv, surv_graph) = self.demo_table("Survival", TableKind::Survival, 0)?;
        self.add_analysis("survival", surv, None, &[], &ParamSet::new())?;
        if let Some(g) = surv_graph {
            self.edit_graph(g, "Demo", |s| {
                s.title = "Kaplan-Meier".into();
                s.risk_table = Some(RiskTableSpec {
                    font_size: 9.0,
                    show_title: true,
                    color_rows: true,
                    separators: false,
                    border: false,
                });
            })?;
        }
        let (_, pie) = self.demo_table("Categories", TableKind::PartsOfWhole, 0)?;
        if let Some(g) = pie {
            self.edit_graph(g, "Demo", |s| {
                s.set_kind(GraphKind::Donut);
                s.title = "Proportions".into();
            })?;
        }
        let (mv, mv_graph) = self.demo_table("Clinical study", TableKind::MultipleVariables, 0)?;
        if let Some(g) = mv_graph {
            self.edit_graph(g, "Demo", |s| {
                s.title = "Bubble plot".into();
                s.bubble = BubbleSpec {
                    x: 2,
                    y: 1,
                    color: Some(3),
                    size: Some(0),
                    label: None,
                    ellipses: true,
                    ..Default::default()
                };
                s.x_axis.title = "Height (m)".into();
                s.y_axis.title = "Weight (kg)".into();
            })?;
        }
        self.add_analysis(
            "pca",
            mv,
            None,
            &[],
            &ParamSet::new().with("variables", ParamValue::Numbers(vec![0.0, 1.0, 2.0])),
        )?;
        self.demo_table("Contingency", TableKind::Contingency, 0)
            .and_then(|(c, _)| self.add_analysis("contingency", c, None, &[], &ParamSet::new()))?;
        self.demo_table("Nested", TableKind::Nested, 0)
            .and_then(|(n, _)| self.add_analysis("nested_t", n, None, &[], &ParamSet::new()))?;
        Ok(())
    }

    /// Adds the 2x2 layout and the formatted info sheet of the demonstration project.
    fn add_demo_layout_and_notes(&mut self) -> EngineResult<()> {
        let graphs: Vec<SheetId> = self.sheets(SheetKind::Graph).into_iter().take(4).collect();
        self.new_layout(&graphs, 2, 2, true)?;
        // Notes showing constants, rich text and web links.
        let info = self.new_info()?;
        self.modify("Demo", &[info], |p| {
            if let Some(i) = p.sheet_mut(info).and_then(Sheet::as_info_mut) {
                i.set_constant("Date", "2026-11-08");
                i.set_constant("Investigator", "Demonstration");
                i.set_constant("Method", "https://example.org/protocols/dose-response");
                i.notes = DEMO_NOTES.to_string();
                i.format.paragraph_indent = 0.25;
                i.format.line_spacing = 1.15;
                i.format.tab_spacing = 1.5;
            }
            if let Some(s) = p.sheet_mut(info) {
                s.name = "About this demo".into();
            }
            Ok(())
        })
    }

    /// Fills the project with a demonstration of every table type, typical analyses,
    /// annotated graphs and a layout (used by "Help › Demo project" and `variance-cli demo`).
    ///
    /// # Errors
    ///
    /// Propagates any [`super::EngineError`] raised while creating or analysing demo sheets.
    pub fn load_demo(&mut self) -> EngineResult<()> {
        self.add_demo_xy_and_column()?;
        self.add_demo_other_tables()?;
        self.add_demo_layout_and_notes()?;
        self.current = self.sheets(SheetKind::Graph).first().copied();
        Ok(())
    }
}
