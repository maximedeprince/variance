//! Tools: the statistical calculators, character maps and the built-in short guides.

use crate::app::App;
use crate::i18n::{tr, tr_args};
use eframe::egui;
use variance_engine::core::graph::Annotation;
use variance_engine::render::Tag;
use variance_engine::stats::Tail;
use variance_engine::stats::descriptive::{SummaryData, describe};
use variance_engine::stats::dist::{ChiSquared, Continuous, FisherF, StudentT};
use variance_engine::stats::power::{
    PowerDesign, anova_power, anova_sample_size, correlation_power, correlation_sample_size,
    proportions_power, proportions_sample_size, survival_events_needed, survival_power,
    t_test_power, t_test_sample_size,
};
use variance_engine::stats::proportion::{ProportionCi, proportion_ci};

/// Calculators of the Calculators window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Calc {
    /// P value from t, F, χ², z or r.
    #[default]
    PValue,
    /// Critical values.
    Critical,
    /// Descriptive statistics of pasted values.
    Describe,
    /// Confidence interval of a mean from summary data.
    MeanCi,
    /// Confidence interval of a proportion.
    ProportionCi,
    /// Unpaired t test from summary data.
    TTest,
    /// 2×2 contingency table.
    Contingency,
    /// Power and sample size of a t test.
    Power,
}

impl Calc {
    /// All calculator modes in sidebar display order.
    const ALL: [Calc; 8] = [
        Calc::PValue,
        Calc::Critical,
        Calc::Describe,
        Calc::MeanCi,
        Calc::ProportionCi,
        Calc::TTest,
        Calc::Contingency,
        Calc::Power,
    ];

    /// Sidebar label for a calculator mode.
    fn label(self) -> &'static str {
        match self {
            Calc::PValue => "P value from a statistic",
            Calc::Critical => "Critical values",
            Calc::Describe => "Descriptive statistics",
            Calc::MeanCi => "CI of a mean",
            Calc::ProportionCi => "CI of a proportion",
            Calc::TTest => "t test from mean, SD, n",
            Calc::Contingency => "2×2 table (Fisher, RR, OR)",
            Calc::Power => "Power and sample size",
        }
    }
}

/// State of the Calculators window.
pub struct Calculators {
    /// Currently selected calculator tab.
    pub(super) calc: Calc,
    /// Statistic family index (`0` z, `1` t, `2` F, `3` chi-square).
    statistic: usize,
    /// Test statistic value for P-value lookup.
    value: f64,
    /// Primary (numerator) degrees of freedom.
    df1: f64,
    /// Secondary (denominator) degrees of freedom for F distributions.
    df2: f64,
    /// Significance threshold α for critical values and power calculations.
    alpha: f64,
    /// Raw space/newline-separated numbers for the outlier detector.
    values: String,
    /// Sample mean for the confidence-interval calculator.
    mean: f64,
    /// Sample standard deviation for the confidence-interval and power calculators.
    sd: f64,
    /// Sample size `n` for confidence-interval calculations.
    n: f64,
    /// Confidence level in percent (e.g., `95.0`).
    confidence: f64,
    /// Number of observed successes for binomial/proportion intervals.
    successes: f64,
    /// Number of total trials for binomial/proportion intervals.
    trials: f64,
    /// Two summary groups `(mean, sd, n)` for the quick t-test calculator.
    groups: [(f64, f64, f64); 2],
    /// Use Welch's unequal-variance t test instead of Student's pooled-variance test.
    welch: bool,
    /// Four cell counts `[a, b, c, d]` for the 2×2 contingency calculator.
    cells: [f64; 4],
    /// Power: difference to detect and target power (%).
    effect: f64,
    /// Desired statistical power in percent (e.g., `80.0`).
    power: f64,
    /// 0: two groups (t), 1: paired (t), 2: two proportions, 3: one-way ANOVA, 4: correlation,
    /// 5: survival (log-rank).
    power_design: u8,
    /// First group proportion for two-proportion power calculation.
    p1: f64,
    /// Second group proportion for two-proportion power calculation.
    p2: f64,
    /// Number of groups for one-way ANOVA power calculation.
    anova_groups: usize,
    /// Cohen's f effect size for one-way ANOVA power calculation.
    anova_f: f64,
    /// Target correlation r for correlation power calculation.
    corr_r: f64,
    /// Target hazard ratio for log-rank survival power calculation.
    surv_hr: f64,
    /// Expected proportion of subjects with an event (to convert events to total sample size).
    surv_event_rate: f64,
    /// Allocation fraction in group 1 for log-rank survival power (0.5 = equal groups).
    surv_alloc: f64,
}

impl Default for Calculators {
    fn default() -> Self {
        Self {
            calc: Calc::PValue,
            statistic: 0,
            value: 2.0,
            df1: 10.0,
            df2: 20.0,
            alpha: 0.05,
            values: "12.1 13.4 11.8 14.2 12.9 13.7".into(),
            mean: 100.0,
            sd: 15.0,
            n: 20.0,
            confidence: 95.0,
            successes: 17.0,
            trials: 50.0,
            groups: [(10.0, 2.0, 12.0), (12.0, 2.5, 12.0)],
            welch: false,
            cells: [15.0, 85.0, 32.0, 68.0],
            effect: 10.0,
            power: 80.0,
            power_design: 0,
            p1: 0.15,
            p2: 0.32,
            anova_groups: 3,
            anova_f: 0.25,
            corr_r: 0.30,
            surv_hr: 0.70,
            surv_event_rate: 0.60,
            surv_alloc: 0.50,
        }
    }
}

/// Formats a numeric calculator output to 5 significant digits.
fn fmt(v: f64) -> String {
    variance_engine::core::format::format_sig(v, 5)
}

/// Formats a calculator P value using the detailed style.
fn fmt_p(p: f64) -> String {
    variance_engine::core::format::format_p(p, variance_engine::core::format::PValueStyle::Detailed)
}

/// "P = 0.0123" or "P < 0.000001", in the same style.
fn p_equals(p: f64) -> String {
    use variance_engine::core::format::{PValueStyle, format_p_after};
    format_p_after("P = ", p, PValueStyle::Detailed)
}

/// Adds a labeled floating-point input row to a two-column grid.
fn num(ui: &mut egui::Ui, label: &str, v: &mut f64) {
    ui.label(tr(label));
    ui.add(egui::DragValue::new(v).speed(0.1));
    ui.end_row();
}

/// Draws the Calculators window; returns `false` when closed.
pub(super) fn calculators(ctx: &egui::Context, st: &mut Calculators) -> bool {
    let mut open = true;
    crate::theme::dialog("Calculators").default_width(520.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(170.0);
                for c in Calc::ALL {
                    if ui.selectable_label(st.calc == c, tr(c.label())).clicked() {
                        st.calc = c;
                    }
                }
            });
            ui.separator();
            ui.vertical(|ui| match st.calc {
                Calc::PValue => calc_p_value(ui, st),
                Calc::Critical => calc_critical(ui, st),
                Calc::Describe => calc_describe(ui, st),
                Calc::MeanCi => calc_mean_ci(ui, st),
                Calc::ProportionCi => calc_proportion_ci(ui, st),
                Calc::Power => calc_power(ui, st),
                Calc::TTest => calc_ttest(ui, st),
                Calc::Contingency => calc_contingency(ui, st),
            });
        });
    });
    open
}

/// P-value calculator from `t`, `F`, `χ²`, `z`, or correlation `r`.
fn calc_p_value(ui: &mut egui::Ui, st: &mut Calculators) {
    ui.horizontal(|ui| {
        for (i, name) in ["t", "F", "χ²", "z", "r"].iter().enumerate() {
            ui.radio_value(&mut st.statistic, i, *name);
        }
    });
    egui::Grid::new("qc_p").num_columns(2).show(ui, |ui| {
        num(ui, "Value", &mut st.value);
        match st.statistic {
            0 | 2 => num(ui, "Degrees of freedom", &mut st.df1),
            1 => {
                num(ui, "DF numerator", &mut st.df1);
                num(ui, "DF denominator", &mut st.df2);
            }
            4 => num(ui, "Number of XY pairs (n)", &mut st.df1),
            _ => {}
        }
    });
    ui.separator();
    let (one, two) = match st.statistic {
        0 => {
            let p1 = StudentT::new(st.df1.max(1e-9)).sf(st.value.abs());
            (p1, (2.0 * p1).min(1.0))
        }
        1 => {
            let p = FisherF::new(st.df1.max(1e-9), st.df2.max(1e-9)).sf(st.value);
            (p, p)
        }
        2 => {
            let p = ChiSquared::new(st.df1.max(1e-9)).sf(st.value);
            (p, p)
        }
        3 => {
            let p1 = variance_engine::stats::special::norm_sf(st.value.abs());
            (p1, (2.0 * p1).min(1.0))
        }
        _ => {
            let (r, n) = (st.value.clamp(-0.999_999, 0.999_999), st.df1);
            let t = r * ((n - 2.0) / (1.0 - r * r)).sqrt();
            let p1 = StudentT::new((n - 2.0).max(1e-9)).sf(t.abs());
            (p1, (2.0 * p1).min(1.0))
        }
    };
    if matches!(st.statistic, 1 | 2) {
        ui.label(tr_args("P value (upper tail): {}", &[&fmt_p(one)]));
    } else {
        ui.label(tr_args("Two-tailed P value: {}", &[&fmt_p(two)]));
        ui.label(tr_args("One-tailed P value: {}", &[&fmt_p(one)]));
    }
}

/// Critical value calculator for normal, t, chi-squared, and F distributions.
fn calc_critical(ui: &mut egui::Ui, st: &mut Calculators) {
    egui::Grid::new("qc_crit").num_columns(2).show(ui, |ui| {
        num(ui, "Alpha (two-tailed for t and z)", &mut st.alpha);
        num(ui, "Degrees of freedom", &mut st.df1);
        num(ui, "DF denominator (F)", &mut st.df2);
    });
    let a = st.alpha.clamp(1e-12, 0.999);
    let df = st.df1.max(1e-9);
    ui.separator();
    ui.label(format!("z: ±{}", fmt(variance_engine::stats::special::norm_quantile(1.0 - a / 2.0))));
    ui.label(tr_args(
        "t ({} df): ±{}",
        &[&fmt(df), &fmt(StudentT::new(df).quantile(1.0 - a / 2.0))],
    ));
    ui.label(tr_args("χ² ({} df): {}", &[&fmt(df), &fmt(ChiSquared::new(df).quantile(1.0 - a))]));
    ui.label(tr_args(
        "F ({}, {} df): {}",
        &[&fmt(df), &fmt(st.df2), &fmt(FisherF::new(df, st.df2.max(1e-9)).quantile(1.0 - a))],
    ));
}

/// Descriptive statistics calculator over pasted whitespace/comma-separated numbers.
fn calc_describe(ui: &mut egui::Ui, st: &mut Calculators) {
    ui.label(tr("Values (separated by spaces, commas, tabs or new lines):"));
    ui.add(egui::TextEdit::multiline(&mut st.values).desired_rows(5).desired_width(300.0));
    let v: Vec<f64> = st
        .values
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter_map(variance_engine::core::table::parse_number)
        .collect();
    ui.separator();
    match describe(&v, st.confidence / 100.0) {
        Ok(d) => {
            egui::Grid::new("qc_desc").num_columns(2).striped(true).show(ui, |ui| {
                for (k, val) in [
                    ("N", d.n as f64),
                    ("Mean", d.mean),
                    ("SD", d.sd),
                    ("SEM", d.sem),
                    ("Median", d.median),
                    ("Minimum", d.min),
                    ("Maximum", d.max),
                    ("Geometric mean", d.geo_mean),
                ] {
                    ui.label(tr(k));
                    ui.label(fmt(val));
                    ui.end_row();
                }
                if let Some(ci) = d.ci_mean {
                    ui.label(tr_args("{}% CI of the mean", &[&st.confidence]));
                    ui.label(tr_args("{} to {}", &[&fmt(ci.lower), &fmt(ci.upper)]));
                    ui.end_row();
                }
            });
        }
        Err(e) => {
            ui.label(e.to_string());
        }
    }
}

/// Confidence interval of a mean from summary mean, SD, and sample size.
fn calc_mean_ci(ui: &mut egui::Ui, st: &mut Calculators) {
    egui::Grid::new("qc_mean").num_columns(2).show(ui, |ui| {
        num(ui, "Mean", &mut st.mean);
        num(ui, "SD", &mut st.sd);
        num(ui, "n", &mut st.n);
        num(ui, "Confidence level (%)", &mut st.confidence);
    });
    ui.separator();
    if st.n >= 2.0 {
        let sem = st.sd / st.n.sqrt();
        let t = StudentT::new(st.n - 1.0).quantile(0.5 + st.confidence.clamp(1.0, 99.99) / 200.0);
        ui.label(tr_args("SEM: {}", &[&fmt(sem)]));
        ui.label(tr_args(
            "{}% CI: {} to {}",
            &[&st.confidence, &fmt(st.mean - t * sem), &fmt(st.mean + t * sem)],
        ));
        ui.label(tr_args("Margin of error: ±{}", &[&fmt(t * sem)]));
    } else {
        ui.label(tr("n must be at least 2."));
    }
}

/// Confidence interval of a binomial proportion (Wilson, Clopper-Pearson, Wald).
fn calc_proportion_ci(ui: &mut egui::Ui, st: &mut Calculators) {
    egui::Grid::new("qc_prop").num_columns(2).show(ui, |ui| {
        num(ui, "Successes", &mut st.successes);
        num(ui, "Trials", &mut st.trials);
        num(ui, "Confidence level (%)", &mut st.confidence);
    });
    ui.separator();
    if st.trials > 0.0 && st.successes >= 0.0 && st.successes <= st.trials {
        let c = st.confidence.clamp(1.0, 99.99) / 100.0;
        ui.label(tr_args("Proportion: {}", &[&fmt(st.successes / st.trials)]));
        for (name, m) in [
            ("Wilson score", ProportionCi::WilsonBrown),
            ("Clopper-Pearson (exact)", ProportionCi::ClopperPearson),
            ("Wald", ProportionCi::Wald),
        ] {
            let ci = proportion_ci(st.successes, st.trials, c, m);
            ui.label(tr_args("{}: {} to {}", &[&tr(name), &fmt(ci.lower), &fmt(ci.upper)]));
        }
    } else {
        ui.label(tr("Enter 0 ≤ successes ≤ trials."));
    }
}

/// Power and sample-size calculator (t tests, two proportions, one-way ANOVA, correlation,
/// and log-rank survival).
fn calc_power(ui: &mut egui::Ui, st: &mut Calculators) {
    ui.horizontal_wrapped(|ui| {
        for (idx, label) in [
            (0, "Two independent groups (t)"),
            (1, "Paired data (t)"),
            (2, "Two proportions"),
            (3, "One-way ANOVA"),
            (4, "Correlation (r)"),
            (5, "Survival (log-rank)"),
        ] {
            ui.radio_value(&mut st.power_design, idx, tr(label));
        }
    });
    calc_power_inputs(ui, st);
    ui.separator();
    calc_power_results(ui, st);
}

/// Parameter grid for the power and sample-size calculator.
fn calc_power_inputs(ui: &mut egui::Ui, st: &mut Calculators) {
    let row = |ui: &mut egui::Ui,
               label: &str,
               v: &mut f64,
               spd: f64,
               r: std::ops::RangeInclusive<f64>| {
        ui.label(tr(label));
        ui.add(egui::DragValue::new(v).speed(spd).range(r));
        ui.end_row();
    };
    egui::Grid::new("qc_power").num_columns(2).show(ui, |ui| {
        match st.power_design {
            2 => {
                row(ui, "Proportion in group 1", &mut st.p1, 0.005, 0.0..=1.0);
                row(ui, "Proportion in group 2", &mut st.p2, 0.005, 0.0..=1.0);
            }
            3 => {
                ui.label(tr("Number of groups (k)"));
                ui.add(egui::DragValue::new(&mut st.anova_groups).speed(1).range(2..=100));
                ui.end_row();
                row(ui, "Effect size (Cohen's f)", &mut st.anova_f, 0.01, 0.0..=10.0);
            }
            4 => row(ui, "Correlation to detect (r)", &mut st.corr_r, 0.01, -0.999..=0.999),
            5 => {
                row(ui, "Hazard ratio (HR)", &mut st.surv_hr, 0.01, 0.01..=100.0);
                row(ui, "Group 1 share (0.5 = equal)", &mut st.surv_alloc, 0.01, 0.05..=0.95);
                row(ui, "Expected event probability", &mut st.surv_event_rate, 0.01, 0.01..=1.0);
            }
            _ => {
                ui.label(tr("Difference to detect (Δ)"));
                ui.add(egui::DragValue::new(&mut st.effect).speed(0.1));
                ui.end_row();
                let sd_lbl =
                    if st.power_design == 1 { "SD of the differences" } else { "SD in each group" };
                row(ui, sd_lbl, &mut st.sd, 0.1, 1e-9..=1e300);
            }
        }
        row(ui, "Alpha (two-tailed)", &mut st.alpha, 0.001, 0.0001..=0.5);
        let (n_label, min_n) = match st.power_design {
            1 => ("Number of pairs", 2.0),
            4 => ("Number of subjects (n)", 4.0),
            5 => ("Total events (D)", 1.0),
            _ => ("n per group", 2.0),
        };
        row(ui, n_label, &mut st.n, 1.0, min_n..=1e7);
        row(ui, "Target power (%)", &mut st.power, 0.5, 1.0..=99.9);
    });
}

/// Output summary for the power and sample-size calculator.
fn calc_power_results(ui: &mut egui::Ui, st: &Calculators) {
    let (n, target) = (st.n.round(), st.power / 100.0);
    let (pw, needed, unit, total_mult, note) = match st.power_design {
        2 => (
            proportions_power(st.p1, st.p2, n, st.alpha),
            proportions_sample_size(st.p1, st.p2, st.alpha, target),
            "per group",
            2_u64,
            "Two-tailed comparison of two proportions (chi-square or z test), normal approximation without continuity correction (Fleiss).",
        ),
        3 => (
            anova_power(st.anova_groups, st.anova_f, n, st.alpha),
            anova_sample_size(st.anova_groups, st.anova_f, st.alpha, target),
            "per group",
            st.anova_groups as u64,
            "Exact power of a balanced one-way ANOVA (noncentral F distribution; Cohen's f ≈ 0.10 small, 0.25 medium, 0.40 large).",
        ),
        4 => (
            correlation_power(st.corr_r, n, st.alpha),
            correlation_sample_size(st.corr_r, st.alpha, target),
            "subjects",
            1_u64,
            "Two-tailed test of Pearson correlation ρ = 0 (Fisher arctanh approximation with bias correction).",
        ),
        5 => (
            survival_power(st.surv_hr, n, st.surv_alloc, st.alpha),
            survival_events_needed(st.surv_hr, st.surv_alloc, st.alpha, target),
            "events",
            1_u64,
            "Two-tailed log-rank test (Schoenfeld's formula); total subjects = ceil(events / event probability).",
        ),
        d => {
            let design = if d == 1 { PowerDesign::Paired } else { PowerDesign::Unpaired };
            ui.label(tr_args("Effect size d = Δ / SD = {}", &[&fmt(st.effect / st.sd)]));
            (
                t_test_power(design, st.effect, st.sd, n, st.alpha),
                t_test_sample_size(design, st.effect, st.sd, st.alpha, target),
                if d == 1 { "pairs" } else { "per group" },
                if d == 1 { 1 } else { 2 },
                "Exact power of the two-tailed t test (noncentral t distribution).",
            )
        }
    };
    let unit_tr = tr(unit);
    ui.label(tr_args("Power with {} {}: {} %", &[&n, &unit_tr, &fmt(100.0 * pw)]));
    match needed {
        Some(k) if st.power_design == 1 => {
            ui.label(tr_args("Pairs needed for {} % power: {}", &[&fmt(st.power), &k]));
        }
        Some(k) if st.power_design == 4 => {
            ui.label(tr_args("Subjects needed for {} % power: {}", &[&fmt(st.power), &k]));
        }
        Some(k) if st.power_design == 5 => {
            let subj = (k as f64 / st.surv_event_rate).ceil() as u64;
            ui.label(tr_args(
                "Events needed for {} % power: {} (≈ {} total subjects)",
                &[&fmt(st.power), &k, &subj],
            ));
        }
        Some(k) => {
            ui.label(tr_args(
                "n per group for {} % power: {} (total {})",
                &[&fmt(st.power), &k, &(total_mult * k)],
            ));
        }
        None => {
            let msg = match st.power_design {
                2 => "Sample size: enter two different proportions",
                3 => "Sample size: enter an effect size f above 0",
                4 => "Sample size: enter a correlation r different from 0",
                5 => "Sample size: enter a hazard ratio different from 1",
                _ => "Sample size: enter a difference and an SD above 0",
            };
            ui.label(tr(msg));
        }
    }
    ui.label(egui::RichText::new(tr(note)).weak());
}

/// Unpaired (or Welch) t-test calculator from two-group summary statistics.
fn calc_ttest(ui: &mut egui::Ui, st: &mut Calculators) {
    egui::Grid::new("qc_t").num_columns(3).show(ui, |ui| {
        ui.label("");
        ui.strong(tr("Group A"));
        ui.strong(tr("Group B"));
        ui.end_row();
        for (k, name) in ["Mean", "SD", "n"].iter().enumerate() {
            ui.label(tr(name));
            for g in &mut st.groups {
                let v = match k {
                    0 => &mut g.0,
                    1 => &mut g.1,
                    _ => &mut g.2,
                };
                ui.add(egui::DragValue::new(v).speed(0.1));
            }
            ui.end_row();
        }
    });
    ui.checkbox(&mut st.welch, tr("Welch's correction (unequal SDs)"));
    ui.separator();
    let sd = |g: (f64, f64, f64)| SummaryData { mean: g.0, sd: g.1, n: g.2 };
    match variance_engine::stats::ttest::unpaired_summary(
        sd(st.groups[0]),
        sd(st.groups[1]),
        st.welch,
        Tail::Two,
        0.95,
    ) {
        Ok(r) => {
            ui.label(tr_args("t = {}, df = {}", &[&fmt(r.t), &fmt(r.df)]));
            ui.label(tr_args("Two-tailed P value: {}", &[&fmt_p(r.p)]));
            ui.label(tr_args(
                "Difference (B − A): {} (95% CI {} to {})",
                &[&fmt(r.difference), &fmt(r.ci.lower), &fmt(r.ci.upper)],
            ));
        }
        Err(e) => {
            ui.label(e.to_string());
        }
    }
}

/// 2×2 contingency table calculator (Fisher exact, Yates chi-square, RR, OR, NNT).
fn calc_contingency(ui: &mut egui::Ui, st: &mut Calculators) {
    egui::Grid::new("qc_ct").num_columns(3).show(ui, |ui| {
        ui.label("");
        ui.strong(tr("Outcome +"));
        ui.strong(tr("Outcome −"));
        ui.end_row();
        for (r, name) in ["Group 1", "Group 2"].iter().enumerate() {
            ui.label(tr(name));
            for c in 0..2 {
                ui.add(egui::DragValue::new(&mut st.cells[r * 2 + c]).range(0.0..=1e9));
            }
            ui.end_row();
        }
    });
    ui.separator();
    let [a, b, c, d] = st.cells;
    let p = variance_engine::stats::contingency::fisher_exact(
        a as u64,
        b as u64,
        c as u64,
        d as u64,
        Tail::Two,
    );
    ui.label(tr_args("Fisher's exact test, two-tailed: {}", &[&p_equals(p)]));
    if let Ok(chi) =
        variance_engine::stats::contingency::chi_square(&[vec![a, b], vec![c, d]], true)
    {
        ui.label(tr_args(
            "Chi-square with Yates' correction = {}, {}",
            &[&fmt(chi.statistic), &p_equals(chi.p)],
        ));
    }
    let t = variance_engine::stats::contingency::two_by_two(
        a,
        b,
        c,
        d,
        0.95,
        ProportionCi::WilsonBrown,
    );
    ui.label(tr_args(
        "Relative risk: {} (95% CI {} to {})",
        &[&fmt(t.relative_risk.0), &fmt(t.relative_risk.1.lower), &fmt(t.relative_risk.1.upper)],
    ));
    ui.label(tr_args(
        "Odds ratio: {} (95% CI {} to {})",
        &[&fmt(t.odds_ratio.0), &fmt(t.odds_ratio.1.lower), &fmt(t.odds_ratio.1.upper)],
    ));
    ui.label(tr_args("Risk difference: {}, NNT: {}", &[&fmt(t.risk_difference.0), &fmt(t.nnt)]));
}

// ================================================================ characters
/// Lower- and upper-case Greek letters offered in the character palette.
const GREEK: &str = "αβγδεζηθικλμνξοπρστυφχψωΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ";
/// Mathematical operators, arrows, units, and superscripts.
const MATH: &str = "±×÷≤≥≠≈≡∞√∑∏∫∂∇∝∈∉∀∃∅∩∪⊂⊃→←↑↓↔⇒⇔°′″‰⋅∠¹²³⁻⁺½¼¾µ";
/// Accented European letters and currency/legal marks.
const EUROPEAN: &str = "àáâãäåæçèéêëìíîïñòóôõöøœùúûüýÿßÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕÖØŒÙÚÛÜÝ¿¡€£¥©®™§¶";
/// Geometric markers and pictograms.
const SYMBOLS: &str = "●○■□▲△▼▽◆◇★☆✓✗♀♂☐☑♠♣♥♦†‡•◊⊕⊗";

/// Character sets of the Insert › Character menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharSet {
    /// Greek letters.
    #[default]
    Greek,
    /// Mathematical signs.
    Math,
    /// Accented and European characters.
    European,
    /// Symbols (WingDings-like).
    Symbols,
    /// Any character by its Unicode code.
    Unicode,
}

impl CharSet {
    /// Characters offered (none for [`CharSet::Unicode`], which takes a code).
    pub fn chars(self) -> &'static str {
        match self {
            CharSet::Greek => GREEK,
            CharSet::Math => MATH,
            CharSet::European => EUROPEAN,
            CharSet::Symbols => SYMBOLS,
            CharSet::Unicode => "",
        }
    }

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            CharSet::Greek => "Greek Letters…",
            CharSet::Math => "Math Symbols…",
            CharSet::European => "Accented Letters…",
            CharSet::Symbols => "Pictograms…",
            CharSet::Unicode => "Any Unicode Character…",
        }
    }
}

/// State of the character map.
#[derive(Default)]
pub struct CharMap {
    /// Set shown.
    pub set: CharSet,
    /// Hexadecimal Unicode code point typed into the custom lookup field.
    code: String,
}

impl CharMap {
    /// Map showing one set.
    pub fn new(set: CharSet) -> Self {
        Self { set, code: "2192".into() }
    }
}

/// Inserts a character in the notes of the current info sheet or in the selected text
/// object, or copies it to the clipboard.
fn insert_char(app: &mut App, ctx: &egui::Context, c: char) {
    if let Some((id, variance_engine::core::SheetKind::Info)) = app.current() {
        crate::views::info::insert_text(app, ctx, id, &c.to_string());
        app.status(tr_args("'{}' inserted in the notes", &[&c]));
        return;
    }
    let target = app.current().zip(match app.ui.graph.selected {
        Some(Tag::Annotation(i)) => Some(i),
        _ => None,
    });
    if let Some(((id, kind), i)) = target {
        let push = |list: &mut Vec<Annotation>| {
            if let Some(Annotation::Text { text, .. }) = list.get_mut(i) {
                text.push(c);
            }
        };
        let r = match kind {
            variance_engine::core::SheetKind::Graph => {
                app.session.edit_graph(id, "Insert character", |g| push(&mut g.annotations))
            }
            variance_engine::core::SheetKind::Layout => {
                app.session.edit_layout(id, "Insert character", |l| push(&mut l.annotations))
            }
            _ => Ok(()),
        };
        if r.is_ok() {
            app.status(tr_args("'{}' added to the selected text", &[&c]));
            return;
        }
    }
    ctx.copy_text(c.to_string());
    app.status(tr_args("'{}' copied to the clipboard: paste it in any text", &[&c]));
}

/// Draws the character map; returns `false` when closed.
pub(super) fn charmap(ctx: &egui::Context, app: &mut App, st: &mut CharMap) -> bool {
    let mut open = true;
    crate::theme::dialog("Insert Character").default_width(420.0).open(&mut open).show(ctx, |ui| {
        ui.horizontal(|ui| {
            for s in [
                CharSet::Greek,
                CharSet::Math,
                CharSet::European,
                CharSet::Symbols,
                CharSet::Unicode,
            ] {
                let label = tr(s.label());
                let name = label.trim_start_matches("Insert ").trim_end_matches('…');
                if ui.selectable_label(st.set == s, name).clicked() {
                    st.set = s;
                }
            }
        });
        ui.label(
            egui::RichText::new(tr("Click a character: it is added to the selected text object, or copied to the clipboard. In text objects, \\alpha, x^{2} and CO_{2} are also understood."))
                .small()
                .weak(),
        );
        ui.separator();
        if st.set == CharSet::Unicode {
            ui.horizontal(|ui| {
                ui.label(tr("Hexadecimal code U+"));
                ui.text_edit_singleline(&mut st.code);
                let c = u32::from_str_radix(st.code.trim(), 16).ok().and_then(char::from_u32);
                match c {
                    Some(c) => {
                        if ui.button(egui::RichText::new(format!(" {c} ")).size(22.0)).clicked() {
                            insert_char(app, ctx, c);
                        }
                    }
                    None => {
                        ui.label(tr("(invalid code)"));
                    }
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                for c in st.set.chars().chars() {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(c.to_string()).size(18.0))
                                .min_size(egui::vec2(30.0, 30.0)),
                        )
                        .on_hover_text(format!("U+{:04X}", c as u32))
                        .clicked()
                    {
                        insert_char(app, ctx, c);
                    }
                }
            });
        }
    });
    open
}

// ================================================================ guides
/// Built-in guides of the Help menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guide {
    /// Overview of the program.
    User,
    /// Principles of curve fitting.
    CurveFitting,
    /// Choosing and interpreting statistical tests.
    Statistics,
    /// Tips and shortcuts.
    Tips,
    /// How to cite the program.
    Cite,
}

/// Sections of the short User Guide.
const GUIDE_USER: &[(&str, &str)] = &[
    (
        "Projects and sheets",
        "A project gathers tables, notes, results, graphs and page layouts, all listed in the Navigator. A table and everything computed or drawn from it are linked sheets: change one value and its analyses, graphs and layouts follow.",
    ),
    (
        "Data tables",
        "Each table has a type (One factor, Two factors, Nested, XY, Survival, Contingency, Proportions, Multivariable) that decides which analyses and graphs are offered. Type in a cell and press Enter; Ctrl+Shift+D excludes the selected values (shown in blue, ignored by analyses); Ctrl+V pastes from a spreadsheet and Ctrl+Shift+V opens the paste options (transposition, separators, missing values).",
    ),
    (
        "Analyses",
        "Analysis › Choose an Analysis offers the analyses that suit the current table. Each one has its settings, which Ctrl+Shift+A reopens at any time. Results are split into tabs (main results, comparisons, quality of fit, residuals…). Lock a results sheet to keep its values when the data change.",
    ),
    (
        "Graphs",
        "A table gets its graph at once. Adjust it in the Inspector or from the Format menu: graph type, points, bars, error bars, axes (linear, log, probability, breaks), legend, palette. Significance brackets, compact letters and number-at-risk tables are drawn from analyses. Text objects understand \\alpha, x^{2}, CO_{2}.",
    ),
    (
        "Layouts",
        "Sheet › New Layout places graphs on a page (portrait or landscape, A4, Letter…). The graphs stay linked: edit one and the page follows. Objects › Line Up X Axes / Line Up Y Axes aligns them exactly.",
    ),
    (
        "Export, print, share",
        "File › Export saves graphs and layouts as PDF, SVG, EPS, EMF, WMF, PNG, TIFF (RGB, grayscale, monochrome, CMYK), JPEG, BMP or PCX at any resolution, and can also send the current sheet to Word or PowerPoint. File › Print prints any sheet.",
    ),
    (
        "Automation",
        "Tools › Scripts automates repetitive work (loops over files or simulations, exports, tables of results). A script stored in a project can run when it opens or closes, once you agree.",
    ),
];

/// Sections of the short Fitting Curves guide.
const GUIDE_CURVE_FITTING: &[(&str, &str)] = &[
    (
        "What nonlinear regression does",
        "Nonlinear regression adjusts the parameters of a model so that the curve comes as close as possible to the data, by minimizing the sum of squared vertical distances (least squares). Variance uses the Levenberg-Marquardt method, starting from initial values computed by the rules of each equation.",
    ),
    (
        "Choosing a model",
        "Pick the equation that matches the biology: dose-response (agonist or inhibitor, log or linear dose), saturation or competition binding, enzyme kinetics and inhibition, exponentials and growth, peaks, polynomials, periodic functions… Write your own equation when needed: explicit (Y = …), implicit (Y on both sides) or differential (Y' = …).",
    ),
    (
        "Constraints and global fitting",
        "Constrain a parameter to a constant (e.g. Bottom = 0), to a range, or share it between data sets to fit them globally (e.g. one Hill slope for all curves). Global fitting gives more precise shared parameters and makes comparisons possible.",
    ),
    (
        "Weighting and robust fitting",
        "Least squares assumes the scatter is the same everywhere. When the scatter grows with Y, weight by 1/Y². Robust fitting reduces the influence of outliers; the ROUT method can detect and remove them (choose Q, e.g. 1%). Poisson regression fits counts.",
    ),
    (
        "Comparing models",
        "To ask whether a more complex model fits significantly better, or whether a parameter differs between data sets, use the extra sum-of-squares F test (nested models) or Akaike's information criterion (AICc), which gives the probability that each model is correct.",
    ),
    (
        "Reading the results",
        "Look at the curve first: does it go through the data? Then at the parameters and their confidence intervals: profile-likelihood (asymmetrical) intervals are more accurate than the asymptotic ones. R² measures the fraction of variance explained, not the appropriateness of the model. Check the residuals and the runs test for systematic deviations.",
    ),
    (
        "When the fit fails",
        "'Not converged', 'ambiguous' or very wide intervals usually mean that the data do not define every parameter (e.g. no plateau). Collect more informative data, constrain a parameter to a sensible value, or choose a simpler model.",
    ),
];

/// Sections of the short Statistics Tutorial guide.
const GUIDE_STATISTICS: &[(&str, &str)] = &[
    (
        "Choosing a test",
        "Two groups: t test (paired if the values are matched), or Mann-Whitney / Wilcoxon when normality cannot be assumed. Three or more groups: one-way ANOVA (repeated measures if matched) with multiple comparisons, or Kruskal-Wallis / Friedman. Two factors: two-way ANOVA. Proportions: chi-square or Fisher's exact test. Survival: Kaplan-Meier with the log-rank test. Association: correlation (Pearson or Spearman) or regression.",
    ),
    (
        "P values and confidence intervals",
        "A P value is the probability of observing a difference at least as large as the one observed if the null hypothesis were true; it is not the probability that the hypothesis is true. Report the size of the effect with its confidence interval: it shows both the direction and the precision.",
    ),
    (
        "Normality",
        "Parametric tests assume samples from Gaussian populations; normality tests (D'Agostino-Pearson, Shapiro-Wilk, Anderson-Darling, Kolmogorov-Smirnov) and QQ plots help judge it, but with small samples they have little power. Log-normal data are often analysed after a log transform (lognormal option).",
    ),
    (
        "Multiple comparisons",
        "Testing many comparisons inflates the chance of a false positive. Tukey (all pairs), Dunnett (each versus a control), Šídák or Bonferroni (selected pairs) control the familywise error; the false discovery rate (Benjamini-Krieger-Yekutieli) is better suited to many tests.",
    ),
    (
        "Survival",
        "Kaplan-Meier curves estimate the fraction surviving over time, taking censored subjects into account. Compare curves with the log-rank (Mantel-Cox) test, or Gehan-Breslow-Wilcoxon to weight early events; use Cox regression to adjust for covariates.",
    ),
    (
        "Power and sample size",
        "Simulate data and analyse them many times with Analysis › Simulate › Monte Carlo Simulation: the share of simulations reaching P < 0.05 estimates the power of the planned experiment.",
    ),
];

/// Sections of the short Tips guide.
const GUIDE_TIPS: &[(&str, &str)] = &[
    (
        "Keyboard",
        "Alt+1 to Alt+5 open the tables, notes, results, graphs and layouts; Ctrl+PgUp/PgDn move between sheets; Ctrl+Shift+A reopens the analysis settings; F9 recalculates everything and Shift+F9 runs a simulation again. Help › Keyboard Shortcuts lists them all.",
    ),
    (
        "Objects",
        "Shift+click selects several objects, the arrow keys move them by 1 point (10 with Shift), Ctrl+G groups them and Ctrl+D duplicates them. Objects › Lock / Unlock protects an object from accidental moves.",
    ),
    (
        "Consistency",
        "Format › Match Graphs to an Example copies the axes, sizes, fonts and points of one graph onto others.",
    ),
    (
        "Linked sheets",
        "Sheet › Linked Sheets › Duplicate Linked Sheets copies a table with its analyses and graphs; Reuse the Analyses and Graphs of Another Table builds the same analyses and graphs on new data.",
    ),
    (
        "Sticky notes",
        "Objects › Sticky Note puts a colored note on any sheet, to remember what was done or what is left to check.",
    ),
];

/// Sections of the Citing Variance guide.
const GUIDE_CITE: &[(&str, &str)] = &[
    (
        "Citation",
        "Deprince, M. Variance (version {version}). Biostatistics and scientific graphing software. Zenodo. {doi_url}",
    ),
    (
        "Zenodo DOI",
        "DOI {doi} is the permanent Zenodo Concept DOI representing all versions of Variance (it always resolves to the latest release and lists the version-specific DOI of every archived release).",
    ),
    (
        "Methods",
        "Describe the analyses as you would for any software: test or model, options (paired or not, one- or two-tailed, correction for multiple comparisons, weighting, constraints), software version, and the significance level. Each results sheet also provides a one-click Copy Methods button.",
    ),
];

impl Guide {
    /// Window title.
    pub fn title(self) -> &'static str {
        match self {
            Guide::User => "User Guide",
            Guide::CurveFitting => "Fitting Curves",
            Guide::Statistics => "Statistics Tutorial",
            Guide::Tips => "Tips",
            Guide::Cite => "Citing Variance",
        }
    }

    /// Returns the static `(heading, body)` sections for this guide.
    fn sections(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Guide::User => GUIDE_USER,
            Guide::CurveFitting => GUIDE_CURVE_FITTING,
            Guide::Statistics => GUIDE_STATISTICS,
            Guide::Tips => GUIDE_TIPS,
            Guide::Cite => GUIDE_CITE,
        }
    }
}

/// Draws a guide; returns `false` when closed.
pub(super) fn guide(ctx: &egui::Context, g: Guide) -> bool {
    let mut open = true;
    crate::theme::dialog(g.title())
        .default_width(600.0)
        .default_height(520.0)
        .open(&mut open)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let ver = variance_engine::core::APP_VERSION;
                let doi = variance_engine::core::CONCEPT_DOI;
                let doi_url = variance_engine::core::CONCEPT_DOI_URL;
                for (title, text) in g.sections() {
                    ui.heading(tr(title));
                    ui.label(
                        tr(text)
                            .replace("{version}", ver)
                            .replace("{doi_url}", doi_url)
                            .replace("{doi}", doi),
                    );
                    ui.add_space(8.0);
                }
                if g == Guide::Cite {
                    ui.horizontal(|ui| {
                        if ui.button(tr("Copy the citation").as_ref()).clicked() {
                            ui.ctx().copy_text(format!(
                                "Deprince, M. Variance (version {ver}). Biostatistics and scientific graphing software. Zenodo. {doi_url}"
                            ));
                        }
                        if ui.button(tr("Copy BibTeX").as_ref()).clicked() {
                            ui.ctx().copy_text(format!(
                                "@software{{deprince_variance,\n  author = {{Deprince, Maxime}},\n  title = {{Variance}},\n  version = {{{ver}}},\n  publisher = {{Zenodo}},\n  doi = {{{doi}}},\n  url = {{{doi_url}}}\n}}"
                            ));
                        }
                        if ui.link(doi_url).clicked() {
                            let _ = variance_engine::system::open(doi_url);
                        }
                    });
                }
            });
        });
    open
}
