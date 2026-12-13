//! Built-in sample data sets, offered by the new table dialog across all eight table types.

use variance_core::table::{DataTable, GridCol, TableKind, XFormat, YFormat};

/// Names of the samples available for a table type.
pub fn sample_names(kind: TableKind) -> &'static [&'static str] {
    match kind {
        TableKind::XY => &[
            "Dose-response (log dose, replicates)",
            "Simple linear regression",
            "Exponential decay (time course)",
            "Enzyme velocity vs. substrate",
            "Standard curve with unknowns (ELISA)",
            "Saturation binding (total & nonspecific)",
            "Competitive binding (two compounds)",
            "Method comparison with X and Y error (Deming)",
            "Two glucose assays with an outlier (Passing-Bablok)",
            "Blood pressure before and after three treatments (ANCOVA)",
        ],
        TableKind::Column => &[
            "Three groups (one-way ANOVA)",
            "Paired data (before/after)",
            "Two groups (t test)",
            "Repeated measures (4 time points)",
            "Method agreement (Bland-Altman)",
            "Diagnostic biomarker (ROC curve)",
            "Skewed groups with outliers (nonparametric / ROUT)",
            "Three raters measuring the same knee angles (ICC)",
            "Bioequivalence of two tablets in the same volunteers (equivalence test)",
        ],
        TableKind::Grouped => &[
            "Two-way ANOVA (3 rows × 2 data sets, triplicates)",
            "Repeated measures two-way ANOVA (with missing values)",
            "Three-way ANOVA (2 × 2 × 2 factorial)",
            "Multiple t tests across rows (gene expression)",
        ],
        TableKind::Contingency => &[
            "Treatment and outcome (2×2)",
            "Multi-category association (3×3 chi-square)",
            "Matched pairs (McNemar's test)",
            "Two raters grading the same biopsies (kappa)",
        ],
        TableKind::Survival => {
            &["Survival of two groups", "Three treatment arms with censoring (log-rank trend)"]
        }
        TableKind::PartsOfWhole => {
            &["Distribution of categories", "Cell cycle phases (percentages)"]
        }
        TableKind::MultipleVariables => &[
            "Clinical study (continuous, categorical and outcome variables)",
            "Biomarker panel (PCA & hierarchical clustering)",
            "Oncology survival covariates (Cox proportional hazards)",
            "Adverse event counts (Poisson regression)",
            "Four radiologists reading the same chest X-rays (Fleiss' kappa)",
            "Ticks counted on voles in two habitats (negative binomial regression)",
            "Three cardiac biomarkers in the same patients (ROC comparison)",
            "Grip strength, arterial stiffness and age (partial correlation)",
            "Eight-item fatigue questionnaire with one reversed item (Cronbach's alpha)",
            "Symptom relief across four treatments (Cochran's Q)",
            "Multicenter clinical trial across four hospitals (Mantel-Haenszel)",
        ],
        TableKind::Nested => &[
            "Nested design (2 treatments × 3 animals × 4 measurements)",
            "Nested one-way ANOVA (3 treatments × 3 litters × 4 pups)",
        ],
    }
}

/// Deterministic pseudo-noise in [-1, 1].
fn noise(i: usize) -> f64 {
    let x = (i as f64 * 12.9898 + 78.233).sin() * 43_758.545_3;
    2.0 * (x - x.floor()) - 1.0
}

/// Stateful deterministic noise source stepping through `noise(1), noise(2), ...`.
struct Noise(usize);

impl Noise {
    /// Returns the next pseudo-random noise value in `[-1, 1]`.
    fn next(&mut self) -> f64 {
        self.0 += 1;
        noise(self.0)
    }
}

/// Writes `values` into subcolumn `sub` of dataset `ds` starting at row 0.
fn fill(t: &mut DataTable, ds: usize, sub: usize, values: &[f64]) {
    for (r, v) in values.iter().enumerate() {
        t.set_number(GridCol::Y(ds, sub), r, *v);
    }
}

/// Builds sample `index` for a table type. Values carry four significant digits, as
/// measured data do (and as typed by the user, so that what is shown is what is stored).
pub fn sample(kind: TableKind, index: usize) -> Option<DataTable> {
    let mut t = sample_raw(kind, index)?;
    let round = |v: f64| {
        if v == 0.0 || !v.is_finite() {
            return v;
        }
        let decimals = (3 - v.abs().log10().floor() as i32).clamp(0, 3);
        let f = 10f64.powi(decimals);
        (v * f).round() / f
    };
    for ds in &mut t.datasets {
        for col in &mut ds.subcolumns {
            for c in col.iter_mut() {
                if let variance_core::CellValue::Number(v) = &mut c.value {
                    *v = round(*v);
                }
            }
        }
    }
    Some(t)
}

/// Builds an unrounded XY sample table for `index`.
fn sample_xy(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => xy_dose_response(nz),
        1 => xy_linear(nz),
        2 => xy_decay(nz),
        3 => xy_enzyme(nz),
        4 => xy_standard_curve(nz),
        5 => xy_saturation_binding(nz),
        6 => xy_competitive_binding(nz),
        7 => xy_deming(nz),
        8 => xy_passing_bablok(),
        9 => xy_blood_pressure(),
        _ => return None,
    })
}

/// Dose-response agonist curves (control and with competitive antagonist).
fn xy_dose_response(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 3, 2, 11);
    t.x_title = "log[Agonist], M".into();
    t.datasets[0].title = "Control".into();
    t.datasets[1].title = "With antagonist".into();
    for r in 0..11 {
        let x = -9.0 + 0.5 * r as f64;
        t.set_number(GridCol::X, r, x);
        for (d, shift) in [(0, 0.0), (1, 1.2)] {
            let y = 2.0 + 98.0 / (1.0 + 10f64.powf((-6.8 + shift - x) * 1.1));
            for s in 0..3 {
                t.set_number(GridCol::Y(d, s), r, (y + 4.0 * nz.next()).max(0.0));
            }
        }
    }
    t
}

/// Two linear series over time for simple linear regression and slope comparison.
fn xy_linear(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 2, 10);
    t.x_title = "Time (min)".into();
    t.datasets[0].title = "Sample A".into();
    t.datasets[1].title = "Sample B".into();
    for r in 0..10 {
        let x = r as f64 * 2.0;
        t.set_number(GridCol::X, r, x);
        t.set_number(GridCol::Y(0, 0), r, 5.0 + 1.8 * x + 2.0 * nz.next());
        t.set_number(GridCol::Y(1, 0), r, 12.0 + 1.1 * x + 2.0 * nz.next());
    }
    t
}

/// One-phase exponential decay time course in duplicate.
fn xy_decay(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 1, 12);
    t.x_title = "Time (h)".into();
    t.datasets[0].title = "Concentration".into();
    for r in 0..12 {
        let x = r as f64;
        t.set_number(GridCol::X, r, x);
        for s in 0..2 {
            t.set_number(GridCol::Y(0, s), r, 90.0 * (-0.35 * x).exp() + 10.0 + 2.5 * nz.next());
        }
    }
    t
}

/// Michaelis-Menten enzyme velocity vs. substrate concentration.
fn xy_enzyme(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 1, 8);
    t.x_title = "[Substrate], µM".into();
    t.datasets[0].title = "Velocity".into();
    for (r, x) in [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0].iter().enumerate() {
        t.set_number(GridCol::X, r, *x);
        for s in 0..2 {
            t.set_number(GridCol::Y(0, s), r, 120.0 * x / (6.0 + x) * (1.0 + 0.04 * nz.next()));
        }
    }
    t
}

/// ELISA standard curve with known standards and four unknown samples (blank X) for interpolation.
fn xy_standard_curve(nz: &mut Noise) -> DataTable {
    let stds = [0.0, 15.6, 31.25, 62.5, 125.0, 250.0, 500.0, 1000.0];
    let unknowns = [0.42, 0.88, 1.45, 2.05];
    let mut t =
        DataTable::new(TableKind::XY, YFormat::Replicates, 2, 1, stds.len() + unknowns.len());
    t.x_title = "Concentration (pg/mL)".into();
    t.datasets[0].title = "Absorbance (450 nm)".into();
    for (r, &x) in stds.iter().enumerate() {
        t.set_number(GridCol::X, r, x);
        let y = 0.06 + 2.55 * x / (180.0 + x);
        for s in 0..2 {
            t.set_number(GridCol::Y(0, s), r, (y + 0.03 * nz.next()).max(0.01));
        }
    }
    for (k, &od) in unknowns.iter().enumerate() {
        let r = stds.len() + k;
        t.row_titles[r] = format!("Unknown {}", k + 1);
        for s in 0..2 {
            t.set_number(GridCol::Y(0, s), r, (od + 0.02 * nz.next()).max(0.01));
        }
    }
    t
}

/// Radioligand saturation binding: total binding and nonspecific binding vs. concentration.
fn xy_saturation_binding(nz: &mut Noise) -> DataTable {
    let concs = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 2, 2, concs.len());
    t.x_title = "[Radioligand], nM".into();
    t.datasets[0].title = "Total binding".into();
    t.datasets[1].title = "Nonspecific".into();
    for (r, &x) in concs.iter().enumerate() {
        t.set_number(GridCol::X, r, x);
        let ns = 8.5 * x;
        let tot = 950.0 * x / (5.2 + x) + ns;
        for s in 0..2 {
            t.set_number(GridCol::Y(0, s), r, (tot + 18.0 * nz.next()).max(0.0));
            t.set_number(GridCol::Y(1, s), r, (ns + 6.0 * nz.next()).max(0.0));
        }
    }
    t
}

/// Competitive radioligand displacement curves for two unlabeled competitors.
fn xy_competitive_binding(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 3, 2, 11);
    t.x_title = "log[Competitor], M".into();
    t.datasets[0].title = "Compound A".into();
    t.datasets[1].title = "Compound B".into();
    for r in 0..11 {
        let x = -10.0 + 0.6 * r as f64;
        t.set_number(GridCol::X, r, x);
        for (d, log_ic50) in [(0, -7.6), (1, -6.2)] {
            let y = 120.0 + 1850.0 / (1.0 + 10f64.powf(x - log_ic50));
            for s in 0..3 {
                t.set_number(GridCol::Y(d, s), r, (y + 55.0 * nz.next()).max(10.0));
            }
        }
    }
    t
}

/// Instrument comparison with measurement error on both X and Y axes (Deming regression).
fn xy_deming(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, 16);
    t.set_x_format(XFormat::NumbersWithError);
    t.x_title = "Reference assay".into();
    t.datasets[0].title = "New assay".into();
    for r in 0..16 {
        let true_v = 10.0 + 5.5 * r as f64;
        t.set_number(GridCol::X, r, true_v + 1.8 * nz.next());
        t.set_number(GridCol::XError, r, 1.5);
        t.set_number(GridCol::Y(0, 0), r, 1.04 * true_v - 1.2 + 2.1 * nz.next());
    }
    t
}

/// Systolic blood pressure (mmHg) of 30 patients before and after twelve weeks of placebo, drug
/// A or drug B. By chance the patients under drug B started higher, which hides its effect
/// when only the final pressures are compared (analysis of covariance).
fn xy_blood_pressure() -> DataTable {
    const PATIENTS: [[(f64, f64); 10]; 3] = [
        [
            (137.0, 137.0),
            (139.0, 144.0),
            (161.0, 152.0),
            (145.0, 148.0),
            (162.0, 165.0),
            (147.0, 148.0),
            (152.0, 143.0),
            (151.0, 155.0),
            (149.0, 143.0),
            (144.0, 140.0),
        ],
        [
            (160.0, 142.0),
            (154.0, 145.0),
            (143.0, 136.0),
            (148.0, 141.0),
            (170.0, 162.0),
            (153.0, 145.0),
            (139.0, 139.0),
            (150.0, 145.0),
            (152.0, 148.0),
            (168.0, 153.0),
        ],
        [
            (152.0, 146.0),
            (148.0, 143.0),
            (162.0, 129.0),
            (163.0, 144.0),
            (165.0, 150.0),
            (154.0, 135.0),
            (155.0, 143.0),
            (171.0, 153.0),
            (149.0, 133.0),
            (157.0, 140.0),
        ],
    ];
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 3, 30);
    t.x_title = "Pressure before treatment (mmHg)".into();
    for (d, (name, patients)) in ["Placebo", "Drug A", "Drug B"].iter().zip(PATIENTS).enumerate() {
        t.datasets[d].title = (*name).into();
        for (i, (before, after)) in patients.into_iter().enumerate() {
            let r = 10 * d + i;
            t.row_titles[r] = format!("Patient {}", r + 1);
            t.set_number(GridCol::X, r, before);
            t.set_number(GridCol::Y(d, 0), r, after);
        }
    }
    t
}

/// Two blood glucose assays measured on 20 patients (mg/dL), with one aberrant reading on the
/// point-of-care meter (Passing-Bablok regression).
fn xy_passing_bablok() -> DataTable {
    const PAIRS: [(f64, f64); 20] = [
        (68.0, 69.0),
        (74.0, 73.0),
        (82.0, 84.0),
        (88.0, 86.0),
        (95.0, 94.0),
        (102.0, 107.0),
        (110.0, 113.0),
        (118.0, 124.0),
        (126.0, 127.0),
        (134.0, 136.0),
        (145.0, 152.0),
        (156.0, 160.0),
        (168.0, 177.0),
        (180.0, 184.0),
        (194.0, 204.0),
        (208.0, 213.0),
        (222.0, 234.0),
        (236.0, 243.0),
        (250.0, 298.0),
        (265.0, 274.0),
    ];
    let mut t = DataTable::new(TableKind::XY, YFormat::Replicates, 1, 1, PAIRS.len());
    t.x_title = "Reference assay (mg/dL)".into();
    t.datasets[0].title = "Point-of-care meter (mg/dL)".into();
    for (r, &(x, y)) in PAIRS.iter().enumerate() {
        t.row_titles[r] = format!("Patient {}", r + 1);
        t.set_number(GridCol::X, r, x);
        t.set_number(GridCol::Y(0, 0), r, y);
    }
    t
}

/// Builds an unrounded Column sample table for `index`.
fn sample_column(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 8);
            for (d, (name, mean)) in
                [("Control", 34.0), ("Treated A", 42.0), ("Treated B", 51.0)].iter().enumerate()
            {
                t.datasets[d].title = name.to_string();
                let v: Vec<f64> = (0..8).map(|_| mean + 5.0 * nz.next()).collect();
                fill(&mut t, d, 0, &v);
            }
            t
        }
        1 => {
            let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 10);
            t.datasets[0].title = "Before".into();
            t.datasets[1].title = "After".into();
            for r in 0..10 {
                let base = 120.0 + 15.0 * nz.next();
                t.set_number(GridCol::Y(0, 0), r, base);
                t.set_number(GridCol::Y(1, 0), r, base - 8.0 + 4.0 * nz.next());
                t.row_titles[r] = format!("Subject {}", r + 1);
            }
            t
        }
        2 => {
            let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 12);
            t.datasets[0].title = "Wild type".into();
            t.datasets[1].title = "Knock-out".into();
            fill(&mut t, 0, 0, &(0..12).map(|_| 5.2 + 0.8 * nz.next()).collect::<Vec<_>>());
            fill(&mut t, 1, 0, &(0..10).map(|_| 6.4 + 0.9 * nz.next()).collect::<Vec<_>>());
            t
        }
        3 => column_repeated_measures(nz),
        4 => column_bland_altman(nz),
        5 => column_roc(nz),
        6 => column_skewed_outliers(nz),
        7 => column_knee_angles(),
        8 => column_bioequivalence(),
        _ => return None,
    })
}

/// Exposure (area under the concentration curve, ng·h/mL) of the same 14 volunteers to the
/// reference tablet and to a new one: about 8% lower with the new one, within 0.80 and 1.25.
fn column_bioequivalence() -> DataTable {
    const AUC: [[f64; 14]; 2] = [
        [
            1790.0, 2420.0, 1530.0, 1810.0, 3130.0, 1720.0, 3230.0, 2850.0, 2260.0, 1880.0, 1920.0,
            2180.0, 1530.0, 2050.0,
        ],
        [
            1870.0, 2040.0, 1310.0, 1390.0, 3380.0, 1460.0, 2970.0, 2830.0, 2180.0, 2020.0, 1670.0,
            1970.0, 1220.0, 2100.0,
        ],
    ];
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 14);
    for r in 0..14 {
        t.row_titles[r] = format!("Volunteer {}", r + 1);
    }
    for (d, (name, values)) in ["Reference tablet", "New tablet"].iter().zip(&AUC).enumerate() {
        t.datasets[d].title = (*name).into();
        fill(&mut t, d, 0, values);
    }
    t
}

/// Three raters measure the knee flexion angle (degrees) of the same 15 patients; rater B
/// reads about 4 degrees higher than the others (intraclass correlation).
fn column_knee_angles() -> DataTable {
    const ANGLES: [[f64; 3]; 15] = [
        [125.0, 134.0, 125.0],
        [119.0, 122.0, 113.0],
        [118.0, 122.0, 119.0],
        [104.0, 108.0, 100.0],
        [129.0, 132.0, 127.0],
        [95.0, 101.0, 95.0],
        [122.0, 126.0, 123.0],
        [106.0, 114.0, 104.0],
        [118.0, 120.0, 112.0],
        [142.0, 143.0, 143.0],
        [121.0, 126.0, 123.0],
        [139.0, 146.0, 136.0],
        [133.0, 136.0, 130.0],
        [125.0, 131.0, 131.0],
        [126.0, 128.0, 122.0],
    ];
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 15);
    for (d, name) in ["Rater A", "Rater B", "Rater C"].iter().enumerate() {
        t.datasets[d].title = (*name).into();
    }
    for (r, row) in ANGLES.iter().enumerate() {
        t.row_titles[r] = format!("Patient {}", r + 1);
        for (d, v) in row.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, *v);
        }
    }
    t
}

/// One-way repeated measures across four time points in ten subjects.
fn column_repeated_measures(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 4, 10);
    let shifts = [("Baseline", 0.0), ("1 h", 12.5), ("4 h", 18.0), ("24 h", 6.0)];
    for (d, (name, _)) in shifts.iter().enumerate() {
        t.datasets[d].title = (*name).into();
    }
    for r in 0..10 {
        t.row_titles[r] = format!("Subject {}", r + 1);
        let subj = 52.0 + 9.0 * nz.next();
        for (d, (_, delta)) in shifts.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, subj + delta + 2.6 * nz.next());
        }
    }
    t
}

/// Paired measurements from two clinical assays for Bland-Altman method agreement.
fn column_bland_altman(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 18);
    t.datasets[0].title = "Reference".into();
    t.datasets[1].title = "New assay".into();
    for r in 0..18 {
        t.row_titles[r] = format!("Patient {}", r + 1);
        let v = 40.0 + 4.5 * r as f64 + 3.0 * nz.next();
        t.set_number(GridCol::Y(0, 0), r, v);
        t.set_number(GridCol::Y(1, 0), r, v + 1.8 + 2.4 * nz.next());
    }
    t
}

/// Control vs. disease biomarker values for ROC curve evaluation.
fn column_roc(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 2, 16);
    t.datasets[0].title = "Controls".into();
    t.datasets[1].title = "Patients".into();
    for r in 0..16 {
        t.set_number(GridCol::Y(0, 0), r, (18.0 + 7.5 * nz.next()).max(2.0));
        t.set_number(GridCol::Y(1, 0), r, (31.0 + 9.5 * nz.next()).max(5.0));
    }
    t
}

/// Right-skewed measurements with clear outliers for nonparametric tests and ROUT.
fn column_skewed_outliers(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Column, YFormat::Replicates, 1, 3, 12);
    for (d, (name, base)) in
        [("Vehicle", 1.8), ("Low dose", 2.3), ("High dose", 3.1)].iter().enumerate()
    {
        t.datasets[d].title = (*name).into();
        for r in 0..12 {
            let v = (base + 0.45 * nz.next()).exp();
            t.set_number(GridCol::Y(d, 0), r, v);
        }
    }
    // Inject two prominent outliers for ROUT / Grubbs demonstrations.
    t.set_number(GridCol::Y(0, 0), 11, 58.0);
    t.set_number(GridCol::Y(1, 0), 11, 82.0);
    t
}

/// Builds an unrounded Grouped sample table for `index`.
fn sample_grouped(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 3, 2, 3);
            t.datasets[0].title = "Male".into();
            t.datasets[1].title = "Female".into();
            for (r, name) in ["Placebo", "Low dose", "High dose"].iter().enumerate() {
                t.row_titles[r] = name.to_string();
                for d in 0..2 {
                    for s in 0..3 {
                        let m =
                            20.0 + 8.0 * r as f64 + if d == 1 { 3.0 + 4.0 * r as f64 } else { 0.0 };
                        t.set_number(GridCol::Y(d, s), r, m + 2.0 * nz.next());
                    }
                }
            }
            t
        }
        1 => grouped_reml_missing(nz),
        2 => grouped_three_way(nz),
        3 => grouped_multiple_t(nz),
        _ => return None,
    })
}

/// Two-way repeated-measures longitudinal data with two missing observations (for REML mixed model).
fn grouped_reml_missing(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 5, 2, 4);
    t.datasets[0].title = "Control".into();
    t.datasets[1].title = "Drug".into();
    let times = ["Week 0", "Week 2", "Week 4", "Week 8"];
    for (r, label) in times.iter().enumerate() {
        t.row_titles[r] = (*label).into();
    }
    for d in 0..2 {
        for s in 0..5 {
            let intercept = 50.0 + 6.0 * nz.next();
            let slope = if d == 1 { 5.5 + 1.4 * nz.next() } else { 1.2 + 0.9 * nz.next() };
            for r in 0..4 {
                if (d == 0 && s == 4 && r == 3) || (d == 1 && s == 2 && r == 2) {
                    continue;
                }
                t.set_number(GridCol::Y(d, s), r, intercept + slope * r as f64 + 1.5 * nz.next());
            }
        }
    }
    t
}

/// 2 × 2 × 2 factorial layout for three-way ANOVA.
fn grouped_three_way(nz: &mut Noise) -> DataTable {
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 3, 4, 2);
    t.row_titles = vec!["Low dose".into(), "High dose".into()];
    let cols = ["Male · Vehicle", "Male · Drug", "Female · Vehicle", "Female · Drug"];
    for (d, name) in cols.iter().enumerate() {
        t.datasets[d].title = (*name).into();
        for r in 0..2 {
            let mean = 18.0
                + 7.0 * r as f64
                + if d % 2 == 1 { 9.0 } else { 0.0 }
                + if d >= 2 { 4.0 } else { 0.0 };
            for s in 0..3 {
                t.set_number(GridCol::Y(d, s), r, mean + 2.2 * nz.next());
            }
        }
    }
    t
}

/// Gene expression across eight genes in control vs. treated groups (multiple t tests + FDR).
fn grouped_multiple_t(nz: &mut Noise) -> DataTable {
    let genes = [
        ("IL6", 2.8),
        ("TNF", 3.4),
        ("GAPDH", 0.1),
        ("IFNG", 2.1),
        ("ACTB", -0.1),
        ("CXCL10", 4.2),
        ("BCL2", -1.9),
        ("VEGFA", 0.6),
    ];
    let mut t = DataTable::new(TableKind::Grouped, YFormat::Replicates, 4, 2, genes.len());
    t.datasets[0].title = "Control".into();
    t.datasets[1].title = "Treated".into();
    for (r, (gene, shift)) in genes.iter().enumerate() {
        t.row_titles[r] = (*gene).into();
        let base = 8.0 + 0.5 * r as f64;
        for s in 0..4 {
            t.set_number(GridCol::Y(0, s), r, base + 0.6 * nz.next());
            t.set_number(GridCol::Y(1, s), r, base + shift + 0.6 * nz.next());
        }
    }
    t
}

/// Builds a Contingency sample table for `index`.
fn sample_contingency(index: usize) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 2, 2);
            t.row_titles = vec!["Treated".into(), "Placebo".into()];
            t.datasets[0].title = "Disease".into();
            t.datasets[1].title = "No disease".into();
            fill(&mut t, 0, 0, &[15.0, 32.0]);
            fill(&mut t, 1, 0, &[85.0, 68.0]);
            t
        }
        1 => {
            let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 3, 3);
            t.row_titles = vec!["Mild".into(), "Moderate".into(), "Severe".into()];
            t.datasets[0].title = "Complete".into();
            t.datasets[1].title = "Partial".into();
            t.datasets[2].title = "None".into();
            fill(&mut t, 0, 0, &[34.0, 19.0, 7.0]);
            fill(&mut t, 1, 0, &[14.0, 26.0, 18.0]);
            fill(&mut t, 2, 0, &[6.0, 15.0, 31.0]);
            t
        }
        2 => {
            let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 2, 2);
            t.row_titles = vec!["Before: Positive".into(), "Before: Negative".into()];
            t.datasets[0].title = "After: Positive".into();
            t.datasets[1].title = "After: Negative".into();
            fill(&mut t, 0, 0, &[28.0, 6.0]);
            fill(&mut t, 1, 0, &[21.0, 45.0]);
            t
        }
        3 => {
            // Rows: grade given by the first pathologist; columns: by the second.
            let mut t = DataTable::new(TableKind::Contingency, YFormat::Replicates, 1, 4, 4);
            t.row_titles = (1..=4).map(|g| format!("A: Grade {g}")).collect();
            for (d, g) in (1..=4).enumerate() {
                t.datasets[d].title = format!("B: Grade {g}");
            }
            fill(&mut t, 0, 0, &[21.0, 5.0, 1.0, 0.0]);
            fill(&mut t, 1, 0, &[4.0, 24.0, 5.0, 1.0]);
            fill(&mut t, 2, 0, &[1.0, 6.0, 19.0, 3.0]);
            fill(&mut t, 3, 0, &[0.0, 1.0, 4.0, 25.0]);
            t
        }
        _ => return None,
    })
}

/// Builds an unrounded Survival sample table for `index`.
fn sample_survival(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::Survival, YFormat::Replicates, 1, 2, 24);
            t.x_title = "Days".into();
            t.datasets[0].title = "Standard".into();
            t.datasets[1].title = "New treatment".into();
            for r in 0..24 {
                let (d, scale) = if r < 12 { (0, 40.0) } else { (1, 75.0) };
                let time = (scale * (0.15 + (r % 12) as f64 / 12.0) * (1.0 + 0.3 * nz.next()))
                    .round()
                    .max(1.0);
                t.set_number(GridCol::X, r, time);
                t.set_number(GridCol::Y(d, 0), r, if r % 5 == 4 { 0.0 } else { 1.0 });
            }
            t
        }
        1 => {
            let mut t = DataTable::new(TableKind::Survival, YFormat::Replicates, 1, 3, 36);
            t.x_title = "Months".into();
            t.datasets[0].title = "Control".into();
            t.datasets[1].title = "Low dose".into();
            t.datasets[2].title = "High dose".into();
            let scales = [18.0, 32.0, 52.0];
            for r in 0..36 {
                let d = r / 12;
                let time = (scales[d] * (0.12 + (r % 12) as f64 / 12.0) * (1.0 + 0.25 * nz.next()))
                    .round()
                    .max(1.0);
                t.set_number(GridCol::X, r, time);
                t.set_number(GridCol::Y(d, 0), r, if r % 4 == 3 { 0.0 } else { 1.0 });
            }
            t
        }
        _ => return None,
    })
}

/// Builds a Parts-of-Whole sample table for `index`.
fn sample_parts(index: usize) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::PartsOfWhole, YFormat::Replicates, 1, 1, 4);
            t.datasets[0].title = "Count".into();
            t.row_titles = vec![
                "Round yellow".into(),
                "Round green".into(),
                "Wrinkled yellow".into(),
                "Wrinkled green".into(),
            ];
            fill(&mut t, 0, 0, &[315.0, 108.0, 101.0, 32.0]);
            t
        }
        1 => {
            let mut t = DataTable::new(TableKind::PartsOfWhole, YFormat::Replicates, 1, 1, 4);
            t.datasets[0].title = "Cells (%)".into();
            t.row_titles = vec!["G0/G1".into(), "S phase".into(), "G2/M".into(), "Sub-G1".into()];
            fill(&mut t, 0, 0, &[54.2, 26.8, 15.6, 3.4]);
            t
        }
        _ => return None,
    })
}

/// Builds an unrounded Multiple-Variables sample table for `index`.
fn sample_multivariate(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => mv_clinical(nz),
        1 => mv_biomarker_pca(nz),
        2 => mv_cox_oncology(nz),
        3 => mv_poisson_events(nz),
        4 => mv_radiologists(),
        5 => mv_ticks(),
        6 => mv_cardiac_roc(nz),
        7 => mv_partial_age(nz),
        8 => mv_fatigue_questionnaire(nz),
        9 => mv_cochran_relief(),
        10 => mv_cmh_hospitals(),
        _ => return None,
    })
}

/// Clinical study with continuous, categorical, binary outcome, and time-to-event columns.
fn mv_clinical(nz: &mut Noise) -> DataTable {
    let names = ["Age", "Weight", "Height", "Sex", "Response", "Time", "Event"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 40);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    for r in 0..40 {
        let age = 30.0 + 40.0 * (0.5 + 0.5 * nz.next());
        let male = r % 2 == 0;
        let height = if male { 1.77 } else { 1.64 } + 0.07 * nz.next();
        let weight = 22.0 * height * height + 0.15 * (age - 50.0) + 6.0 * nz.next();
        let response = if 0.04 * (age - 50.0) + 0.08 * (weight - 70.0) + 0.6 * nz.next() > 0.0 {
            1.0
        } else {
            0.0
        };
        let time = (30.0 + 0.8 * (80.0 - age) * (1.0 + 0.5 * nz.next())).max(2.0).round();
        t.set_number(GridCol::Y(0, 0), r, age.round());
        t.set_number(GridCol::Y(1, 0), r, (weight * 10.0).round() / 10.0);
        t.set_number(GridCol::Y(2, 0), r, (height * 100.0).round() / 100.0);
        t.set_text(GridCol::Y(3, 0), r, if male { "M" } else { "F" });
        t.set_number(GridCol::Y(4, 0), r, response);
        t.set_number(GridCol::Y(5, 0), r, time);
        t.set_number(GridCol::Y(6, 0), r, if r % 4 == 3 { 0.0 } else { 1.0 });
    }
    t
}

/// Six correlated biomarkers across 24 samples in three clusters (PCA, k-means, dendrogram).
fn mv_biomarker_pca(nz: &mut Noise) -> DataTable {
    let names = ["CRP", "IL6", "TNF", "Albumin", "LDL", "Glucose"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 24);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    let centers: [[f64; 6]; 3] = [
        [2.0, 4.5, 6.0, 45.0, 95.0, 88.0],
        [9.5, 16.0, 18.0, 38.0, 130.0, 112.0],
        [18.0, 29.0, 31.0, 32.0, 165.0, 148.0],
    ];
    for r in 0..24 {
        let cluster = r / 8;
        t.row_titles[r] = format!("S{:02}", r + 1);
        for (d, &c) in centers[cluster].iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, (c + c * 0.14 * nz.next()).max(0.5));
        }
    }
    t
}

/// Oncology survival covariates for Cox proportional hazards regression.
fn mv_cox_oncology(nz: &mut Noise) -> DataTable {
    let names = ["Time", "Event", "Age", "TumorSize", "Stage", "Treatment"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 36);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    for r in 0..36 {
        let age = (45.0 + 30.0 * (0.5 + 0.5 * nz.next())).round();
        let size = (2.0 + 4.5 * (0.5 + 0.5 * nz.next())).max(0.5);
        let stage = (r % 3 + 1) as f64;
        let treated = if r % 2 == 0 { 1.0 } else { 0.0 };
        let hazard = (0.025 * (age - 55.0) + 0.35 * size + 0.4 * stage - 0.65 * treated).exp();
        let time = ((28.0 / hazard) * (0.6 + 0.8 * (0.5 + 0.5 * nz.next()))).max(1.0).round();
        t.set_number(GridCol::Y(0, 0), r, time);
        t.set_number(GridCol::Y(1, 0), r, if r % 5 == 4 { 0.0 } else { 1.0 });
        t.set_number(GridCol::Y(2, 0), r, age);
        t.set_number(GridCol::Y(3, 0), r, size);
        t.set_number(GridCol::Y(4, 0), r, stage);
        t.set_number(GridCol::Y(5, 0), r, treated);
    }
    t
}

/// Count outcomes with dose and age covariates for Poisson regression.
fn mv_poisson_events(nz: &mut Noise) -> DataTable {
    let names = ["Dose", "Age", "Exposure", "Events"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 30);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    for r in 0..30 {
        let dose = [0.0, 5.0, 10.0, 20.0, 40.0][r % 5];
        let age = (35.0 + 35.0 * (0.5 + 0.5 * nz.next())).round();
        let exposure = (1.0 + 2.0 * (0.5 + 0.5 * nz.next())).max(0.5);
        let lambda = exposure * (0.2 + 0.035 * dose + 0.015 * (age - 45.0)).exp();
        let count = (lambda + lambda.sqrt() * nz.next()).round().max(0.0);
        t.set_number(GridCol::Y(0, 0), r, dose);
        t.set_number(GridCol::Y(1, 0), r, age);
        t.set_number(GridCol::Y(2, 0), r, exposure);
        t.set_number(GridCol::Y(3, 0), r, count);
    }
    t
}

/// Ticks counted on 40 voles trapped in a meadow or a forest: counts far more variable than a
/// Poisson distribution allows (negative binomial regression).
fn mv_ticks() -> DataTable {
    /// Weight (g) and number of ticks of each vole; meadow and forest alternate.
    const VOLES: [(f64, f64); 40] = [
        (22.1, 2.0),
        (25.8, 6.0),
        (15.3, 0.0),
        (26.4, 2.0),
        (20.8, 2.0),
        (18.4, 2.0),
        (18.4, 4.0),
        (17.5, 5.0),
        (20.3, 0.0),
        (23.7, 3.0),
        (22.9, 2.0),
        (23.0, 3.0),
        (15.6, 1.0),
        (16.0, 1.0),
        (26.0, 0.0),
        (24.1, 0.0),
        (28.0, 0.0),
        (24.9, 7.0),
        (17.7, 2.0),
        (25.1, 1.0),
        (23.0, 1.0),
        (21.7, 15.0),
        (18.4, 1.0),
        (21.0, 5.0),
        (20.5, 1.0),
        (23.9, 1.0),
        (21.4, 2.0),
        (26.1, 8.0),
        (18.5, 1.0),
        (22.5, 2.0),
        (22.6, 1.0),
        (18.2, 2.0),
        (17.2, 1.0),
        (24.2, 0.0),
        (22.7, 1.0),
        (20.5, 4.0),
        (22.3, 1.0),
        (18.8, 2.0),
        (21.8, 4.0),
        (19.1, 2.0),
    ];
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 3, 40);
    for (d, name) in ["Ticks", "Habitat", "Weight"].into_iter().enumerate() {
        t.datasets[d].title = name.into();
    }
    t.datasets[1].levels = vec!["Meadow".into(), "Forest".into()];
    for (r, (weight, ticks)) in VOLES.into_iter().enumerate() {
        t.row_titles[r] = format!("Vole {}", r + 1);
        t.set_number(GridCol::Y(0, 0), r, ticks);
        t.set_text(GridCol::Y(1, 0), r, if r % 2 == 0 { "Meadow" } else { "Forest" });
        t.set_number(GridCol::Y(2, 0), r, weight);
    }
    t
}

/// Four radiologists classify the same 20 chest X-rays into three categories (Fleiss' kappa).
fn mv_radiologists() -> DataTable {
    const READINGS: [[&str; 4]; 20] = [
        ["N", "N", "N", "N"],
        ["N", "N", "N", "N"],
        ["N", "N", "P", "N"],
        ["P", "P", "P", "P"],
        ["P", "O", "P", "P"],
        ["P", "P", "N", "P"],
        ["O", "O", "O", "O"],
        ["O", "O", "O", "P"],
        ["N", "P", "N", "P"],
        ["N", "N", "N", "N"],
        ["P", "P", "P", "P"],
        ["O", "N", "O", "P"],
        ["N", "N", "N", "O"],
        ["P", "O", "O", "P"],
        ["N", "N", "N", "N"],
        ["P", "P", "P", "P"],
        ["O", "O", "N", "O"],
        ["N", "P", "N", "N"],
        ["P", "P", "O", "P"],
        ["O", "N", "N", "O"],
    ];
    let mut t = DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, 4, 20);
    for d in 0..4 {
        t.datasets[d].title = format!("Radiologist {}", d + 1);
        t.datasets[d].levels = vec!["Normal".into(), "Pneumonia".into(), "Other finding".into()];
    }
    for (r, row) in READINGS.iter().enumerate() {
        t.row_titles[r] = format!("X-ray {}", r + 1);
        for (d, code) in row.iter().enumerate() {
            let category = match *code {
                "N" => "Normal",
                "P" => "Pneumonia",
                _ => "Other finding",
            };
            t.set_text(GridCol::Y(d, 0), r, category);
        }
    }
    t
}

/// Three cardiac biomarkers measured in 48 patients evaluated for acute coronary syndrome
/// (comparing correlated ROC curves with DeLong's test, or comparing cohorts).
fn mv_cardiac_roc(nz: &mut Noise) -> DataTable {
    let names = ["Diagnosis", "Troponin", "Copeptin", "CRP", "Cohort"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 48);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    t.datasets[4].levels = vec!["Center A".into(), "Center B".into()];
    for r in 0..48 {
        let patient = r >= 24;
        t.row_titles[r] = format!("P{:02}", r + 1);
        t.set_number(GridCol::Y(0, 0), r, if patient { 1.0 } else { 0.0 });
        // Shared latent severity creates realistic correlation across biomarkers.
        let severity = nz.next();
        let trop = if patient {
            42.0 + 18.0 * severity + 16.0 * nz.next()
        } else {
            11.0 + 6.0 * severity + 11.0 * nz.next()
        };
        let copeptin = if patient {
            28.0 + 12.0 * severity + 15.0 * nz.next()
        } else {
            13.0 + 8.0 * severity + 13.0 * nz.next()
        };
        let crp = if patient {
            19.0 + 7.0 * severity + 12.0 * nz.next()
        } else {
            11.0 + 6.0 * severity + 12.0 * nz.next()
        };
        t.set_number(GridCol::Y(1, 0), r, trop.max(0.5));
        t.set_number(GridCol::Y(2, 0), r, copeptin.max(0.5));
        t.set_number(GridCol::Y(3, 0), r, crp.max(0.2));
        t.set_text(GridCol::Y(4, 0), r, if r % 2 == 0 { "Center A" } else { "Center B" });
    }
    t
}

/// Grip strength, arterial stiffness (pulse wave velocity) and age in 40 adults:
/// a strong apparent link that disappears once age is controlled for.
fn mv_partial_age(nz: &mut Noise) -> DataTable {
    let names = ["Grip strength (kg)", "Arterial stiffness (m/s)", "Age (years)"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 40);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    for r in 0..40 {
        t.row_titles[r] = format!("S{:02}", r + 1);
        let age = (24.0 + (r as f64) * 1.4 + 2.5 * nz.next()).clamp(22.0, 80.0).round();
        let grip = 47.0 - 0.36 * (age - 25.0) + 5.2 * nz.next();
        let pwv = 6.1 + 0.095 * (age - 25.0) + 1.1 * nz.next();
        t.set_number(GridCol::Y(0, 0), r, grip.max(15.0));
        t.set_number(GridCol::Y(1, 0), r, pwv.max(4.5));
        t.set_number(GridCol::Y(2, 0), r, age);
    }
    t
}

/// Eight-item fatigue questionnaire (1–5 Likert scale, 50 respondents) where item Q5
/// ("I feel full of energy") is reverse-worded relative to the other seven items.
fn mv_fatigue_questionnaire(nz: &mut Noise) -> DataTable {
    let names = ["Q1", "Q2", "Q3", "Q4", "Q5", "Q6", "Q7", "Q8"];
    let mut t =
        DataTable::new(TableKind::MultipleVariables, YFormat::Replicates, 1, names.len(), 50);
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    let loadings = [1.20, 1.05, 1.15, 0.95, -1.10, 1.10, 0.90, 1.00];
    let offsets = [3.1, 2.9, 3.2, 2.8, 3.0, 3.1, 2.7, 3.0];
    let noise_sd = [0.65, 0.75, 0.70, 0.85, 0.70, 0.75, 0.90, 0.80];
    for r in 0..50 {
        t.row_titles[r] = format!("R{:02}", r + 1);
        // Latent fatigue factor spanning roughly [-1.6, +1.6].
        let f = 1.1 * nz.next() + 0.7 * nz.next();
        for d in 0..8 {
            let raw = offsets[d] + loadings[d] * f + noise_sd[d] * nz.next();
            let score = raw.round().clamp(1.0, 5.0);
            t.set_number(GridCol::Y(d, 0), r, score);
        }
    }
    t
}

/// Crossover study of symptom relief (0 = no relief, 1 = relief) across four treatments
/// evaluated in the same 24 patients (Cochran's Q test and pairwise McNemar comparisons).
fn mv_cochran_relief() -> DataTable {
    let names = ["Placebo", "Drug A", "Drug B", "Combination"];
    #[rustfmt::skip]
    let rows: [[u8; 4]; 24] = [
        [0, 0, 1, 1], [0, 1, 1, 1], [0, 0, 0, 1], [1, 1, 1, 1],
        [0, 1, 0, 1], [0, 0, 1, 1], [0, 0, 0, 0], [1, 1, 1, 1],
        [0, 1, 1, 1], [0, 0, 1, 0], [0, 1, 1, 1], [0, 0, 1, 1],
        [1, 0, 1, 1], [0, 1, 1, 1], [0, 0, 0, 1], [0, 1, 1, 1],
        [0, 0, 1, 1], [1, 1, 1, 1], [0, 0, 1, 1], [0, 1, 0, 1],
        [0, 0, 0, 0], [0, 1, 1, 1], [0, 1, 1, 1], [0, 0, 1, 1],
    ];
    let mut t = DataTable::new(
        TableKind::MultipleVariables,
        YFormat::Replicates,
        1,
        names.len(),
        rows.len(),
    );
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    for (r, row) in rows.iter().enumerate() {
        t.row_titles[r] = format!("P{:02}", r + 1);
        for (d, &v) in row.iter().enumerate() {
            t.set_number(GridCol::Y(d, 0), r, f64::from(v));
        }
    }
    t
}

/// Multicenter clinical trial across four hospitals (360 patients, aggregated cell counts):
/// illustrates confounding by center (Simpson's paradox) where the naive pooled odds ratio is
/// below 1 (0.88) while the treatment raises recovery odds consistently (~2.5–2.7×) within every
/// hospital (Cochran–Mantel–Haenszel test and Breslow–Day homogeneity test).
fn mv_cmh_hospitals() -> DataTable {
    let names = ["Hospital", "Treatment", "Outcome", "Patients"];
    let rows: [(&str, &str, &str, f64); 16] = [
        ("Hospital A", "New drug", "Recovered", 22.0),
        ("Hospital A", "New drug", "Not recovered", 3.0),
        ("Hospital A", "Standard", "Recovered", 48.0),
        ("Hospital A", "Standard", "Not recovered", 17.0),
        ("Hospital B", "New drug", "Recovered", 25.0),
        ("Hospital B", "New drug", "Not recovered", 10.0),
        ("Hospital B", "Standard", "Recovered", 30.0),
        ("Hospital B", "Standard", "Not recovered", 30.0),
        ("Hospital C", "New drug", "Recovered", 24.0),
        ("Hospital C", "New drug", "Not recovered", 36.0),
        ("Hospital C", "Standard", "Recovered", 6.0),
        ("Hospital C", "Standard", "Not recovered", 24.0),
        ("Hospital D", "New drug", "Recovered", 14.0),
        ("Hospital D", "New drug", "Not recovered", 51.0),
        ("Hospital D", "Standard", "Recovered", 2.0),
        ("Hospital D", "Standard", "Not recovered", 18.0),
    ];
    let mut t = DataTable::new(
        TableKind::MultipleVariables,
        YFormat::Replicates,
        1,
        names.len(),
        rows.len(),
    );
    for (d, n) in names.iter().enumerate() {
        t.datasets[d].title = (*n).into();
    }
    t.datasets[0].levels =
        vec!["Hospital A".into(), "Hospital B".into(), "Hospital C".into(), "Hospital D".into()];
    t.datasets[1].levels = vec!["New drug".into(), "Standard".into()];
    t.datasets[2].levels = vec!["Recovered".into(), "Not recovered".into()];
    for (r, (hosp, trt, out, count)) in rows.iter().enumerate() {
        t.row_titles[r] = format!("Row {:02}", r + 1);
        t.set_text(GridCol::Y(0, 0), r, hosp);
        t.set_text(GridCol::Y(1, 0), r, trt);
        t.set_text(GridCol::Y(2, 0), r, out);
        t.set_number(GridCol::Y(3, 0), r, *count);
    }
    t
}

/// Builds an unrounded Nested sample table for `index`.
fn sample_nested(index: usize, nz: &mut Noise) -> Option<DataTable> {
    Some(match index {
        0 => {
            let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, 3, 2, 4);
            t.datasets[0].title = "Control".into();
            t.datasets[1].title = "Treated".into();
            for d in 0..2 {
                for s in 0..3 {
                    let animal = 10.0 + 2.5 * d as f64 + 0.8 * nz.next();
                    let v: Vec<f64> = (0..4).map(|_| animal + 0.4 * nz.next()).collect();
                    fill(&mut t, d, s, &v);
                }
            }
            t
        }
        1 => {
            let mut t = DataTable::new(TableKind::Nested, YFormat::Replicates, 3, 3, 4);
            for (d, name) in ["Vehicle", "Low dose", "High dose"].iter().enumerate() {
                t.datasets[d].title = (*name).into();
                for s in 0..3 {
                    let litter = 22.0 + 4.5 * d as f64 + 1.6 * nz.next();
                    let v: Vec<f64> = (0..4).map(|_| litter + 0.7 * nz.next()).collect();
                    fill(&mut t, d, s, &v);
                }
            }
            t
        }
        _ => return None,
    })
}

/// Dispatches to the raw (unrounded) sample builder for `(kind, index)`.
fn sample_raw(kind: TableKind, index: usize) -> Option<DataTable> {
    let mut nz = Noise(0);
    match kind {
        TableKind::XY => sample_xy(index, &mut nz),
        TableKind::Column => sample_column(index, &mut nz),
        TableKind::Grouped => sample_grouped(index, &mut nz),
        TableKind::Contingency => sample_contingency(index),
        TableKind::Survival => sample_survival(index, &mut nz),
        TableKind::PartsOfWhole => sample_parts(index),
        TableKind::MultipleVariables => sample_multivariate(index, &mut nz),
        TableKind::Nested => sample_nested(index, &mut nz),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_exists() {
        let mut total = 0;
        for &kind in &TableKind::ALL {
            for i in 0..sample_names(kind).len() {
                let t = sample(kind, i).unwrap_or_else(|| panic!("{kind:?} {i}"));
                assert_eq!(t.kind, kind);
                assert!(t.used_rows() > 0);
                total += 1;
            }
            assert!(sample(kind, sample_names(kind).len()).is_none());
        }
        assert_eq!(total, 44);
    }

    #[test]
    fn cmh_hospitals_sample_shows_simpsons_paradox() {
        let t = sample(TableKind::MultipleVariables, 10).unwrap();
        let def = variance_analysis::find("cmh").unwrap();
        let book = variance_analysis::run(
            def,
            &t,
            &[],
            &variance_core::ParamSet::new(),
            &variance_core::Project::new(),
            "Hospitals",
            None,
        )
        .unwrap();
        let tab = &book.tabs[0];
        let cmh = tab.find("CMH chi-square").unwrap().cells[0].as_f64().unwrap();
        let pv = tab.find("P value").unwrap().cells[0].as_f64().unwrap();
        let cor =
            tab.find("Common odds ratio (Mantel-Haenszel)").unwrap().cells[0].as_f64().unwrap();
        let crude = tab.find("Crude (pooled) odds ratio").unwrap().cells[0].as_f64().unwrap();
        let bd = tab.find("Breslow-Day chi-square").unwrap().cells[0].as_f64().unwrap();
        assert!((cmh - 10.198_731_356_632).abs() < 1e-10);
        assert!((pv - 0.001_405_373_031_01).abs() < 1e-11);
        assert!((cor - 2.562_247_905_039).abs() < 1e-10);
        assert!(crude < 1.0 && cor > 2.5);
        assert!((bd - 0.011_124_793_622).abs() < 1e-10);
        assert!(!book.outputs.is_empty());
    }

    #[test]
    fn cochran_relief_sample_separates_treatments() {
        let t = sample(TableKind::MultipleVariables, 9).unwrap();
        let def = variance_analysis::find("cochran_q").unwrap();
        let book = variance_analysis::run(
            def,
            &t,
            &[],
            &variance_core::ParamSet::new(),
            &variance_core::Project::new(),
            "Relief",
            None,
        )
        .unwrap();
        let q = book.tabs[0].find("Cochran's Q").unwrap().cells[0].as_f64().unwrap();
        let pv = book.tabs[0].find("P value").unwrap().cells[0].as_f64().unwrap();
        assert!(q > 20.0, "expected strong treatment effect: Q = {q}");
        assert!(pv < 1e-4, "expected P < 1e-4: P = {pv}");
    }

    #[test]
    fn fatigue_questionnaire_flags_q5_and_reverses_cleanly() {
        let t = sample(TableKind::MultipleVariables, 8).unwrap();
        let def = variance_analysis::find("cronbach").unwrap();
        let raw = variance_analysis::run(
            def,
            &t,
            &[],
            &variance_core::ParamSet::new(),
            &variance_core::Project::new(),
            "Fatigue",
            None,
        )
        .unwrap();
        assert_eq!(
            raw.tabs[0].find("Items flagged for reversal").unwrap().cells[0],
            variance_core::results::ResultValue::Text("Q5".into())
        );
        let a_raw = raw.tabs[0].find("Cronbach's alpha (raw)").unwrap().cells[0].as_f64().unwrap();
        let mut p = variance_core::ParamSet::new();
        p.set_str("reverse", "auto");
        let rev = variance_analysis::run(
            def,
            &t,
            &[],
            &p,
            &variance_core::Project::new(),
            "Fatigue",
            None,
        )
        .unwrap();
        let a_rev = rev.tabs[0].find("Cronbach's alpha (raw)").unwrap().cells[0].as_f64().unwrap();
        let om_rev =
            rev.tabs[0].find("McDonald's omega total (raw)").unwrap().cells[0].as_f64().unwrap();
        assert!((a_raw - 0.788_182_537_589_026_3).abs() < 1e-12);
        assert!((a_rev - 0.951_247_690_639_902_6).abs() < 1e-12);
        assert!((om_rev - 0.954_304_123_941_867_7).abs() < 1e-6);
    }

    #[test]
    fn partial_age_sample_confounding_disappears() {
        let t = sample(TableKind::MultipleVariables, 7).unwrap();
        let def = variance_analysis::find("partial_corr").unwrap();
        let book = variance_analysis::run(
            def,
            &t,
            &[],
            &variance_core::ParamSet::new(),
            &variance_core::Project::new(),
            "Confounding",
            None,
        )
        .unwrap();
        let tab = &book.tabs[0];
        let r_row = tab.find("r").unwrap();
        let p_row = tab.find("P value").unwrap();
        let r_part = r_row.cells[0].as_f64().unwrap();
        let r_simp = r_row.cells[1].as_f64().unwrap();
        let p_part = p_row.cells[0].as_f64().unwrap();
        let p_simp = p_row.cells[1].as_f64().unwrap();
        assert!((r_simp - (-0.820_997_123_932_532_9)).abs() < 1e-12);
        assert!(p_simp < 1e-9);
        assert!((r_part - 0.048_941_489_144_631_686).abs() < 1e-12);
        assert!((p_part - 0.767_327_301_111_681_2).abs() < 1e-12);
    }

    #[test]
    fn cardiac_roc_sample_separates_biomarkers() {
        let t = sample(TableKind::MultipleVariables, 6).unwrap();
        let def = variance_analysis::find("roc_compare").unwrap();
        let book = variance_analysis::run(
            def,
            &t,
            &[],
            &variance_core::ParamSet::new(),
            &variance_core::Project::new(),
            "Cardiac",
            None,
        )
        .unwrap();
        let areas = &book.tabs[0];
        let trop = areas.find("Troponin").unwrap().cells[0].as_f64().unwrap();
        let cop = areas.find("Copeptin").unwrap().cells[0].as_f64().unwrap();
        let crp = areas.find("CRP").unwrap().cells[0].as_f64().unwrap();
        assert!(trop > cop && cop > crp && crp > 0.6);
        assert!(book.tabs.iter().any(|tb| tb.name == "Global test"));
    }
}
