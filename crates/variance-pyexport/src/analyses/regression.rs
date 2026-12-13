//! Correlation (one coefficient per data set of an XY table, or a matrix between the columns
//! of a table) and simple linear regression (line forced through a point, runs test,
//! comparison of the lines).

use super::{
    Ctx, ROW_MEANS_PY, XyColumns, need_raw_values, row_values, trim_rows, wide_columns_csv,
    xy_wide_csv,
};
use crate::script::{PyScript, find, interval, num, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};
use variance_core::TableKind;

/// Correlation method requested in `method`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CorrMethod {
    Pearson,
    Spearman,
    Kendall,
}

impl CorrMethod {
    fn read(ctx: &Ctx<'_>) -> Self {
        match ctx.s("method", "pearson") {
            "spearman" => Self::Spearman,
            "kendall" => Self::Kendall,
            _ => Self::Pearson,
        }
    }

    fn tab_name(self) -> &'static str {
        match self {
            Self::Pearson => "Pearson r",
            Self::Spearman => "Spearman r",
            Self::Kendall => "Kendall's tau-b",
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Kendall => "tau-b",
            Self::Pearson | Self::Spearman => "r",
        }
    }

    fn titles(self) -> (&'static str, &'static str) {
        match self {
            Self::Pearson => ("Corrélation de Pearson", "Pearson correlation"),
            Self::Spearman => ("Corrélation de Spearman", "Spearman correlation"),
            Self::Kendall => ("Corrélation tau-b de Kendall", "Kendall's tau-b correlation"),
        }
    }
}

/// Exports a Pearson, Spearman or Kendall correlation to CSV + Python.
pub(crate) fn export_correlation(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let method = CorrMethod::read(ctx);
    let (fr, en) = method.titles();
    if ctx.table().kind == TableKind::XY {
        Ok(correlation_xy(ctx, method, fr, en))
    } else {
        correlation_matrix(ctx, method, fr, en)
    }
}

/// Emits the Python Kendall's tau-b helper (exact P for `n < 50` untied, symmetric
/// Brown-Benedetti SE and CI).
fn kendall_function_py(ctx: &Ctx<'_>, s: &mut PyScript) {
    s.note(
        "Tau-b de Kendall (scipy.stats.kendalltau) : P exacte si n < 50 sans ex aequo, \
         approximation normale avec correction des ex aequo sinon, et erreur type / \
         intervalle de confiance symétriques de Brown et Benedetti (1977).",
        "Kendall's tau-b (scipy.stats.kendalltau): exact P value when n < 50 without \
         ties, tie-corrected normal approximation otherwise, and symmetric \
         Brown-Benedetti (1977) asymptotic standard error and confidence interval.",
    );
    s.code(&format!(
        r"ALTERNATIVE = {alt}
CONF = {conf}

def correlate(x, y):
    ok = np.isfinite(x) & np.isfinite(y)
    x, y = x[ok], y[ok]
    n = len(x)
    nan = float('nan')
    if n < 3 or np.ptp(x) == 0 or np.ptp(y) == 0:
        return dict(r=nan, se=nan, ci_lo=nan, ci_hi=nan, p=nan, concordant=nan, discordant=nan, n=nan)
    exact = (n < 50) and (len(np.unique(x)) == n) and (len(np.unique(y)) == n)
    test = stats.kendalltau(x, y, alternative=ALTERNATIVE, method=('exact' if exact else 'asymptotic'))
    c_i = np.empty(n, dtype=float)
    d_i = np.empty(n, dtype=float)
    rk = np.empty(n, dtype=float)
    ck = np.empty(n, dtype=float)
    for i in range(n):
        sx = np.sign(x[i] - x)
        sy = np.sign(y[i] - y)
        pr = sx * sy
        c_i[i] = np.sum(pr > 0)
        d_i[i] = np.sum(pr < 0)
        rk[i] = np.sum(sx == 0)
        ck[i] = np.sum(sy == 0)
    dr = n * n - float(np.sum(rk))
    dc = n * n - float(np.sum(ck))
    denom = math.sqrt(dr * dc)
    tau = max(-1.0, min(1.0, float(np.sum(c_i) - np.sum(d_i)) / denom))
    g = 2.0 * (c_i - d_i) / denom - tau * ((n - rk) / dr + (n - ck) / dc)
    se = math.sqrt(max(0.0, float(np.sum(g * g))))
    zc = float(stats.norm.ppf(0.5 + CONF / 2))
    ci_lo = max(-1.0, min(1.0, tau - zc * se))
    ci_hi = max(-1.0, min(1.0, tau + zc * se))
    return dict(r=tau, se=se, ci_lo=ci_lo, ci_hi=ci_hi, p=float(test.pvalue),
                concordant=float(np.sum(c_i)) / 2.0, discordant=float(np.sum(d_i)) / 2.0, n=float(n))",
        alt = pystr(ctx.alt()),
        conf = pynum(ctx.conf()),
    ));
}

/// Python function `correlate(x, y)`: coefficient, interval, P value and number of pairs.
fn correlate_function(ctx: &Ctx<'_>, s: &mut PyScript, method: CorrMethod) {
    s.section("Fonction de corrélation", "Correlation function");
    if method == CorrMethod::Kendall {
        kendall_function_py(ctx, s);
        return;
    }
    if method == CorrMethod::Spearman {
        s.note(
            "Corrélation de Spearman (corrélation des rangs moyens), P de l'approximation de \
             Student t = r·√((n − 2)/(1 − r²)) comme le précise le guide \
             (scipy.stats.spearmanr), et intervalle de la transformation z de Fisher, \
             tanh(atanh(r) ± z/√(n − 3)).",
            "Spearman correlation (correlation of the mean ranks), P value of Student's \
             approximation t = r·√((n − 2)/(1 − r²)) as the guide says \
             (scipy.stats.spearmanr), and interval of Fisher's z transformation, \
             tanh(atanh(r) ± z/√(n − 3)).",
        );
    } else {
        s.note(
            "Corrélation de Pearson (scipy.stats.pearsonr), avec l'intervalle de confiance \
             bilatéral de la transformation z de Fisher, tanh(atanh(r) ± z/√(n − 3)), même pour \
             un test unilatéral.",
            "Pearson correlation (scipy.stats.pearsonr), with the two-sided confidence interval \
             of Fisher's z transformation, tanh(atanh(r) ± z/√(n − 3)), even for a one-tailed \
             test.",
        );
    }
    s.note(
        "Il faut au moins 3 paires et deux variables qui varient (sinon Variance laisse la \
         colonne vide) ; une corrélation parfaite (|r| = 1) n'a pas d'intervalle.",
        "At least 3 pairs and two varying variables are needed (otherwise Variance leaves the \
         column empty); a perfect correlation (|r| = 1) has no interval.",
    );
    s.code(&format!(
        r"ALTERNATIVE = {alt}
CONF = {conf}

def correlate(x, y):
    ok = np.isfinite(x) & np.isfinite(y)
    x, y = x[ok], y[ok]
    n = len(x)
    nan = float('nan')
    if n < 3 or np.ptp(x) == 0 or np.ptp(y) == 0:
        return dict(r=nan, ci_lo=nan, ci_hi=nan, r2=nan, p=nan, n=nan)
    test = stats.{test}(x, y, alternative=ALTERNATIVE)
    r = max(-1.0, min(1.0, float(test[0])))
    if abs(abs(r) - 1.0) < 1e-13:
        r = math.copysign(1.0, r)
    ci_lo = ci_hi = nan
    if n > 3 and abs(r) < 1:
        half = stats.norm.ppf(0.5 + CONF / 2) / math.sqrt(n - 3)
        ci_lo, ci_hi = math.tanh(math.atanh(r) - half), math.tanh(math.atanh(r) + half)
    return dict(r=r, ci_lo=ci_lo, ci_hi=ci_hi, r2=r * r, p=float(test[1]), n=n)",
        alt = pystr(ctx.alt()),
        conf = pynum(ctx.conf()),
        test = if method == CorrMethod::Spearman { "spearmanr" } else { "pearsonr" }
    ));
}

/// Correlation of X with each data set of an XY table.
fn correlation_xy(ctx: &Ctx<'_>, method: CorrMethod, fr: &str, en: &str) -> Export {
    let tab_name = method.tab_name();
    let sym = method.symbol();
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    let mut s = ctx.script(fr, en);
    s.section("Les données", "The data");
    s.note(
        "Colonne X, puis les Y de chaque série (une colonne par réplicat) ; une case vide est \
         une valeur manquante.",
        "Column X, then the Ys of each data set (one column per replicate); an empty cell is a \
         missing value.",
    );
    s.code(ROW_MEANS_PY);
    s.code("x = col_nums('X')");
    correlate_function(ctx, &mut s, method);
    s.section("Corrélation de X avec chaque série", "Correlation of X with each data set");
    s.note(
        "Comme dans Variance, Y est la moyenne des réplicats de chaque ligne.",
        "As in Variance, Y is the mean of the replicates of each row.",
    );
    let items: Vec<String> = sets
        .iter()
        .map(|set| format!("    {}: {}", pystr(&set.title), pystr_list(&set.columns)))
        .collect();
    s.code(&format!(
        "sets = {{\n{}\n}}\ncors = {{name: correlate(x, row_means(cols)) for name, cols in sets.items()}}\n\
         print(cors)",
        items.join(",\n")
    ));
    let rows = ctx.book().rows(tab_name);
    let columns = ctx.book().tab(tab_name).map(|t| t.columns.clone()).unwrap_or_default();
    let label = ctx.ci_label();
    for set in &sets {
        let Some(j) = columns.iter().position(|c| *c == set.title) else { continue };
        let at = |q: &str| format!("cors[{}]['{q}']", pystr(&set.title));
        let lab = |q: &str| format!("{q} ({})", set.title);
        let r = num(find(rows, sym), j);
        if r.is_none() {
            s.check_empty(lab(&format!("{sym} (not computable)")), at("r"));
        }
        s.check(lab(sym), at("r"), r);
        let (lo, hi) = interval(find(rows, &label), j);
        s.check(lab(&format!("{label} of {sym}, lower limit")), at("ci_lo"), lo);
        s.check(lab(&format!("{label} of {sym}, upper limit")), at("ci_hi"), hi);
        if method == CorrMethod::Kendall {
            s.check(lab("Std. Error"), at("se"), num(find(rows, "Std. Error"), j));
            s.check(
                lab("Concordant pairs"),
                at("concordant"),
                num(find(rows, "Concordant pairs"), j),
            );
            s.check(
                lab("Discordant pairs"),
                at("discordant"),
                num(find(rows, "Discordant pairs"), j),
            );
        } else {
            s.check(lab("R squared"), at("r2"), num(find(rows, "R squared"), j));
        }
        s.check(lab("P value"), at("p"), num(find(rows, "P value"), j));
        s.check(lab("Number of XY pairs"), at("n"), num(find(rows, "Number of XY pairs"), j));
    }
    Export { script: s.finish(), data }
}

/// Matrix of the correlations between the columns of a column or multiple-variables table.
fn correlation_matrix(
    ctx: &Ctx<'_>,
    method: CorrMethod,
    fr: &str,
    en: &str,
) -> Result<Export, PyExportError> {
    let tab_name = method.tab_name();
    let sym = method.symbol();
    let t = ctx.table();
    let (titles, mut cols): (Vec<String>, Vec<Vec<Option<f64>>>) = if t.kind
        == TableKind::MultipleVariables
    {
        ctx.input
            .datasets
            .iter()
            .filter(|&&d| !variance_analysis::input::is_categorical(t, d))
            .map(|&d| {
                (t.datasets[d].title.clone(), (0..t.n_rows).map(|r| t.value(d, 0, r)).collect())
            })
            .unzip()
    } else {
        need_raw_values(t)?;
        ctx.input.datasets.iter().map(|&d| (t.datasets[d].title.clone(), row_values(t, d))).unzip()
    };
    if titles.len() < 2 {
        return Err(PyExportError::Data("Correlation needs at least two variables.".into()));
    }
    trim_rows(&mut cols);
    let names = unique_names(&titles);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script(fr, en);
    s.section("Les données", "The data");
    s.note(
        "Une colonne par variable, une ligne par individu ; une case vide est une valeur \
         manquante.",
        "One column per variable, one row per individual; an empty cell is a missing value.",
    );
    s.code(&format!(
        "columns = {}\ndata = {{c: col_nums(c) for c in columns}}",
        pystr_list(&names)
    ));
    correlate_function(ctx, &mut s, method);
    s.section("Matrice des corrélations", "Correlation matrix");
    if ctx.s("missing", "pairwise") == "listwise" {
        s.note(
            "Valeurs manquantes : une ligne incomplète est retirée de toutes les corrélations.",
            "Missing values: an incomplete row is removed from every correlation.",
        );
        s.code(
            "complete = np.all([np.isfinite(v) for v in data.values()], axis=0)\n\
             data = {c: v[complete] for c, v in data.items()}",
        );
    } else {
        s.note(
            "Valeurs manquantes : chaque corrélation utilise toutes les paires complètes de ses \
             deux variables.",
            "Missing values: each correlation uses every complete pair of its two variables.",
        );
    }
    s.code(
        "cors = {f'{a}-{b}': correlate(data[a], data[b])\n\
         \x20       for i, a in enumerate(columns) for b in columns[i + 1:]}\nprint(cors)",
    );
    let rr = ctx.book().rows(tab_name);
    let pr = ctx.book().rows("P values");
    let cr = ctx.book().rows(&format!("{} of {sym}", ctx.ci_label()));
    let var_names = ctx.book().tab(tab_name).map(|t| t.columns.clone()).unwrap_or_default();
    for i in 0..names.len() {
        for j in i + 1..names.len() {
            let (Some(gi), Some(gj)) = (
                var_names.iter().position(|c| *c == titles[i]),
                var_names.iter().position(|c| *c == titles[j]),
            ) else {
                continue;
            };
            let key = pystr(&format!("{}-{}", names[i], names[j]));
            let at = |q: &str| format!("cors[{key}]['{q}']");
            let lab = |q: &str| format!("{q} ({} / {})", titles[i], titles[j]);
            let r = num(rr.get(gi), gj);
            if r.is_none() {
                s.check_empty(lab(&format!("{sym} (not computable)")), at("r"));
            }
            s.check(lab(sym), at("r"), r);
            s.check(lab("P value"), at("p"), num(pr.get(gi), gj));
            let (lo, hi) = interval(cr.get(gi), gj);
            s.check(lab(&format!("CI of {sym}, lower limit")), at("ci_lo"), lo);
            s.check(lab(&format!("CI of {sym}, upper limit")), at("ci_hi"), hi);
        }
    }
    Ok(Export { script: s.finish(), data })
}

/// Emits the Python code that extracts the `(x, y)` points of each XY data set (dictionary
/// `point_sets`), leaving out those with fewer than `needed` points.
pub(super) fn emit_points(s: &mut PyScript, sets: &[XyColumns], means: bool, needed: usize) {
    s.section("Les points de chaque série", "The points of each data set");
    s.note(
        "Colonne X, puis les Y de chaque série (une colonne par réplicat) ; une case vide est \
         une valeur manquante.",
        "Column X, then the Ys of each data set (one column per replicate); an empty cell is a \
         missing value.",
    );
    if means {
        s.note(
            "Comme choisi dans Variance, chaque ligne donne un seul point : la moyenne de ses \
             réplicats.",
            "As chosen in Variance, each row gives a single point: the mean of its replicates.",
        );
        s.code(ROW_MEANS_PY);
        s.code(
            "def points(cols):\n\
             \x20   x, y = col_nums('X'), row_means(cols)\n\
             \x20   keep = np.isfinite(x) & np.isfinite(y)\n\
             \x20   return x[keep], y[keep]",
        );
    } else {
        s.note(
            "Comme choisi dans Variance, chaque réplicat est un point (ligne par ligne).",
            "As chosen in Variance, each replicate is a point (row by row).",
        );
        s.code(
            "def points(cols):\n\
             \x20   m = np.column_stack([col_nums(c) for c in cols])\n\
             \x20   x = np.repeat(col_nums('X'), m.shape[1])\n\
             \x20   y = m.ravel()\n\
             \x20   keep = np.isfinite(x) & np.isfinite(y)\n\
             \x20   return x[keep], y[keep]",
        );
    }
    let items: Vec<String> = sets
        .iter()
        .map(|set| format!("    {}: points({})", pystr(&set.title), pystr_list(&set.columns)))
        .collect();
    s.code(&format!(
        "point_sets = {{\n{}\n}}\npoint_sets = {{k: v for k, v in point_sets.items() if len(v[0]) >= {needed}}}",
        items.join(",\n")
    ));
}

/// Exports a simple linear regression to CSV + Python.
pub(crate) fn export_linear(ctx: &Ctx<'_>) -> Export {
    let forced = ctx.s("force", "none") == "point";
    let means = ctx.s("replicates", "each") == "mean";
    let runs = ctx.b("runs_test", false);
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    let mut s = ctx.script("Régression linéaire simple", "Simple linear regression");
    emit_points(&mut s, &sets, means, if forced { 2 } else { 3 });
    fit_line(ctx, &mut s, forced, runs);
    check_lines(ctx, &mut s, &sets, runs);
    line_comparison(ctx, &mut s);
    Export { script: s.finish(), data }
}

/// Exact runs test on residuals ordered by increasing X.
const RUNS_TEST_PY: &str = r"def runs_p(res):
    sign = res[(res != 0) & np.isfinite(res)] > 0
    n1 = int(np.sum(sign))
    n2 = len(sign) - n1
    if n1 == 0 or n2 == 0:
        return float('nan')
    runs = 1 + int(np.sum(sign[1:] != sign[:-1]))
    total = math.comb(n1 + n2, n1)
    def prob(r):
        if r % 2 == 0:
            k = r // 2
            return 2 * math.comb(n1 - 1, k - 1) * math.comb(n2 - 1, k - 1) / total
        k = (r - 1) // 2
        return (math.comb(n1 - 1, k) * math.comb(n2 - 1, k - 1)
                + math.comb(n1 - 1, k - 1) * math.comb(n2 - 1, k)) / total
    return min(1.0, sum(prob(r) for r in range(2, runs + 1)))";

/// Emits `fit_line(x, y)` (and the runs test) and fits every data set.
fn fit_line(ctx: &Ctx<'_>, s: &mut PyScript, forced: bool, runs: bool) {
    s.section("Droite de régression", "Regression line");
    if forced {
        let (x0, y0) = (pynum(ctx.f("x0", 0.0)), pynum(ctx.f("y0", 0.0)));
        s.note(
            &format!(
                "La droite est forcée à passer par le point ({x0}, {y0}) : régression sans \
                 constante de y − y0 sur x − x0, avec n − 1 ddl. Variance calcule R² par rapport \
                 à la moyenne de Y (1 − SC résiduelle / SC totale)."
            ),
            &format!(
                "The line is forced through the point ({x0}, {y0}): regression without constant \
                 of y − y0 on x − x0, with n − 1 df. Variance computes R squared relative to the \
                 mean of Y (1 − residual SS / total SS)."
            ),
        );
        s.code(&format!(
            r"X0, Y0 = {x0}, {y0}

def fit_line(x, y):
    dx, dy = x - X0, y - Y0
    b = np.sum(dx * dy) / np.sum(dx * dx)
    e = dy - b * dx
    df = len(x) - 1
    ss_res = float(np.sum(e * e))
    se_b = math.sqrt(ss_res / df / np.sum(dx * dx))
    a = Y0 - b * X0
    se_a = abs(X0) * se_b
    f = (b / se_b) ** 2
    r2 = 1 - ss_res / np.sum((y - np.mean(y)) ** 2)"
        ));
    } else {
        s.note(
            "Moindres carrés : pente = Sxy/Sxx et ordonnée à l'origine avec leurs erreurs \
             standard (sommes centrées, ce qui garde les chiffres de valeurs décalées ; \
             scipy.stats.linregress donne les mêmes) ; intervalles de Student à n − 2 ddl ; R² ; \
             Sy.x = écart-type des résidus ; F teste une pente nulle. L'abscisse à l'origine \
             vaut −ordonnée / pente.",
            "Least squares: slope = Sxy/Sxx and intercept with their standard errors (centered \
             sums, which keep the digits of offset values; scipy.stats.linregress gives the \
             same); Student intervals with n − 2 df; R squared; Sy.x = SD of the residuals; F \
             tests a zero slope. The X-intercept is −intercept / slope.",
        );
        s.code(
            r"def fit_line(x, y):
    xm, ym = np.mean(x), np.mean(y)
    sxx = np.sum((x - xm) ** 2)
    b = np.sum((x - xm) * (y - ym)) / sxx
    a = ym - b * xm
    e = (y - ym) - b * (x - xm)
    df = len(x) - 2
    ss_res = float(np.sum(e * e))
    se_b = math.sqrt(ss_res / df / sxx)
    se_a = math.sqrt(ss_res / df * (1 / len(x) + xm * xm / sxx))
    f = (b / se_b) ** 2
    r2 = 1 - ss_res / np.sum((y - ym) ** 2)",
        );
    }
    s.code(&format!(
        r"    tc = stats.t.ppf(0.5 + CONF / 2, df)
    out = dict(slope=b, intercept=a, x_intercept=-a / b, se_slope=se_b, se_intercept=se_a,
               ci_slope_lo=b - tc * se_b, ci_slope_hi=b + tc * se_b,
               ci_intercept_lo=a - tc * se_a, ci_intercept_hi=a + tc * se_a,
               r2=r2, syx=math.sqrt(ss_res / df), f=f, dfd=df,
               p=float(stats.f.sf(f, 1, df)), n=len(x), n_x=len(np.unique(x)))
{runs}    return out

CONF = {conf}",
        runs = if runs {
            "    order = np.argsort(x, kind='stable')\n    out['runs_p'] = runs_p((y - (a + b * x))[order])\n"
        } else {
            ""
        },
        conf = pynum(ctx.conf())
    ));
    if runs {
        s.note(
            "Test des suites (runs) : les résidus, rangés par X croissant, forment des suites de \
             même signe (les résidus nuls sont ignorés). Trop peu de suites signale une \
             courbure : P = probabilité exacte d'observer au plus ce nombre de suites.",
            "Runs test: the residuals, sorted by increasing X, form runs of the same sign (zero \
             residuals are ignored). Too few runs reveal a curvature: P = exact probability of \
             observing at most this number of runs.",
        );
        s.code(RUNS_TEST_PY);
    }
    s.code("lines = {name: fit_line(x, y) for name, (x, y) in point_sets.items()}\nprint(lines)");
}

/// Compares the line of each data set with Variance's `Main results`.
fn check_lines(ctx: &Ctx<'_>, s: &mut PyScript, sets: &[XyColumns], runs: bool) {
    let Some(tab) = ctx.book().tab("Main results") else { return };
    let label = ctx.ci_label();
    let sec = |h: &str| ctx.book().section("Main results", h);
    let (best, se, ci, gof, zero, runs_rows, data_rows) = (
        sec("Fitted parameters"),
        sec("Std. Error"),
        sec(&label),
        sec("Goodness of Fit"),
        sec("Slope different from zero"),
        sec("Runs test"),
        sec("Data"),
    );
    for set in sets {
        let Some(j) = tab.columns.iter().position(|c| *c == set.title) else { continue };
        let at = |k: &str| format!("lines[{}]['{k}']", pystr(&set.title));
        let lab = |q: &str| format!("{q} ({})", set.title);
        s.check(lab("Slope"), at("slope"), num(find(best, "Slope"), j));
        s.check(lab("Y-intercept"), at("intercept"), num(find(best, "Y-intercept"), j));
        s.check(lab("X-intercept"), at("x_intercept"), num(find(best, "X-intercept"), j));
        s.check(lab("SE of slope"), at("se_slope"), num(find(se, "Slope"), j));
        s.check(lab("SE of Y-intercept"), at("se_intercept"), num(find(se, "Y-intercept"), j));
        let (lo, hi) = interval(find(ci, "Slope"), j);
        s.check(lab(&format!("{label} of slope, lower limit")), at("ci_slope_lo"), lo);
        s.check(lab(&format!("{label} of slope, upper limit")), at("ci_slope_hi"), hi);
        let (lo, hi) = interval(find(ci, "Y-intercept"), j);
        s.check(lab(&format!("{label} of Y-intercept, lower limit")), at("ci_intercept_lo"), lo);
        s.check(lab(&format!("{label} of Y-intercept, upper limit")), at("ci_intercept_hi"), hi);
        s.check(lab("R squared"), at("r2"), num(find(gof, "R squared"), j));
        s.check(lab("Sy.x"), at("syx"), num(find(gof, "Sy.x"), j));
        s.check(lab("F"), at("f"), num(find(zero, "F"), j));
        s.check(lab("DFd"), at("dfd"), num(find(zero, "DFd"), j));
        s.check(lab("P value"), at("p"), num(find(zero, "P value"), j));
        if runs {
            s.check(lab("P value (runs)"), at("runs_p"), num(find(runs_rows, "P value (runs)"), j));
        }
        s.check(
            lab("Number of X values"),
            at("n_x"),
            num(find(data_rows, "Number of X values"), j),
        );
        s.check(lab("Count of values"), at("n"), num(find(data_rows, "Count of values"), j));
    }
}

/// Emits the comparison of the slopes, then of the intercepts, of several lines.
fn line_comparison(ctx: &Ctx<'_>, s: &mut PyScript) {
    let rows = ctx.book().rows("Comparison of the lines");
    if rows.is_empty() {
        return;
    }
    let alpha = pynum(ctx.f("alpha", 0.05));
    s.section("Les droites diffèrent-elles ?", "Are the lines different?");
    s.note(
        &format!(
            "Comparaison de modèles emboîtés : des pentes différentes (y ~ x * série) contre une \
             pente commune (y ~ x + série), F = (ΔSC/Δddl) / (SC/ddl du modèle complet). Si les \
             pentes ne diffèrent pas (P ≥ alpha = {alpha}), on teste ensuite une seule droite \
             (y ~ x) contre des droites parallèles, et la pente commune est celle du modèle \
             y ~ x + série. X et Y sont centrés : mêmes tests, même pente."
        ),
        &format!(
            "Comparison of nested models: different slopes (y ~ x * data set) against a common \
             slope (y ~ x + data set), F = (ΔSS/Δdf) / (SS/df of the full model). If the slopes \
             do not differ (P ≥ alpha = {alpha}), a single line (y ~ x) is then tested against \
             parallel lines, and the common slope is that of the model y ~ x + data set. X and Y \
             are centered: same tests, same slope."
        ),
    );
    s.code(&format!(
        r"X = np.concatenate([p[0] for p in point_sets.values()])
Y = np.concatenate([p[1] for p in point_sets.values()])
X, Y = X - np.mean(X), Y - np.mean(Y)
G = np.concatenate([np.full(len(p[0]), i) for i, p in enumerate(point_sets.values())])
dummies = np.column_stack([(G == i).astype(float) for i in range(1, len(point_sets))])
ones = np.ones(len(Y))

def rss_df(design):
    beta, _, rank, _ = np.linalg.lstsq(design, Y, rcond=None)
    return float(np.sum((Y - design @ beta) ** 2)), len(Y) - rank, beta

def f_test(small, big):
    (rss0, df0, _), (rss1, df1, _) = small, big
    f = ((rss0 - rss1) / (df0 - df1)) / (rss1 / df1)
    return f, df0 - df1, df1, float(stats.f.sf(f, df0 - df1, df1))

separate = rss_df(np.column_stack([ones, X, dummies, dummies * X[:, None]]))
common = rss_df(np.column_stack([ones, X, dummies]))
single = rss_df(np.column_stack([ones, X]))
slopes = f_test(common, separate)
print(slopes)
results['slopes_f'], results['slopes_df1'], results['slopes_df2'], results['slopes_p'] = slopes
if results['slopes_p'] >= {alpha}:
    intercepts = f_test(single, common)
    print(intercepts)
    (results['intercepts_f'], results['intercepts_df1'], results['intercepts_df2'],
     results['intercepts_p']) = intercepts
    results['pooled_slope'] = float(common[2][1])"
    ));
    for (header, prefix, what) in [
        ("Equality of the slopes", "slopes", "Slopes"),
        ("Equality of the intercepts", "intercepts", "Intercepts"),
    ] {
        let rows = ctx.book().section("Comparison of the lines", header);
        if rows.is_empty() {
            continue;
        }
        s.check(format!("{what}: F"), format!("results['{prefix}_f']"), num(find(rows, "F"), 0));
        s.check(
            format!("{what}: DFn"),
            format!("results['{prefix}_df1']"),
            num(find(rows, "DFn"), 0),
        );
        s.check(
            format!("{what}: DFd"),
            format!("results['{prefix}_df2']"),
            num(find(rows, "DFd"), 0),
        );
        s.check(
            format!("{what}: P value"),
            format!("results['{prefix}_p']"),
            num(find(rows, "P value"), 0),
        );
        if let Some(r) = find(rows, "Pooled slope") {
            s.check("Pooled slope", "results['pooled_slope']", num(Some(r), 0));
        }
    }
}
