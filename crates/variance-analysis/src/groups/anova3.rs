//! Three-way ANOVA: the rows and two groupings of the data sets, ordinary or with matched
//! values (a mixed model).

use super::{AnovaRow, f_cells, mc_test};
use crate::build::{ci, ci_label, num, p, stars, txt};
use crate::input::{Grouped, grouped};
use crate::spec::{ParamKind, ParamSpec, alpha_param, confidence_param, read_confidence};
use crate::{AnalysisInput, AnalysisResult, input_err};
use variance_core::results::{OutputTable, PlotComparison, ResultBook, ResultTab, ResultValue};
use variance_core::table::{DataTable, GridCol, TableKind, YFormat};
use variance_stats::descriptive::{mean, sd};
use variance_stats::glm::{FactorialObs, factorial_anova};
use variance_stats::multcomp::{self, Comparison, GroupStats, McTest};

// ------------------------------------------------------------------ three-way ANOVA
/// The options of the analysis *Three-Way ANOVA*.
#[expect(clippy::too_many_lines, reason = "a declarative schema, one entry per option")]
pub(super) fn anova3_params() -> Vec<ParamSpec> {
    vec![
        ParamSpec {
            help: "Data sets are arranged as levels of factor B nested in levels of factor C: B1C1, B2C1, B1C2, B2C2…",
            ..ParamSpec::new(
                "b_levels",
                "Number of levels of the data set factor B",
                "Model",
                ParamKind::Integer { default: 2, min: 2, max: 50 },
            )
        },
        ParamSpec::new(
            "interaction",
            "Fit the full model (all interactions)",
            "Model",
            ParamKind::Bool(true),
        ),
        ParamSpec {
            help: "A subject (or block) is identified by its row and its subcolumn, in the data sets that share the level of factor C.",
            ..ParamSpec::new(
                "rm_b",
                "Each subject is measured at every level of factor B (same row and subcolumn)",
                "RM Design",
                ParamKind::Bool(false),
            )
        },
        ParamSpec {
            help: "A subject (or block) is identified by its row and its subcolumn, in the data sets that share the level of factor B.",
            ..ParamSpec::new(
                "rm_c",
                "Each subject is measured at every level of factor C (same row and subcolumn)",
                "RM Design",
                ParamKind::Bool(false),
            )
        },
        ParamSpec {
            help: "The values stacked in a subcolumn of a data set come from the same subject.",
            ..ParamSpec::new(
                "rm_a",
                "Each subject is measured in every row (factor A)",
                "RM Design",
                ParamKind::Bool(false),
            )
        },
        ParamSpec::new("a_name", "Factor A (rows)", "Factor Names", ParamKind::Text("Factor A")),
        ParamSpec::new("b_name", "Factor B", "Factor Names", ParamKind::Text("Factor B")),
        ParamSpec::new("c_name", "Factor C", "Factor Names", ParamKind::Text("Factor C")),
        ParamSpec::new(
            "subject_name",
            "Name of the matched set (subject, block)",
            "Factor Names",
            ParamKind::Text("Subject"),
        ),
        ParamSpec::new(
            "comparisons",
            "Number of comparisons",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "none",
                options: &[
                    ("none", "No multiple comparisons"),
                    ("all", "Every pair of cells"),
                    (
                        "control",
                        "Compare the control cell mean (first row, first data set) with the other cell means",
                    ),
                    ("one_factor", "Pairs of cells differing in a single factor"),
                    ("below", "Each cell of row 1 against the cell below it"),
                    ("rows", "Every pair of row means"),
                    ("rows_control", "Each row mean against a control row"),
                ],
            },
        ),
        ParamSpec::new(
            "control_row",
            "Control row",
            "Multiple Comparisons",
            ParamKind::Integer { default: 1, min: 1, max: 10_000 },
        )
        .disabled_when(&[(
            "comparisons",
            &["none", "all", "control", "one_factor", "below", "rows"],
        )]),
        ParamSpec::new(
            "mc_test",
            "Test",
            "Multiple Comparisons",
            ParamKind::Choice {
                default: "tukey",
                options: &[
                    ("tukey", "Tukey"),
                    ("sidak", "Šídák"),
                    ("bonferroni", "Bonferroni"),
                    ("holm_sidak", "Holm-Šídák"),
                    ("hochberg", "Hochberg (step-up)"),
                    ("dunnett", "Dunnett (comparisons with a control)"),
                    ("fisher", "Fisher's LSD (no correction)"),
                    ("fdr_bky", "FDR, two-stage method (BKY)"),
                    ("fdr_bh", "FDR: Benjamini and Hochberg"),
                ],
            },
        )
        .disabled_when(&[("comparisons", &["none"])]),
        ParamSpec {
            help: "When one factor of the data sets has little effect, pooling its levels leaves a two-way design: the results then include a grouped table to analyze with a two-way ANOVA.",
            ..ParamSpec::new(
                "consolidate",
                "Combined table for a two-way ANOVA",
                "Consolidate",
                ParamKind::Choice {
                    default: "none",
                    options: &[
                        ("none", "Don't create a consolidated table"),
                        ("b", "Combine the levels of factor B (rows × factor C)"),
                        ("c", "Combine the levels of factor C (rows × factor B)"),
                    ],
                },
            )
        },
        confidence_param(),
        alpha_param(),
    ]
}

/// Three-way ANOVA with matched values: a mixed model with a random intercept for each
/// subject (matched set).
struct Matched3 {
    /// Tests of the terms: name, F, `DFn`, `DFd`, P value.
    pub(super) tests: Vec<(String, f64, f64, f64, f64)>,
    pub(super) model: variance_stats::mixed::MixedModel,
    /// Degrees of freedom of the effects that vary within subjects, and between subjects.
    pub(super) within_df: f64,
    pub(super) between_df: f64,
}

/// Fits the matched three-way design: the factors matched (`rm`: A, B, C) vary within each
/// subject, which is identified by the levels of the other factors and the subcolumn.
fn anova3_matched(
    input: &AnalysisInput<'_>,
    n_levels: &[usize; 3],
    names: &[String],
    interaction: bool,
    rm: [bool; 3],
) -> AnalysisResult<Matched3> {
    let t = input.table;
    let bl = n_levels[1];
    let rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            input.datasets.iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|s| s.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    let (mut levels, mut y, mut keys) = (Vec::new(), Vec::new(), Vec::new());
    for (ri, &r) in rows.iter().enumerate() {
        for (di, &d) in input.datasets.iter().enumerate() {
            for (s, col) in t.datasets[d].subcolumns.iter().enumerate() {
                let Some(v) = col.get(r).and_then(variance_core::Cell::num) else { continue };
                let lv = [ri, di % bl, di / bl];
                let mut key = [usize::MAX, usize::MAX, usize::MAX, s];
                for f in 0..3 {
                    if !rm[f] {
                        key[f] = lv[f];
                    }
                }
                levels.push(lv.to_vec());
                y.push(v);
                keys.push(key);
            }
        }
    }
    let mut ids = keys.clone();
    ids.sort_unstable();
    ids.dedup();
    let subject: Vec<usize> = keys.iter().map(|k| ids.binary_search(k).unwrap_or(0)).collect();
    let variance_stats::glm::FactorialDesign { terms, rows: x, columns: ranges } =
        variance_stats::glm::factorial_design(n_levels, &levels, interaction);
    let model = variance_stats::mixed::fit_random_intercept(&y, &x, &subject)?;
    let between = |term: &[usize]| term.iter().all(|&f| !rm[f]);
    let width = |pick: bool| -> usize {
        terms.iter().zip(&ranges).filter(|(t, _)| between(t) == pick).map(|(_, r)| r.len()).sum()
    };
    let within_df = model.n as f64 - model.subjects as f64 - width(false) as f64;
    let between_df = model.subjects as f64 - 1.0 - width(true) as f64;
    let mut tests = Vec::new();
    for (term, range) in terms.iter().zip(&ranges).rev() {
        let name = term.iter().map(|&f| names[f].as_str()).collect::<Vec<_>>().join(" × ");
        let df2 = if between(term) { between_df } else { within_df };
        if df2 < 1.0 {
            return Err(input_err(
                "too few subjects (matched sets) or values to test every effect of this design",
            ));
        }
        let (f, df1) = model.wald_f(&range.clone().collect::<Vec<_>>())?;
        tests.push((name, f, df1, df2, variance_stats::dist::f_sf(f, df1, df2)));
    }
    Ok(Matched3 { tests, model, within_df, between_df })
}

/// Runs the analysis *Three-Way ANOVA*.
pub(super) fn run_anova3(input: &AnalysisInput<'_>) -> AnalysisResult<ResultBook> {
    let design = ThreeWay::read(input)?;
    let mut tab = ResultTab::new(
        "ANOVA table",
        vec![
            "SS".into(),
            "DF".into(),
            "MS".into(),
            "F".into(),
            "DFd".into(),
            "P value".into(),
            "Summary".into(),
            "Share of the total variation (%)".into(),
        ],
    );
    let (mse, df_err, matched) = if design.rm.iter().any(|&m| m) {
        let m =
            anova3_matched(input, &design.n_levels, &design.names, design.interaction, design.rm)?;
        design.matched_rows(&m, &mut tab);
        let (mse, df_err) = (m.model.sigma2, m.within_df);
        (mse, df_err, Some(m))
    } else {
        let (mse, df_err) = design.ordinary_rows(&mut tab)?;
        (mse, df_err, None)
    };
    let factor_names: Vec<&str> = design.names.iter().map(String::as_str).collect();
    let story =
        crate::narrative::factorial_anova(&tab, input.params, &factor_names, design.interaction);
    let mut book = ResultBook::default();
    book.tabs.push(tab);
    let g = &design.g;
    let mut means = ResultTab::new("Cell means", g.cols.clone());
    for (r, name) in g.rows.iter().enumerate() {
        means.row(name.clone(), g.cells[r].iter().map(|c| num(mean(c))).collect());
    }
    book.tabs.push(means);
    let scheme = input.params.str("comparisons", "none");
    if scheme != "none" {
        design.multiple_comparisons(scheme, matched.as_ref(), mse, df_err, &mut book);
    }
    if let Some(combined) = design.combined_data() {
        book.outputs.push(combined);
    }
    book.tabs.extend(story);
    Ok(book)
}

/// A three-way design: factor A in the rows, factors B and C in the data sets (`bl` levels
/// of B in each group of data sets, one group per level of C).
struct ThreeWay<'a> {
    input: &'a AnalysisInput<'a>,
    g: Grouped,
    /// Levels of B (the data sets of one level of C).
    bl: usize,
    /// Names of the three factors.
    names: Vec<String>,
    interaction: bool,
    /// Which factors are matched (vary within each subject).
    rm: [bool; 3],
    /// Levels of A, B and C.
    n_levels: [usize; 3],
    conf: f64,
    alpha: f64,
}

impl<'a> ThreeWay<'a> {
    /// Reads the three factors from the layout of the table and the options; fails when the data
    /// sets do not form complete levels.
    fn read(input: &'a AnalysisInput<'a>) -> AnalysisResult<Self> {
        let conf = read_confidence(input.params);
        let alpha = input.params.f64("alpha", 0.05);
        let g = grouped(input.table, &input.datasets);
        let bl = input.params.usize("b_levels", 2).max(2);
        if g.cols.len() < bl * 2 || !g.cols.len().is_multiple_of(bl) {
            return Err(input_err(format!(
                "three-way ANOVA needs a multiple of {bl} data sets (at least {})",
                bl * 2
            )));
        }
        if g.rows.len() < 2 {
            return Err(input_err("three-way ANOVA needs at least two rows (levels of factor A)"));
        }
        let cl = g.cols.len() / bl;
        let names = vec![
            input.params.str("a_name", "Factor A").to_string(),
            input.params.str("b_name", "Factor B").to_string(),
            input.params.str("c_name", "Factor C").to_string(),
        ];
        let rm = [
            input.params.bool("rm_a", false),
            input.params.bool("rm_b", false),
            input.params.bool("rm_c", false),
        ];
        let n_levels = [g.rows.len(), bl, cl];
        Ok(ThreeWay {
            input,
            g,
            bl,
            names,
            interaction: input.params.bool("interaction", true),
            rm,
            n_levels,
            conf,
            alpha,
        })
    }

    /// The tests of a matched design (mixed model), its random effects and the effectiveness
    /// of the matching.
    fn matched_rows(&self, m: &Matched3, tab: &mut ResultTab) {
        for (source, f, df1, df2, pv) in &m.tests {
            let [fc, dfd] = f_cells(*f, *df2);
            tab.row(
                source.clone(),
                vec![
                    ResultValue::Empty,
                    num(*df1),
                    ResultValue::Empty,
                    fc,
                    dfd,
                    p(*pv),
                    stars(*pv),
                    ResultValue::Empty,
                ],
            );
        }
        let subject = self.input.params.str("subject_name", "Subject");
        tab.row(
            "Mixed-effects model (REML)",
            vec![txt(format!(
                "{} matched sets ({subject}), {} values",
                m.model.subjects, m.model.n
            ))],
        );
        tab.header("Random effects");
        tab.row(format!("SD of {subject}"), vec![num(m.model.sigma2_subject.sqrt())]);
        tab.row("SD of the residual", vec![num(m.model.sigma2.sqrt())]);
        let (chi, pl) = m.model.subject_lrt();
        tab.header("Effectiveness of the matching");
        tab.row("Chi-square (likelihood ratio)", vec![num(chi)]);
        tab.row("P value", vec![p(pl)]);
    }

    /// Ordinary three-way ANOVA (Type III sums of squares): fills the ANOVA table and returns
    /// the mean square and the degrees of freedom of the residual.
    fn ordinary_rows(&self, tab: &mut ResultTab) -> AnalysisResult<(f64, f64)> {
        let (g, bl) = (&self.g, self.bl);
        let mut obs = Vec::new();
        for (r, row) in g.cells.iter().enumerate() {
            for (d, cell) in row.iter().enumerate() {
                for &y in cell {
                    obs.push(FactorialObs { levels: vec![r, d % bl, d / bl], y });
                }
            }
        }
        let a = factorial_anova(&self.n_levels, &self.names, &obs, self.interaction)?;
        for tm in a.terms.iter().rev() {
            let (n, c) = AnovaRow {
                name: &tm.name,
                ss: tm.ss,
                df: tm.df,
                ms: tm.ms,
                f: tm.f,
                dfd: a.df_residual,
                p: tm.p,
            }
            .cells(a.ss_total);
            tab.row(n, c);
        }
        tab.row("Residual", vec![num(a.ss_residual), num(a.df_residual), num(a.ms_residual)]);
        tab.row("Total", vec![num(a.ss_total), num(a.n as f64 - 1.0)]);
        Ok((a.ms_residual, a.df_residual))
    }

    /// Levels of the three factors of a cell of the table (row × data set), numbered row by
    /// row.
    fn level_of(&self, gi: usize) -> [usize; 3] {
        let ncols = self.g.cols.len();
        let (r, d) = (gi / ncols, gi % ncols);
        [r, d % self.bl, d / self.bl]
    }

    /// The multiple comparisons of the scheme chosen: rows (pooling the data sets) or cells,
    /// all pairs, against a control, one factor at a time, or each cell with the one below.
    /// With matched factors, the contrasts are estimated by the mixed model.
    fn multiple_comparisons(
        &self,
        scheme: &str,
        matched: Option<&Matched3>,
        mse: f64,
        df_err: f64,
        book: &mut ResultBook,
    ) {
        let (g, input, conf, alpha) = (&self.g, self.input, self.conf, self.alpha);
        let (nrows, ncols) = (g.rows.len(), g.cols.len());
        let by_rows = matches!(scheme, "rows" | "rows_control");
        let k = if by_rows { nrows } else { nrows * ncols };
        let control_row = input.params.usize("control_row", 1).clamp(1, nrows) - 1;
        let pairs: Vec<(usize, usize)> = match scheme {
            "all" | "rows" => multcomp::all_pairs(k),
            "control" => multcomp::vs_control(k, 0),
            "one_factor" => multcomp::all_pairs(k)
                .into_iter()
                .filter(|&(i, j)| {
                    let (a, b) = (self.level_of(i), self.level_of(j));
                    (0..3).filter(|&f| a[f] != b[f]).count() == 1
                })
                .collect(),
            "below" => (0..ncols).map(|d| (d, ncols + d)).collect(),
            _ => multcomp::vs_control(k, control_row),
        };
        let mut test = mc_test(input.params.str("mc_test", "tukey"));
        if test == McTest::Dunnett && !matches!(scheme, "control" | "rows_control") {
            test = McTest::Sidak;
        }
        let values = |gi: usize| -> Vec<f64> {
            if by_rows {
                g.cells[gi].iter().flatten().copied().collect()
            } else {
                g.cells[gi / ncols][gi % ncols].clone()
            }
        };
        let filled: Vec<bool> = (0..k).map(|gi| !values(gi).is_empty()).collect();
        let pairs: Vec<(usize, usize)> =
            pairs.into_iter().filter(|&(i, j)| filled[i] && filled[j]).collect();
        // The family compares only the means that appear in its pairs (the k of Tukey's test):
        // with "below", the cells of the first two rows, not every cell of the table.
        let mut used: Vec<usize> = pairs.iter().flat_map(|&(i, j)| [i, j]).collect();
        used.sort_unstable();
        used.dedup();
        let local = |g: usize| used.binary_search(&g).unwrap_or(0);
        let local_pairs: Vec<(usize, usize)> =
            pairs.iter().map(|&(i, j)| (local(i), local(j))).collect();
        let mut comps = match matched {
            None => {
                // Means of the values minus a common value (see the two-way ANOVA).
                let shift0 = (0..k).flat_map(&values).next().unwrap_or(0.0);
                let stats: Vec<GroupStats> = used
                    .iter()
                    .map(|&gi| {
                        let v: Vec<f64> = values(gi).iter().map(|x| x - shift0).collect();
                        GroupStats { mean: mean(&v), n: v.len() as f64, variance: sd(&v).powi(2) }
                    })
                    .collect();
                multcomp::compare(&stats, &local_pairs, mse, df_err, test, alpha, conf)
            }
            Some(m) => {
                let estimates: Vec<(usize, usize, f64, f64, f64)> = pairs
                    .iter()
                    .map(|&(i, j)| {
                        let (diff, se, df) = self.contrast(m, by_rows, i, j);
                        (local(i), local(j), diff, se, df)
                    })
                    .collect();
                multcomp::compare_contrasts(&estimates, used.len(), test, alpha, conf)
            }
        };
        for c in &mut comps {
            c.i = used[c.i];
            c.j = used[c.j];
        }
        if comps.is_empty() {
            return;
        }
        let ct = self.comparisons_tab(&comps, test, by_rows, matched.is_some(), book);
        book.tabs.push(ct);
    }

    /// Name of row `gi` (comparisons of rows) or of cell `gi` ("row:data set").
    fn group_name(&self, by_rows: bool, gi: usize) -> String {
        let (g, ncols) = (&self.g, self.g.cols.len());
        if by_rows {
            g.rows[gi].clone()
        } else {
            format!("{}:{}", g.rows[gi / ncols], g.cols[gi % ncols])
        }
    }

    /// The tab of the multiple comparisons; the comparisons within a row also go to the
    /// graphs (pairwise comparison marks).
    fn comparisons_tab(
        &self,
        comps: &[Comparison],
        test: McTest,
        by_rows: bool,
        from_mixed_model: bool,
        book: &mut ResultBook,
    ) -> ResultTab {
        let (input, conf, ncols) = (self.input, self.conf, self.g.cols.len());
        let mut ct = ResultTab::new(
            "Multiple comparisons",
            vec![
                "Mean Diff.".into(),
                ci_label(conf),
                "Significant?".into(),
                "Summary".into(),
                "Adjusted P Value".into(),
            ],
        );
        ct.row(format!("{} multiple comparisons test", test.label()), vec![]);
        if from_mixed_model {
            ct.row("Standard errors from the mixed model", vec![]);
        }
        for c in comps {
            ct.row(
                format!("{} vs. {}", self.group_name(by_rows, c.i), self.group_name(by_rows, c.j)),
                vec![
                    num(c.diff),
                    c.ci.map_or(ResultValue::Empty, ci),
                    txt(if c.significant { "Yes" } else { "No" }),
                    stars(c.p_adjusted),
                    p(c.p_adjusted),
                ],
            );
            // Comparisons within a row can be drawn on a grouped graph.
            if !by_rows && c.i / ncols == c.j / ncols {
                book.comparisons.push(PlotComparison {
                    a: input.datasets[c.i % ncols],
                    b: input.datasets[c.j % ncols],
                    row: Some(c.i / ncols),
                    p: c.p_adjusted,
                });
            }
        }
        ct
    }

    /// Contrast of the cell (or row) means `i` and `j` estimated by the mixed model: the
    /// difference, its standard error, and the degrees of freedom (within subjects when the
    /// two means differ only in matched factors).
    fn contrast(&self, m: &Matched3, by_rows: bool, i: usize, j: usize) -> (f64, f64, f64) {
        let (bl, ncols) = (self.bl, self.g.cols.len());
        let design = |gi: usize| -> Vec<f64> {
            let cells: Vec<Vec<usize>> = if by_rows {
                (0..ncols).map(|d| vec![gi, d % bl, d / bl]).collect()
            } else {
                vec![self.level_of(gi).to_vec()]
            };
            let rows =
                variance_stats::glm::factorial_design(&self.n_levels, &cells, self.interaction)
                    .rows;
            let width = rows.first().map_or(0, Vec::len);
            (0..width).map(|c| rows.iter().map(|r| r[c]).sum::<f64>() / rows.len() as f64).collect()
        };
        let l: Vec<f64> = design(i).iter().zip(design(j)).map(|(a, b)| a - b).collect();
        let diff: f64 = l.iter().zip(&m.model.beta).map(|(a, b)| a * b).sum();
        let mut var = 0.0;
        for (a, la) in l.iter().enumerate() {
            for (b, lb) in l.iter().enumerate() {
                var += la * m.model.cov_beta[(a, b)] * lb;
            }
        }
        let within = if by_rows {
            self.rm[0]
        } else {
            let (a, b) = (self.level_of(i), self.level_of(j));
            (0..3).all(|f| a[f] == b[f] || self.rm[f])
        };
        let df = if within { m.within_df } else { m.between_df };
        (diff, var.max(0.0).sqrt(), df)
    }

    /// The data with the levels of factor B (or C) combined, as a grouped table for a
    /// two-way ANOVA; `None` unless asked for.
    fn combined_data(&self) -> Option<OutputTable> {
        let consolidate = self.input.params.str("consolidate", "none");
        if consolidate == "none" {
            return None;
        }
        let (g, bl, cl) = (&self.g, self.bl, self.n_levels[2]);
        let combine_b = consolidate == "b";
        let keep = if combine_b { cl } else { bl };
        let members: Vec<Vec<usize>> = (0..keep)
            .map(|k| {
                (0..g.cols.len())
                    .filter(|&d| if combine_b { d / bl == k } else { d % bl == k })
                    .collect()
            })
            .collect();
        let max_n = members
            .iter()
            .flat_map(|m| {
                g.cells.iter().map(move |row| m.iter().map(|&d| row[d].len()).sum::<usize>())
            })
            .max()
            .unwrap_or(1)
            .max(1);
        let mut table =
            DataTable::new(TableKind::Grouped, YFormat::Replicates, max_n, 0, g.rows.len());
        table.row_titles = g.rows.clone();
        for (k, m) in members.iter().enumerate() {
            let title = m.iter().map(|&d| g.cols[d].as_str()).collect::<Vec<_>>().join(" + ");
            table.push_dataset(&title);
            for (r, row) in g.cells.iter().enumerate() {
                let values: Vec<f64> = m.iter().flat_map(|&d| row[d].iter().copied()).collect();
                for (s, v) in values.iter().enumerate() {
                    table.set_number(GridCol::Y(k, s), r, *v);
                }
            }
        }
        Some(OutputTable { name: "Combined data".into(), table })
    }
}
