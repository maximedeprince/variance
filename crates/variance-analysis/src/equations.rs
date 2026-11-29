//! Library of regression equations (18 families) with rules for initial values,
//! default constraints and derived parameters.
//!
//! Initial-value rules are expressions of the data-derived variables `XMIN XMAX XMID
//! XMEAN YMIN YMAX YMID YMEAN YRANGE XRANGE XATYMID YATXMIN YATXMAX SLOPE INTERCEPT`.

use variance_expr::Program;

/// One library equation.
#[derive(Debug, Clone, Copy)]
pub struct LibEquation {
    /// Family (folder).
    pub family: &'static str,
    /// Name.
    pub name: &'static str,
    /// Equation text.
    pub source: &'static str,
    /// Initial value rules `(parameter, expression)`.
    pub init: &'static [(&'static str, &'static str)],
    /// Parameters constrained to constants by default (value from the initial rule).
    pub fixed: &'static [&'static str],
    /// Parameters whose value comes from the data set column title.
    pub column_title: &'static [&'static str],
    /// Derived parameters `(name, expression of the parameters)`.
    pub derived: &'static [(&'static str, &'static str)],
}

const fn eq(
    family: &'static str,
    name: &'static str,
    source: &'static str,
    init: &'static [(&'static str, &'static str)],
) -> LibEquation {
    LibEquation { family, name, source, init, fixed: &[], column_title: &[], derived: &[] }
}

/// Initial value rules of the sigmoidal dose-response equations.
const SIG_INIT: &[(&str, &str)] = &[
    ("Bottom", "YMIN"),
    ("Top", "YMAX"),
    ("LogEC50", "XATYMID"),
    ("LogIC50", "XATYMID"),
    ("EC50", "XATYMID"),
    ("IC50", "XATYMID"),
    ("HillSlope", "IF(SLOPE<0,-1,1)"),
];
/// EC50 derived from the fitted logarithm.
const LOG_EC50: &[(&str, &str)] = &[("EC50", "10^LogEC50")];
/// IC50 derived from the fitted logarithm.
const LOG_IC50: &[(&str, &str)] = &[("IC50", "10^LogIC50")];
/// Initial value rules of the exponential decay and growth equations.
const DECAY: &[(&str, &str)] =
    &[("Y0", "YATXMIN"), ("Plateau", "YATXMAX"), ("K", "4/XRANGE"), ("X0", "XMIN")];
/// Half-life and time constant derived from the rate constant K.
const HALF_LIFE: &[(&str, &str)] = &[("HalfLife", "ln(2)/K"), ("Tau", "1/K")];
/// Initial value rules of the lines and polynomials: the straight line through the data, then zero
/// for the terms of higher degree.
const POLY: &[(&str, &str)] = &[
    ("A", "INTERCEPT"),
    ("B", "SLOPE"),
    ("B0", "INTERCEPT"),
    ("B1", "SLOPE"),
    ("C", "0"),
    ("D", "0"),
    ("E", "0"),
    ("F", "0"),
    ("G", "0"),
    ("B2", "0"),
    ("B3", "0"),
    ("B4", "0"),
    ("B5", "0"),
    ("B6", "0"),
    ("MeanX", "XMEAN"),
];
/// Initial value rules of the Gaussian (bell-shaped) equations.
const GAUSS: &[(&str, &str)] = &[
    ("Amplitude", "YMAX"),
    ("Mean", "XATYMID"),
    ("SD", "XRANGE/6"),
    ("N", "YMAX"),
    ("Center", "XATYMID"),
    ("Width", "XRANGE/6"),
];
/// Initial value rules of the sine waves.
const SINE: &[(&str, &str)] = &[
    ("Amplitude", "YRANGE/2"),
    ("Wavelength", "XRANGE/2"),
    ("PhaseShift", "0"),
    ("Baseline", "YMEAN"),
    ("K", "1/XRANGE"),
];
/// Initial value rules of the enzyme kinetics equations.
const MM: &[(&str, &str)] = &[
    ("Vmax", "YMAX"),
    ("Km", "XATYMID"),
    ("Khalf", "XATYMID"),
    ("h", "1"),
    ("Ki", "XMAX"),
    ("Et", "1"),
    ("kcat", "YMAX"),
    ("Alpha", "1"),
    ("AlphaKi", "XMAX"),
    ("Vo", "YMAX"),
    ("S", "1"),
];

/// The complete library, in display order.
pub static LIBRARY: &[LibEquation] = &[
    // ---------------- Lines and polynomials ----------------
    eq(
        "Lines and polynomials",
        "Straight line",
        "Y = YIntercept + Slope*X",
        &[("YIntercept", "INTERCEPT"), ("Slope", "SLOPE")],
    ),
    eq("Lines and polynomials", "Line through the origin", "Y = Slope*X", &[("Slope", "SLOPE")]),
    eq("Lines and polynomials", "Horizontal line", "Y = Mean + 0*X", &[("Mean", "YMEAN")]),
    LibEquation {
        fixed: &["X0", "Y0"],
        ..eq(
            "Lines and polynomials",
            "Line through a fixed point (X0, Y0)",
            "Y = Slope*(X - X0) + Y0",
            &[("Slope", "SLOPE"), ("X0", "0"), ("Y0", "0")],
        )
    },
    eq(
        "Lines and polynomials",
        "Line on log Y",
        "Y = 10^(YIntercept + Slope*X)",
        &[("YIntercept", "0"), ("Slope", "0.1")],
    ),
    eq(
        "Lines and polynomials",
        "Line on log X and log Y",
        "Y = 10^(YIntercept + Slope*log(X))",
        &[("YIntercept", "0"), ("Slope", "1")],
    ),
    eq(
        "Lines and polynomials",
        "Two-segment line",
        "Y1 = Intercept1 + Slope1*X\nYatX0 = Slope1*X0 + Intercept1\nY2 = YatX0 + Slope2*(X - X0)\nY = IF(X<X0, Y1, Y2)",
        &[("Intercept1", "INTERCEPT"), ("Slope1", "SLOPE"), ("Slope2", "SLOPE"), ("X0", "XMID")],
    ),
    eq(
        "Lines and polynomials",
        "Hinge (two joined segments)",
        "Y = Yhinge + Slope1*(X-X0) + (Slope2-Slope1)*Delta*ln(1+exp((X-X0)/Delta))",
        &[
            ("Yhinge", "YMID"),
            ("Slope1", "SLOPE"),
            ("Slope2", "SLOPE"),
            ("X0", "XMID"),
            ("Delta", "XRANGE/20"),
        ],
    ),
    eq(
        "Lines and polynomials",
        "Two crossing lines",
        "Y = IF(X<Xcross, Ycross + (X-Xcross)*Slope1, Ycross + (X-Xcross)*Slope2)",
        &[("Xcross", "XMID"), ("Ycross", "YMID"), ("Slope1", "SLOPE"), ("Slope2", "SLOPE")],
    ),
    eq("Lines and polynomials", "Polynomial, degree 1", "Y = B0 + B1*X", POLY),
    eq("Lines and polynomials", "Polynomial, degree 2", "Y = B0 + B1*X + B2*X^2", POLY),
    eq("Lines and polynomials", "Polynomial, degree 3", "Y = B0 + B1*X + B2*X^2 + B3*X^3", POLY),
    eq(
        "Lines and polynomials",
        "Polynomial, degree 4",
        "Y = B0 + B1*X + B2*X^2 + B3*X^3 + B4*X^4",
        POLY,
    ),
    eq(
        "Lines and polynomials",
        "Polynomial, degree 5",
        "Y = B0 + B1*X + B2*X^2 + B3*X^3 + B4*X^4 + B5*X^5",
        POLY,
    ),
    eq(
        "Lines and polynomials",
        "Polynomial, degree 6",
        "Y = B0 + B1*X + B2*X^2 + B3*X^3 + B4*X^4 + B5*X^5 + B6*X^6",
        POLY,
    ),
    LibEquation {
        fixed: &["MeanX"],
        ..eq(
            "Lines and polynomials",
            "Centered polynomial, degree 2",
            "Y = B0 + B1*(X - MeanX) + B2*(X - MeanX)^2",
            POLY,
        )
    },
    LibEquation {
        fixed: &["MeanX"],
        ..eq(
            "Lines and polynomials",
            "Centered polynomial, degree 3",
            "Y = B0 + B1*(X - MeanX) + B2*(X - MeanX)^2 + B3*(X - MeanX)^3",
            POLY,
        )
    },
    eq(
        "Lines and polynomials",
        "Power series",
        "Y = A*X^B + C*X^D",
        &[("A", "1"), ("B", "1"), ("C", "0"), ("D", "2")],
    ),
    // ---------------- Exponentials ----------------
    LibEquation {
        derived: HALF_LIFE,
        ..eq(
            "Exponentials",
            "Exponential decay, one phase",
            "Y = (Y0 - Plateau)*exp(-K*X) + Plateau",
            DECAY,
        )
    },
    LibEquation {
        derived: &[("HalfLifeFast", "ln(2)/KFast"), ("HalfLifeSlow", "ln(2)/KSlow")],
        ..eq(
            "Exponentials",
            "Exponential decay, two phases",
            "SpanFast = (Y0-Plateau)*PercentFast*.01\nSpanSlow = (Y0-Plateau)*(100-PercentFast)*.01\nY = Plateau + SpanFast*exp(-KFast*X) + SpanSlow*exp(-KSlow*X)",
            &[
                ("Y0", "YATXMIN"),
                ("Plateau", "YATXMAX"),
                ("PercentFast", "50"),
                ("KFast", "10/XRANGE"),
                ("KSlow", "1/XRANGE"),
            ],
        )
    },
    eq(
        "Exponentials",
        "Exponential decay, three phases",
        "YFast = (Y0-Plateau)*PercentFast*.01*exp(-KFast*X)\nYSlow = (Y0-Plateau)*PercentSlow*.01*exp(-KSlow*X)\nYMedium = (Y0-Plateau)*(100-PercentFast-PercentSlow)*.01*exp(-KMedium*X)\nY = Plateau + YFast + YMedium + YSlow",
        &[
            ("Y0", "YATXMIN"),
            ("Plateau", "YATXMAX"),
            ("PercentFast", "33"),
            ("PercentSlow", "33"),
            ("KFast", "30/XRANGE"),
            ("KMedium", "5/XRANGE"),
            ("KSlow", "1/XRANGE"),
        ],
    ),
    LibEquation {
        derived: HALF_LIFE,
        fixed: &["X0"],
        ..eq(
            "Exponentials",
            "Exponential decay after a lag",
            "Y = IF(X<X0, Y0, Plateau+(Y0-Plateau)*exp(-K*(X-X0)))",
            DECAY,
        )
    },
    LibEquation {
        derived: HALF_LIFE,
        ..eq(
            "Exponentials",
            "Exponential rise, one phase",
            "Y = Y0 + (Plateau-Y0)*(1-exp(-K*X))",
            DECAY,
        )
    },
    eq(
        "Exponentials",
        "Exponential rise, two phases",
        "SpanFast = (Plateau-Y0)*PercentFast*.01\nSpanSlow = (Plateau-Y0)*(100-PercentFast)*.01\nY = Y0 + SpanFast*(1-exp(-KFast*X)) + SpanSlow*(1-exp(-KSlow*X))",
        &[
            ("Y0", "YATXMIN"),
            ("Plateau", "YATXMAX"),
            ("PercentFast", "50"),
            ("KFast", "10/XRANGE"),
            ("KSlow", "1/XRANGE"),
        ],
    ),
    LibEquation {
        derived: HALF_LIFE,
        fixed: &["X0"],
        ..eq(
            "Exponentials",
            "Exponential rise after a lag",
            "Y = IF(X<X0, Y0, Y0 + (Plateau-Y0)*(1 - exp(-K*(X-X0))))",
            DECAY,
        )
    },
    LibEquation {
        derived: &[("DoublingTime", "ln(2)/K")],
        ..eq(
            "Exponentials",
            "Exponential growth",
            "Y = Y0*exp(K*X)",
            &[("Y0", GROWTH_Y0), ("K", "1/XRANGE")],
        )
    },
    // ---------------- Growth ----------------
    LibEquation {
        derived: &[("DoublingTime", "ln(2)/K")],
        ..eq(
            "Growth",
            "Malthusian growth",
            "Y = Y0*exp(K*X)",
            &[("Y0", GROWTH_Y0), ("K", "1/XRANGE")],
        )
    },
    eq(
        "Growth",
        "Exponential growth on log Y",
        "Y = LogY0 + X*K/ln(10)",
        &[("LogY0", "YATXMIN"), ("K", "1/XRANGE")],
    ),
    eq(
        "Growth",
        "Exponential approach to a plateau",
        "Y = YM - (YM-Y0)*exp(-K*X)",
        &[("YM", "YMAX"), ("Y0", "YATXMIN"), ("K", "4/XRANGE")],
    ),
    eq(
        "Growth",
        "Logistic growth",
        "Y = YM*Y0/((YM-Y0)*exp(-K*X) + Y0)",
        &[("YM", "YMAX"), ("Y0", GROWTH_Y0_YM), ("K", "4/XRANGE")],
    ),
    eq(
        "Growth",
        "Gompertz growth",
        "Y = YM*(Y0/YM)^(exp(-K*X))",
        &[("YM", "YMAX"), ("Y0", GROWTH_Y0_YM), ("K", "4/XRANGE")],
    ),
    eq(
        "Growth",
        "Beta growth then decline",
        "Y = Ym*(1 + (Te - X)/(Te - Tm))*(X/Te)^(Te/(Te-Tm))",
        &[("Ym", "YMAX"), ("Te", "XMAX"), ("Tm", "XMID")],
    ),
    // ---------------- Dose-response: agonists ----------------
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Dose-response: agonists",
            "Agonist, log dose, variable slope (4PL)",
            "Y = Bottom + (Top-Bottom)/(1+10^((LogEC50-X)*HillSlope))",
            SIG_INIT,
        )
    },
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Dose-response: agonists",
            "Agonist, log dose, slope 1 (3 parameters)",
            "Y = Bottom + (Top-Bottom)/(1+10^((LogEC50-X)))",
            SIG_INIT,
        )
    },
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Dose-response: agonists",
            "Agonist, log dose, 0-100%, variable slope",
            "Y = 100/(1+10^((LogEC50-X)*HillSlope))",
            SIG_INIT,
        )
    },
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Dose-response: agonists",
            "Agonist, log dose, 0-100%, slope 1",
            "Y = 100/(1+10^((LogEC50-X)))",
            SIG_INIT,
        )
    },
    eq(
        "Dose-response: agonists",
        "Agonist, linear dose, variable slope (4PL)",
        "Y = Bottom + (X^HillSlope)*(Top-Bottom)/(X^HillSlope + EC50^HillSlope)",
        SIG_INIT,
    ),
    eq(
        "Dose-response: agonists",
        "Agonist, linear dose, slope 1 (3 parameters)",
        "Y = Bottom + X*(Top-Bottom)/(EC50 + X)",
        SIG_INIT,
    ),
    eq(
        "Dose-response: agonists",
        "Agonist, linear dose, 0-100%, variable slope",
        "Y = 100*(X^HillSlope)/(EC50^HillSlope + (X^HillSlope))",
        SIG_INIT,
    ),
    eq(
        "Dose-response: agonists",
        "Agonist, linear dose, 0-100%, slope 1",
        "Y = 100*X/(EC50+X)",
        SIG_INIT,
    ),
    // ---------------- Dose-response: inhibitors ----------------
    LibEquation {
        derived: LOG_IC50,
        ..eq(
            "Dose-response: inhibitors",
            "Inhibitor, log dose, variable slope (4PL)",
            "Y = Bottom + (Top-Bottom)/(1+10^((LogIC50-X)*HillSlope))",
            &[("Bottom", "YMIN"), ("Top", "YMAX"), ("LogIC50", "XATYMID"), ("HillSlope", "-1")],
        )
    },
    LibEquation {
        derived: LOG_IC50,
        ..eq(
            "Dose-response: inhibitors",
            "Inhibitor, log dose, slope -1 (3 parameters)",
            "Y = Bottom + (Top-Bottom)/(1+10^((X-LogIC50)))",
            SIG_INIT,
        )
    },
    LibEquation {
        derived: LOG_IC50,
        ..eq(
            "Dose-response: inhibitors",
            "Inhibitor, log dose, 0-100%, variable slope",
            "Y = 100/(1+10^((LogIC50-X)*HillSlope))",
            &[("LogIC50", "XATYMID"), ("HillSlope", "-1")],
        )
    },
    LibEquation {
        derived: LOG_IC50,
        ..eq(
            "Dose-response: inhibitors",
            "Inhibitor, log dose, 0-100%, slope -1",
            "Y = 100/(1+10^((X-LogIC50)))",
            SIG_INIT,
        )
    },
    eq(
        "Dose-response: inhibitors",
        "Inhibitor, linear dose, variable slope (4PL)",
        "Y = Bottom + (Top-Bottom)/(1+(IC50/X)^HillSlope)",
        &[("Bottom", "YMIN"), ("Top", "YMAX"), ("IC50", "XATYMID"), ("HillSlope", "-1")],
    ),
    eq(
        "Dose-response: inhibitors",
        "Inhibitor, linear dose, slope -1 (3 parameters)",
        "Y = Bottom + (Top-Bottom)/(1+(X/IC50))",
        SIG_INIT,
    ),
    eq(
        "Dose-response: inhibitors",
        "Inhibitor, linear dose, 0-100%, variable slope",
        "Y = 100/(1+(IC50/X)^HillSlope)",
        &[("IC50", "XATYMID"), ("HillSlope", "-1")],
    ),
    eq(
        "Dose-response: inhibitors",
        "Inhibitor, linear dose, 0-100%, slope -1",
        "Y = 100/(1+X/IC50)",
        SIG_INIT,
    ),
    // ---------------- Dose-response: other models ----------------
    LibEquation {
        fixed: &["F"],
        derived: &[("ECF", "10^LogECF")],
        ..eq(
            "Dose-response: other models",
            "Effective concentration at F%, log dose",
            "LogEC50 = LogECF - (1/HillSlope)*log(F/(100-F))\nY = Bottom + (Top-Bottom)/(1+10^((LogEC50-X)*HillSlope))",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("LogECF", "XATYMID"),
                ("HillSlope", "IF(SLOPE<0,-1,1)"),
                ("F", "80"),
            ],
        )
    },
    eq(
        "Dose-response: other models",
        "Biphasic, log dose",
        "Span = Top - Bottom\nSection1 = Span*Frac/(1+10^((LogEC50_1-X)*nH1))\nSection2 = Span*(1-Frac)/(1+10^((LogEC50_2-X)*nH2))\nY = Bottom + Section1 + Section2",
        &[
            ("Bottom", "YMIN"),
            ("Top", "YMAX"),
            ("Frac", "0.5"),
            ("LogEC50_1", "XMIN + XRANGE/3"),
            ("LogEC50_2", "XMIN + 2*XRANGE/3"),
            ("nH1", "1"),
            ("nH2", "1"),
        ],
    ),
    eq(
        "Dose-response: other models",
        "Bell-shaped, log dose",
        "Span1 = Plateau1 - Dip\nSpan2 = Plateau2 - Dip\nSection1 = Span1/(1+10^((LogEC50_1-X)*nH1))\nSection2 = Span2/(1+10^((X-LogEC50_2)*nH2))\nY = Dip + Section1 + Section2",
        &[
            ("Dip", "YMAX"),
            ("Plateau1", "YATXMIN"),
            ("Plateau2", "YATXMAX"),
            ("LogEC50_1", "XMIN + XRANGE/3"),
            ("LogEC50_2", "XMIN + 2*XRANGE/3"),
            ("nH1", "1"),
            ("nH2", "1"),
        ],
    ),
    LibEquation {
        fixed: &["Fifty"],
        derived: &[("AbsoluteIC50", "10^LogAbsoluteIC50")],
        ..eq(
            "Dose-response: other models",
            "Absolute IC50, log dose",
            "Y = Bottom + (Top-Bottom)/(1+10^((LogAbsoluteIC50-X)*HillSlope + log((Top-Bottom)/(Fifty-Bottom)-1)))",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("LogAbsoluteIC50", "XATYMID"),
                ("HillSlope", "-1"),
                ("Fifty", "50"),
            ],
        )
    },
    LibEquation {
        column_title: &["B"],
        derived: &[("A2", "10^(-pA2)")],
        ..eq(
            "Dose-response: other models",
            "Schild shift of the EC50, log dose",
            "Antag = 1 + (B/(10^(-1*pA2)))^SchildSlope\nLogEC = LogEC50 + log(Antag)\nY = Bottom + (Top-Bottom)/(1+10^((LogEC-X)*HillSlope))",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("LogEC50", "XATYMID"),
                ("HillSlope", "1"),
                ("pA2", "-XMID"),
                ("SchildSlope", "1"),
                ("B", "0"),
            ],
        )
    },
    LibEquation {
        column_title: &["B"],
        ..eq(
            "Dose-response: other models",
            "Shift of the EC50, log dose",
            "LogEC = LogEC50 + B*log(EC50Ratio)\nY = Bottom + (Top-Bottom)/(1+10^((LogEC-X)*HillSlope))",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("LogEC50", "XATYMID"),
                ("HillSlope", "1"),
                ("EC50Ratio", "2"),
                ("B", "0"),
            ],
        )
    },
    eq(
        "Dose-response: other models",
        "Operational model (partial agonist), log dose",
        "Operate = (((10^logKA)+(10^X))/(10^(logtau+X)))^n\nY = Basal + (Effectmax-Basal)/(1+Operate)",
        &[
            ("Basal", "YMIN"),
            ("Effectmax", "YMAX"),
            ("logKA", "XATYMID"),
            ("logtau", "0"),
            ("n", "1"),
        ],
    ),
    LibEquation {
        fixed: &["F"],
        ..eq(
            "Dose-response: other models",
            "Effective concentration at F%, linear dose",
            "EC50 = ECF*(((100/F)-1)^(1/HillSlope))\nY = Bottom + (Top-Bottom)/(1+(EC50/X)^HillSlope)",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("ECF", "XATYMID"),
                ("HillSlope", "1"),
                ("F", "80"),
            ],
        )
    },
    eq(
        "Dose-response: other models",
        "Biphasic, linear dose",
        "Span = Top - Bottom\nSection1 = Span*Frac/(1+(EC50_1/X)^nH1)\nSection2 = Span*(1-Frac)/(1+(EC50_2/X)^nH2)\nY = Bottom + Section1 + Section2",
        &[
            ("Bottom", "YMIN"),
            ("Top", "YMAX"),
            ("Frac", "0.5"),
            ("EC50_1", "XMID/10"),
            ("EC50_2", "XMID"),
            ("nH1", "1"),
            ("nH2", "1"),
        ],
    ),
    eq(
        "Dose-response: other models",
        "Boltzmann sigmoid",
        "Y = Bottom + (Top-Bottom)/(1+exp((V50-X)/Slope))",
        &[("Bottom", "YMIN"), ("Top", "YMAX"), ("V50", "XATYMID"), ("Slope", "XRANGE/10")],
    ),
    // ---------------- Saturation binding ----------------
    eq(
        "Saturation binding",
        "Specific binding, one site",
        "Y = Bmax*X/(Kd + X)",
        &[("Bmax", "YMAX"), ("Kd", "XATYMID")],
    ),
    eq(
        "Saturation binding",
        "Total and nonspecific binding, one site",
        "Y = Bmax*X/(Kd + X) + NS*X + Background",
        &[("Bmax", "YMAX"), ("Kd", "XATYMID"), ("NS", "0"), ("Background", "0")],
    ),
    eq(
        "Saturation binding",
        "Specific binding, two sites",
        "Y = Bmax1*X/(Kd1 + X) + Bmax2*X/(Kd2 + X)",
        &[("Bmax1", "YMAX/2"), ("Bmax2", "YMAX/2"), ("Kd1", "XATYMID/10"), ("Kd2", "XATYMID*10")],
    ),
    eq(
        "Saturation binding",
        "Specific binding, cooperative (Hill)",
        "Y = Bmax*X^h/(Kd^h + X^h)",
        &[("Bmax", "YMAX"), ("Kd", "XATYMID"), ("h", "1")],
    ),
    // ---------------- Competition binding ----------------
    LibEquation {
        derived: LOG_IC50,
        ..eq(
            "Competition binding",
            "One-site competition, logIC50",
            "Y = Bottom + (Top-Bottom)/(1+10^(X-LogIC50))",
            SIG_INIT,
        )
    },
    LibEquation {
        fixed: &["HotNM", "HotKdNM"],
        derived: &[("Ki", "10^logKi")],
        ..eq(
            "Competition binding",
            "One-site competition, Ki",
            "LogEC50 = log(10^logKi*(1+HotNM/HotKdNM))\nY = Bottom + (Top-Bottom)/(1+10^(X-LogEC50))",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("logKi", "XATYMID"),
                ("HotNM", "1"),
                ("HotKdNM", "1"),
            ],
        )
    },
    eq(
        "Competition binding",
        "Two-site competition, logIC50",
        "Span = Top - Bottom\nPart1 = Span*FractionHi/(1+10^(X-LogIC50HI))\nPart2 = Span*(1-FractionHi)/(1+10^(X-LogIC50LO))\nY = Bottom + Part1 + Part2",
        &[
            ("Bottom", "YMIN"),
            ("Top", "YMAX"),
            ("FractionHi", "0.5"),
            ("LogIC50HI", "XATYMID - 1"),
            ("LogIC50LO", "XATYMID + 1"),
        ],
    ),
    // ---------------- Binding kinetics ----------------
    LibEquation {
        derived: &[("HalfLife", "ln(2)/K")],
        ..eq(
            "Binding kinetics",
            "Dissociation rate (koff)",
            "Y = (Y0-NS)*exp(-K*X) + NS",
            &[("Y0", "YATXMIN"), ("NS", "YATXMAX"), ("K", "4/XRANGE")],
        )
    },
    LibEquation {
        derived: &[("HalfTime", "ln(2)/Kob")],
        ..eq(
            "Binding kinetics",
            "Association, one ligand concentration",
            "Y = Ymax*(1 - exp(-1*Kob*X))",
            &[("Ymax", "YMAX"), ("Kob", "4/XRANGE")],
        )
    },
    LibEquation {
        fixed: &["HotNM", "Time0"],
        derived: &[("KdNM", "1e9*Koff/Kon")],
        ..eq(
            "Binding kinetics",
            "Association followed by dissociation",
            "Kob = Kon*HotNM*1e-9 + Koff\nKd = Koff/Kon\nEq = Bmax*HotNM/(HotNM + Kd*1e9)\nAssociation = Eq*(1-exp(-1*Kob*X))\nYatTime0 = Eq*(1-exp(-1*Kob*Time0))\nDissociation = YatTime0*exp(-1*Koff*(X-Time0))\nY = IF(X<Time0, Association, Dissociation) + NS",
            &[
                ("Kon", "1e8"),
                ("Koff", "0.1"),
                ("Bmax", "YMAX*2"),
                ("NS", "0"),
                ("HotNM", "1"),
                ("Time0", "XMID"),
            ],
        )
    },
    // ---------------- Enzyme kinetics ----------------
    eq("Enzyme kinetics", "Michaelis-Menten", "Y = Vmax*X/(Km + X)", MM),
    eq("Enzyme kinetics", "Allosteric kinetics (Hill)", "Y = Vmax*X^h/(Khalf^h + X^h)", MM),
    LibEquation {
        fixed: &["Et"],
        ..eq("Enzyme kinetics", "Michaelis-Menten with kcat", "Y = Et*kcat*X/(Km + X)", MM)
    },
    eq("Enzyme kinetics", "Substrate inhibition", "Y = Vmax*X/(Km + X*(1+X/Ki))", MM),
    // ---------------- Enzyme inhibition ----------------
    LibEquation {
        column_title: &["I"],
        ..eq(
            "Enzyme inhibition",
            "Competitive inhibition",
            "KmObs = Km*(1+I/Ki)\nY = Vmax*X/(KmObs + X)",
            MM,
        )
    },
    LibEquation {
        column_title: &["I"],
        ..eq(
            "Enzyme inhibition",
            "Noncompetitive inhibition",
            "Vmaxinh = Vmax/(1+I/Ki)\nY = Vmaxinh*X/(Km + X)",
            MM,
        )
    },
    LibEquation {
        column_title: &["I"],
        ..eq(
            "Enzyme inhibition",
            "Uncompetitive inhibition",
            "VmaxApp = Vmax/(1+I/AlphaKi)\nKmApp = Km/(1+I/AlphaKi)\nY = VmaxApp*X/(KmApp + X)",
            MM,
        )
    },
    LibEquation {
        column_title: &["I"],
        ..eq(
            "Enzyme inhibition",
            "Mixed inhibition",
            "VmaxApp = Vmax/(1+I/(Alpha*Ki))\nKmApp = Km*(1+I/Ki)/(1+I/(Alpha*Ki))\nY = VmaxApp*X/(KmApp + X)",
            MM,
        )
    },
    LibEquation {
        fixed: &["Et", "S", "Km"],
        ..eq(
            "Enzyme inhibition",
            "Tight-binding inhibition (Morrison)",
            "Q = Ki*(1+(S/Km))\nY = Vo*(1-((((Et+X+Q)-(((Et+X+Q)^2)-4*Et*X)^0.5))/(2*Et)))",
            MM,
        )
    },
    // ---------------- Peaks and distributions ----------------
    eq(
        "Peaks and distributions",
        "Gaussian peak",
        "Y = Amplitude*exp(-0.5*((X-Mean)/SD)^2)",
        GAUSS,
    ),
    eq(
        "Peaks and distributions",
        "Two Gaussian peaks",
        "One = Amplitude1*exp(-0.5*((X-Mean1)/SD1)^2)\nTwo = Amplitude2*exp(-0.5*((X-Mean2)/SD2)^2)\nY = One + Two",
        &[
            ("Amplitude1", "YMAX"),
            ("Amplitude2", "YMAX/2"),
            ("Mean1", "XMIN + XRANGE/3"),
            ("Mean2", "XMIN + 2*XRANGE/3"),
            ("SD1", "XRANGE/8"),
            ("SD2", "XRANGE/8"),
        ],
    ),
    eq(
        "Peaks and distributions",
        "Lognormal peak",
        "Y = (A/X)*exp(-0.5*(ln(X/GeoMean)/ln(GeoSD))^2)",
        &[("A", "YMAX*XATYMID"), ("GeoMean", "XATYMID"), ("GeoSD", "2")],
    ),
    eq(
        "Peaks and distributions",
        "Lorentzian peak",
        "Y = Amplitude/(1+((X-Center)/Width)^2)",
        GAUSS,
    ),
    eq(
        "Peaks and distributions",
        "Cumulative Gaussian, percent",
        "Y = 100*zdist((X-Mean)/SD)",
        GAUSS,
    ),
    eq("Peaks and distributions", "Cumulative Gaussian, fraction", "Y = zdist((X-Mean)/SD)", GAUSS),
    eq("Peaks and distributions", "Cumulative Gaussian, count", "Y = N*zdist((X-Mean)/SD)", GAUSS),
    // ---------------- Periodic functions ----------------
    eq(
        "Periodic functions",
        "Sine wave",
        "Y = Amplitude*sin((2*pi*X/Wavelength)+PhaseShift)",
        SINE,
    ),
    eq(
        "Periodic functions",
        "Sine wave with offset",
        "Y = Amplitude*sin((2*pi*X/Wavelength)+PhaseShift) + Baseline",
        SINE,
    ),
    eq(
        "Periodic functions",
        "Damped sine wave",
        "Y = Amplitude*exp(-K*X)*sin((2*pi*X/Wavelength)+PhaseShift)",
        SINE,
    ),
    eq(
        "Periodic functions",
        "Sinc function",
        "Y = IF(X=0, Amplitude, Amplitude*sin(2*pi*X/Wavelength)/(2*pi*X/Wavelength))",
        SINE,
    ),
    // ---------------- Linear-quadratic (radiobiology) ----------------
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ survival, fraction",
        "Y = exp(-1*(A*X + B*X^2))",
        &[("A", "0.1"), ("B", "0.01")],
    ),
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ survival, percent",
        "Y = 100*exp(-1*(A*X + B*X^2))",
        &[("A", "0.1"), ("B", "0.01")],
    ),
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ survival, count",
        "Y = Y0*exp(-1*(A*X + B*X^2))",
        &[("Y0", "YATXMIN"), ("A", "0.1"), ("B", "0.01")],
    ),
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ cell death, fraction",
        "Y = 1 - exp(-1*(A*X + B*X^2))",
        &[("A", "0.1"), ("B", "0.01")],
    ),
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ cell death, percent",
        "Y = 100 - 100*exp(-1*(A*X + B*X^2))",
        &[("A", "0.1"), ("B", "0.01")],
    ),
    eq(
        "Linear-quadratic (radiobiology)",
        "LQ cell death, count",
        "Y = Y0*(1 - exp(-1*(A*X + B*X^2)))",
        &[("Y0", "YMAX"), ("A", "0.1"), ("B", "0.01")],
    ),
    // ---------------- Standard curves ----------------
    eq(
        "Standard curves",
        "Standard curve: line",
        "Y = YIntercept + Slope*X",
        &[("YIntercept", "INTERCEPT"), ("Slope", "SLOPE")],
    ),
    eq(
        "Standard curves",
        "Standard curve: line on log X",
        "Y = YIntercept + Slope*log(X)",
        &[("YIntercept", "YMIN"), ("Slope", "YRANGE")],
    ),
    eq("Standard curves", "Standard curve: quadratic", "Y = B0 + B1*X + B2*X^2", POLY),
    eq("Standard curves", "Standard curve: cubic", "Y = B0 + B1*X + B2*X^2 + B3*X^3", POLY),
    eq(
        "Standard curves",
        "Standard curve: hyperbola",
        "Y = Bmax*X/(Kd + X)",
        &[("Bmax", "YMAX"), ("Kd", "XATYMID")],
    ),
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Standard curves",
            "Standard curve: 4PL, log dose",
            "Y = Bottom + (Top-Bottom)/(1+10^((LogEC50-X)*HillSlope))",
            SIG_INIT,
        )
    },
    eq(
        "Standard curves",
        "Standard curve: 4PL, linear dose",
        "Y = Bottom + (Top-Bottom)/(1+(EC50/X)^HillSlope)",
        SIG_INIT,
    ),
    LibEquation {
        derived: LOG_EC50,
        ..eq(
            "Standard curves",
            "Standard curve: 5PL, log dose",
            "LogXb = LogEC50 + (1/HillSlope)*log((2^(1/S))-1)\nNumerator = Top - Bottom\nDenominator = (1+10^((LogXb-X)*HillSlope))^S\nY = Bottom + (Numerator/Denominator)",
            &[
                ("Bottom", "YMIN"),
                ("Top", "YMAX"),
                ("LogEC50", "XATYMID"),
                ("HillSlope", "IF(SLOPE<0,-1,1)"),
                ("S", "1"),
            ],
        )
    },
    eq(
        "Standard curves",
        "Standard curve: 5PL, linear dose",
        "Y = Bottom + (Top-Bottom)/(1+(2^(1/S)-1)*((EC50/X)^HillSlope))^S",
        &[
            ("Bottom", "YMIN"),
            ("Top", "YMAX"),
            ("EC50", "XATYMID"),
            ("HillSlope", "IF(SLOPE<0,-1,1)"),
            ("S", "1"),
        ],
    ),
    eq(
        "Standard curves",
        "Standard curve: Padé (1,1)",
        "Y = (A0 + A1*X)/(1 + B1*X)",
        &[("A0", "INTERCEPT"), ("A1", "SLOPE"), ("B1", "0")],
    ),
];

/// Family names in display order.
pub fn families() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for e in LIBRARY {
        if !v.contains(&e.family) {
            v.push(e.family);
        }
    }
    v
}

/// Finds an equation by (case-insensitive) name.
pub fn find(name: &str) -> Option<&'static LibEquation> {
    LIBRARY.iter().find(|e| e.name.eq_ignore_ascii_case(name))
}

/// Data-derived variables available to initial value rules.
/// Starting value of Y0 for a growth curve: the size of the Y at the smallest X with the sign
/// of the Y at the largest X. A first point made negative by noise alone would otherwise
/// start a positive growth from a negative curve, which the fit can only leave by sending K
/// to −∞ (a degenerate curve that passes through the first point only).
const GROWTH_Y0: &str = "SIGN(YATXMAX)*ABS(YATXMIN)";

/// The same with the sign of YM (the largest Y), for the curves where Y0/YM must be positive.
const GROWTH_Y0_YM: &str = "SIGN(YMAX)*ABS(YATXMIN)";

/// Names a rule for initial or fixed values can use, each computed from the data set
/// (extremes, middles, means and ranges of X and Y, Y at the ends of X, line fit, size).
pub const RULE_VARIABLES: [&str; 16] = [
    "XMIN",
    "XMAX",
    "XMID",
    "XMEAN",
    "YMIN",
    "YMAX",
    "YMID",
    "YMEAN",
    "YRANGE",
    "XRANGE",
    "XATYMID",
    "YATXMIN",
    "YATXMAX",
    "SLOPE",
    "INTERCEPT",
    "N",
];

/// Computes the rule variables from data.
pub fn rule_values(x: &[f64], y: &[f64]) -> [f64; 16] {
    let n = x.len().min(y.len());
    if n == 0 {
        return [0.0, 1.0, 0.5, 0.5, 0.0, 1.0, 0.5, 0.5, 1.0, 1.0, 0.5, 0.0, 1.0, 1.0, 0.0, 0.0];
    }
    let fold = |v: &[f64], init: f64, f: fn(f64, f64) -> f64| v.iter().fold(init, |a, &b| f(a, b));
    let (xmin, xmax) = (fold(x, f64::INFINITY, f64::min), fold(x, f64::NEG_INFINITY, f64::max));
    let (ymin, ymax) = (fold(y, f64::INFINITY, f64::min), fold(y, f64::NEG_INFINITY, f64::max));
    let xmean = x.iter().sum::<f64>() / n as f64;
    let ymean = y.iter().sum::<f64>() / n as f64;
    let ymid = 0.5 * (ymin + ymax);
    let i_mid =
        (0..n).min_by(|&a, &b| (y[a] - ymid).abs().total_cmp(&(y[b] - ymid).abs())).unwrap_or(0);
    let i_xmin = (0..n).min_by(|&a, &b| x[a].total_cmp(&x[b])).unwrap_or(0);
    let i_xmax = (0..n).max_by(|&a, &b| x[a].total_cmp(&x[b])).unwrap_or(0);
    let sxx: f64 = x.iter().map(|v| (v - xmean).powi(2)).sum();
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - xmean) * (b - ymean)).sum();
    let slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let xrange = (xmax - xmin).abs().max(1e-12);
    [
        xmin,
        xmax,
        0.5 * (xmin + xmax),
        xmean,
        ymin,
        ymax,
        ymid,
        ymean,
        (ymax - ymin).abs().max(1e-12),
        xrange,
        x[i_mid],
        y[i_xmin],
        y[i_xmax],
        slope,
        ymean - slope * xmean,
        n as f64,
    ]
}

/// Checks an initial value rule: a number or an expression of the rule variables
/// ([`RULE_VARIABLES`]).
///
/// # Errors
///
/// Returns why the rule is not an expression, or the names it uses that are not rule
/// variables.
pub fn check_rule(rule: &str) -> Result<(), String> {
    let prog = Program::compile_expression(rule, &RULE_VARIABLES).map_err(|e| e.to_string())?;
    match prog.parameters() {
        [] => Ok(()),
        names => Err(format!(
            "{} is not a variable of the rules (XMIN, XMAX, YMIN, YMAX, XATYMID…)",
            names.join(", ")
        )),
    }
}

/// Evaluates an initial-value rule expression.
pub fn eval_rule(rule: &str, values: &[f64; 16]) -> Option<f64> {
    let prog = Program::compile_expression(rule, &RULE_VARIABLES).ok()?;
    if !prog.parameters().is_empty() {
        return None;
    }
    let v = prog.eval(values, &[]);
    v.is_finite().then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use variance_expr::Equation;

    #[test]
    fn every_library_equation_parses_and_has_rules() {
        let v = rule_values(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]);
        for e in LIBRARY {
            let eq = Equation::parse(e.source).unwrap_or_else(|err| panic!("{}: {err}", e.name));
            for p in eq.parameters() {
                if e.column_title.iter().any(|c| c.eq_ignore_ascii_case(p)) {
                    continue;
                }
                let rule = e.init.iter().find(|(n, _)| n.eq_ignore_ascii_case(p));
                assert!(rule.is_some(), "{}: no initial rule for {p}", e.name);
                assert!(eval_rule(rule.unwrap().1, &v).is_some(), "{}: bad rule for {p}", e.name);
            }
            for (name, d) in e.derived {
                let prog = Program::compile_expression(d, &[])
                    .unwrap_or_else(|err| panic!("{} / {name}: {err}", e.name));
                for p in prog.parameters() {
                    assert!(eq.parameter_index(p).is_some(), "{} / {name}: unknown {p}", e.name);
                }
            }
        }
        assert_eq!(families().len(), 15);
        assert_eq!(LIBRARY.len(), 104);
    }
}
