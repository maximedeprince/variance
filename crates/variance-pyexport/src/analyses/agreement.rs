//! Agreement between raters and method comparison: Cohen's and Fleiss' kappas, intraclass
//! correlation, Lin's concordance correlation and Passing-Bablok regression.

use super::tables::{READ_COUNTS, counts_csv};
use super::{Ctx, need_raw_values, row_values, trim_rows, wide_columns_csv, xy_wide_csv};
use crate::script::{
    Csv, CsvField, PyScript, find, find_prefix, interval, num, pynum, pystr, pystr_list,
    unique_names,
};
use crate::{Export, PyExportError};
use variance_analysis::input::rater_variables;

/// Python implementation of Cohen's kappa, its standard errors (Fleiss, Cohen and Everitt,
/// 1969), interval, z test and maximum kappa.
const KAPPA_PY: &str = r"k = counts.shape[0]
distance = np.abs(np.subtract.outer(np.arange(k), np.arange(k)))
dist = distance / (k - 1)
W = {'linear': 1 - dist, 'quadratic': 1 - dist ** 2}.get(WEIGHTS, np.eye(k))
n = counts.sum()
p = counts / n
pr, pc = p.sum(axis=1), p.sum(axis=0)
po = float(np.sum(W * p))
pe = float(np.sum(W * np.outer(pr, pc)))
loss = {'linear': distance, 'quadratic': distance ** 2}.get(WEIGHTS, 1 - np.eye(k)).astype(float)
scores = loss[np.ix_(pr > 0, pc > 0)]
contrasts = scores - scores[:, :1] - scores[:1, :] + scores[0, 0]
fixed = not np.any(contrasts)
expected_loss = np.sum(loss * np.outer(counts.sum(axis=1, dtype=float), counts.sum(axis=0, dtype=float)))
excess_loss = expected_loss - n * np.sum(loss * counts)
if fixed:
    kappa = 0.0
elif np.isfinite(excess_loss) and expected_loss > 0:
    kappa = excess_loss / expected_loss
else:
    kappa = (po - pe) / (1 - pe)
wr, wc = W @ pc, W.T @ pr
wrc = np.add.outer(wr, wc)
center = kappa - pe * (1 - kappa)
s1 = np.sum(p * (W - wrc * (1 - kappa) - center) ** 2)
s0 = np.sum(np.outer(pr, pc) * (W - wrc + pe) ** 2)
se = 0.0 if fixed else math.sqrt(s1 / (n * (1 - pe) ** 2))
se0 = 0.0 if fixed else math.sqrt(s0 / (n * (1 - pe) ** 2))
zc = float(stats.norm.ppf(0.5 + CONF / 2))
z = kappa / se0 if se0 > 0 else float('nan')
results.update(po=po, pe=pe, kappa=kappa, se=se, ci_lo=kappa - zc * se,
               ci_hi=kappa + zc * se, se0=se0, z=z, p=float(2 * stats.norm.sf(abs(z))),
               n=float(n), k=float(k))
if WEIGHTS == 'none':
    results['kmax'] = 0.0 if fixed else (float(np.minimum(pr, pc).sum()) - pe) / (1 - pe)
print(results)";

/// Exports Cohen's kappa (unweighted or weighted) to CSV + Python.
pub(crate) fn export_kappa(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    // As Variance: the rows where every selected data set has a count.
    let mut counts: Vec<Vec<f64>> = Vec::new();
    let mut titles = Vec::new();
    for r in 0..t.n_rows {
        let row: Vec<f64> =
            ctx.input.datasets.iter().map(|&d| t.value(d, 0, r).unwrap_or(f64::NAN)).collect();
        if row.iter().all(|v| v.is_finite()) {
            counts.push(row);
            titles.push(t.row_label(r));
        }
    }
    if counts.len() < 2 || counts.len() != counts[0].len() {
        return Err(PyExportError::Data(
            "Cohen's kappa needs a square table (the same categories in rows and columns).".into(),
        ));
    }
    let row_names = unique_names(&titles);
    let col_names = unique_names(
        &ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect::<Vec<_>>(),
    );
    let data = counts_csv(ctx, &row_names, &col_names, &counts);
    let mut s = ctx.script("Kappa de Cohen", "Cohen's kappa");
    s.section("La table des deux évaluateurs", "The table of the two raters");
    s.note(
        "Table carrée : lignes = catégories du premier évaluateur, colonnes = les mêmes \
         catégories, dans le même ordre, pour le second.",
        "Square table: rows = categories given by the first rater, columns = the same \
         categories, in the same order, given by the second.",
    );
    s.code(READ_COUNTS);
    s.section("Kappa de Cohen", "Cohen's kappa");
    s.note(
        "Accord observé et attendu par hasard (pondérés pour un kappa pondéré), kappa, erreurs \
         types de Fleiss, Cohen et Everitt (1969) : la première pour l'intervalle de \
         confiance, la seconde (sous kappa = 0) pour le test z. Poids linéaires 1 − |i − j| / \
         (k − 1), quadratiques 1 − (i − j)² / (k − 1)².",
        "Observed and chance-expected agreement (weighted for a weighted kappa), kappa, and the \
         standard errors of Fleiss, Cohen and Everitt (1969): the first for the confidence \
         interval, the second (under kappa = 0) for the z test. Linear weights 1 − |i − j| / \
         (k − 1), quadratic weights 1 − (i − j)² / (k − 1)².",
    );
    s.code(&format!(
        "WEIGHTS = {}\nCONF = {}\n{KAPPA_PY}",
        pystr(ctx.s("weights", "none")),
        pynum(ctx.conf())
    ));
    let tab = ctx.book().rows("Kappa");
    s.check("Observed agreement", "results['po']", num(find(tab, "Observed agreement"), 0));
    s.check(
        "Agreement expected by chance",
        "results['pe']",
        num(find(tab, "Agreement expected by chance"), 0),
    );
    s.check("Kappa", "results['kappa']", num(find(tab, "Kappa"), 0));
    s.check("Standard error", "results['se']", num(find(tab, "Standard error"), 0));
    let label = format!("{} of kappa", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of kappa, lower limit", "results['ci_lo']", lo);
    s.check("CI of kappa, upper limit", "results['ci_hi']", hi);
    s.check(
        "Maximum kappa",
        "results['kmax']",
        num(find(tab, "Maximum kappa allowed by the margins"), 0),
    );
    s.check("SE if kappa = 0", "results['se0']", num(find(tab, "Standard error if kappa = 0"), 0));
    s.check("z", "results['z']", num(find(tab, "z"), 0));
    s.check("P value", "results['p']", num(find(tab, "P value (two-tailed)"), 0));
    s.check("Number of subjects", "results['n']", num(find(tab, "Number of subjects"), 0));
    s.check("Number of categories", "results['k']", num(find(tab, "Number of categories"), 0));
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of Fleiss' kappa of the subjects rated by every rater, its standard
/// error under kappa = 0 (Fleiss, Nee and Landis, 1979), interval, z test and the kappa of
/// each category.
const FLEISS_PY: &str = r"x = [[raw_cols[h][i] for h in headers] for i in range(len(raw_cols[headers[0]]))]
m = len(headers)
rated = [sum(v != '' for v in row) for row in x]
complete = [row for row, r in zip(x, rated) if r == m]
left_out = sum(1 for r in rated if 0 < r < m)
lev = sorted({v for row in complete for v in row})
counts = np.array([[row.count(c) for c in lev] for row in complete], dtype=float)
N = counts.shape[0]
pairs = N * m * (m - 1)
pj = counts.sum(axis=0) / (N * m)
po = float(np.mean(((counts ** 2).sum(axis=1) - m) / (m * (m - 1))))
pe = float(np.sum(pj ** 2))
kappa = (po - pe) / (1 - pe)
pq = float(np.sum(pj * (1 - pj)))
se0 = math.sqrt(2 * (pq ** 2 - float(np.sum(pj * (1 - pj) * (1 - 2 * pj)))) / (pq ** 2 * pairs))
zc = float(stats.norm.ppf(0.5 + CONF / 2))
z = kappa / se0
kj = 1 - (counts * (m - counts)).sum(axis=0) / (pairs * pj * (1 - pj))
sej = math.sqrt(2 / pairs)
zj = kj / sej
results.update(po=po, pe=pe, kappa=kappa, ci_lo=kappa - zc * se0, ci_hi=kappa + zc * se0,
               se0=se0, z=z, p=float(2 * stats.norm.sf(abs(z))), n=float(N),
               left_out=float(left_out), raters=float(m), k=float(len(lev)), sej=sej)
for c, a, b, zz in zip(lev, pj, kj, zj):
    results['pj.' + c] = float(a)
    results['kj.' + c] = float(b)
    results['zj.' + c] = float(zz)
    results['p.' + c] = float(2 * stats.norm.sf(abs(zz)))
print(results)";

/// Exports Fleiss' kappa, overall and for each category, to CSV + Python.
pub(crate) fn export_fleiss_kappa(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    let raters = rater_variables(t, &ctx.input.datasets);
    if raters.len() < 2 {
        return Err(PyExportError::Data(
            "Fleiss' kappa needs at least two variables (one column per rater).".into(),
        ));
    }
    let titles: Vec<String> = raters.iter().map(|&d| t.datasets[d].title.clone()).collect();
    // The ratings as text (row labels excepted), one line per subject with at least one
    // rating.
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&unique_names(&titles));
    for r in 0..t.used_rows() {
        let ratings: Vec<Option<String>> = raters.iter().map(|&d| t.category(d, r)).collect();
        if ratings.iter().all(Option::is_none) {
            continue;
        }
        let fields: Vec<CsvField<'_>> = ratings
            .iter()
            .map(|c| c.as_deref().map_or(CsvField::Num(None), CsvField::Text))
            .collect();
        csv.row(&fields);
    }
    let data = csv.finish();
    let mut s = ctx.script("Kappa de Fleiss", "Fleiss' kappa");
    s.section("Les notes des évaluateurs", "The ratings of the raters");
    s.note(
        "Une colonne par évaluateur, une ligne par sujet ; chaque note est lue comme du \
         texte : c'est une catégorie. Une case vide est une note manquante.",
        "One column per rater, one row per subject; each rating is read as text: it is a \
         category. An empty field is a missing rating.",
    );
    s.section("Kappa de Fleiss", "Fleiss' kappa");
    s.note(
        "Kappa de Fleiss (1971) sur les sujets notés par tous les évaluateurs. Son erreur type \
         sous kappa = 0 (Fleiss, Nee et Landis, 1979) sert au test z et à l'intervalle de \
         confiance. Kappa de chaque catégorie : cette catégorie contre toutes les autres.",
        "Fleiss' kappa (1971) of the subjects rated by every rater. Its standard error under \
         kappa = 0 (Fleiss, Nee and Landis, 1979) gives the z test and the confidence \
         interval. Kappa of each category: this category against all the others.",
    );
    s.code(&format!("CONF = {}\n{FLEISS_PY}", pynum(ctx.conf())));
    let tab = ctx.book().rows("Kappa");
    s.check("Observed agreement", "results['po']", num(find(tab, "Observed agreement"), 0));
    s.check(
        "Agreement expected by chance",
        "results['pe']",
        num(find(tab, "Agreement expected by chance"), 0),
    );
    s.check("Kappa", "results['kappa']", num(find(tab, "Kappa"), 0));
    let label = format!("{} of kappa", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of kappa, lower limit", "results['ci_lo']", lo);
    s.check("CI of kappa, upper limit", "results['ci_hi']", hi);
    s.check("SE if kappa = 0", "results['se0']", num(find(tab, "Standard error if kappa = 0"), 0));
    s.check("z", "results['z']", num(find(tab, "z"), 0));
    s.check("P value", "results['p']", num(find(tab, "P value (two-tailed)"), 0));
    s.check("Number of subjects", "results['n']", num(find(tab, "Number of subjects"), 0));
    s.check(
        "Subjects left out",
        "results['left_out']",
        num(find(tab, "Subjects left out (a rating is missing)"), 0),
    );
    s.check("Number of raters", "results['raters']", num(find(tab, "Number of raters"), 0));
    s.check("Number of categories", "results['k']", num(find(tab, "Number of categories"), 0));
    for row in ctx.book().rows("Each category") {
        let name = &row.label;
        let key = |prefix: &str| format!("results[{}]", pystr(&format!("{prefix}.{name}")));
        s.check(format!("{name}: proportion"), key("pj"), num(Some(row), 0));
        s.check(format!("{name}: kappa"), key("kj"), num(Some(row), 1));
        s.check(format!("{name}: SE if kappa = 0"), "results['sej']", num(Some(row), 2));
        s.check(format!("{name}: z"), key("zj"), num(Some(row), 3));
        s.check(format!("{name}: P value"), key("p"), num(Some(row), 4));
    }
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of the intraclass correlations: analysis of variance of the subjects
/// rated by every rater, then the coefficient, interval and F test of a model, type and unit
/// (McGraw and Wong, 1996).
const ICC_PY: &str = r"x = np.column_stack([col_nums(h) for h in headers])
k = x.shape[1]
given = np.isfinite(x).sum(axis=1)
left_out = int(np.sum((given > 0) & (given < k)))
x = x[given == k]
n = x.shape[0]
noise = (64 * np.finfo(float).eps) ** 2 * np.sum(x ** 2)
x = x - x[0, 0]
gm, rm, cm = x.mean(), x.mean(axis=1), x.mean(axis=0)


def clean(ss):
    return np.float64(0.0) if ss <= noise else np.float64(ss)


msr = k * np.sum((rm - gm) ** 2) / (n - 1)
msw = clean(np.sum((x - rm[:, None]) ** 2)) / (n * (k - 1))
msc = clean(n * np.sum((cm - gm) ** 2)) / (k - 1)
mse = clean(np.sum((x - rm[:, None] - cm[None, :] + gm) ** 2)) / ((n - 1) * (k - 1))


def icc(model, kind, unit, r0):
    avg = unit == 'average'
    up = 0.5 + CONF / 2

    def bound(f):
        # Without residual variation, F and its bounds are infinite: the limit is 1.
        if np.isinf(f):
            return 1.0
        return 1 - 1 / f if avg else (f - 1) / (f + k - 1)

    def exact(ms, df2, value):
        ratio = msr / ms
        f = ratio * (1 - r0) if avg else ratio * (1 - r0) / (1 + (k - 1) * r0)
        fl = ratio / stats.f.ppf(up, n - 1, df2)
        fu = ratio * stats.f.ppf(up, df2, n - 1)
        return dict(icc=value, ci_lo=bound(fl), ci_hi=bound(fu), f=f, df1=n - 1, df2=df2,
                    p=stats.f.sf(f, n - 1, df2))

    if model == 'oneway':
        value = (msr - msw) / msr if avg else (msr - msw) / (msr + (k - 1) * msw)
        return exact(msw, n * (k - 1), value)
    if kind == 'consistency':
        value = (msr - mse) / msr if avg else (msr - mse) / (msr + (k - 1) * mse)
        return exact(mse, (n - 1) * (k - 1), value)

    # Absolute agreement: Satterthwaite degrees of freedom of a * MSC + b * MSE.
    def dof(a, b):
        ta, tb = a * msc, b * mse
        if ta == 0:
            return (n - 1) * (k - 1)
        if tb == 0:
            return k - 1
        return (ta + tb) ** 2 / (ta ** 2 / (k - 1) + tb ** 2 / ((n - 1) * (k - 1)))

    single = (msr - mse) / (msr + (k - 1) * mse + k * (msc - mse) / n)
    r1 = r0 / (k - r0 * (k - 1)) if avg else r0
    a = k * r1 / (n * (1 - r1))
    b = 1 + k * r1 * (n - 1) / (n * (1 - r1))
    f = msr / (a * msc + b * mse)
    df2 = dof(a, b)
    if msc == 0 and mse == 0:
        lo = hi = 1.0
    else:
        a = k * single / (n * (1 - single))
        b = 1 + k * single * (n - 1) / (n * (1 - single))
        v = dof(a, b)
        fl, fu = stats.f.ppf(up, n - 1, v), stats.f.ppf(up, v, n - 1)
        cc = k * msc + (k * n - k - n) * mse
        lo = n * (msr - fl * mse) / (fl * cc + n * msr)
        hi = n * (fu * msr - mse) / (cc + n * fu * msr)
    value = single
    if avg:
        value = (msr - mse) / (msr + (msc - mse) / n)
        lo, hi = (k * r / (1 + (k - 1) * r) for r in (lo, hi))
    return dict(icc=value, ci_lo=lo, ci_hi=hi, f=f, df1=n - 1, df2=df2,
                p=stats.f.sf(f, n - 1, df2))


with np.errstate(divide='ignore', invalid='ignore'):
    chosen = icc(MODEL, TYPE, UNIT, R0)
    forms = {key: icc(*args, 0.0) for key, args in FORMS.items()}
results.update({q: float(v) for q, v in chosen.items()})
results.update(msr=float(msr), msw=float(msw), msc=float(msc), mse=float(mse), n=float(n),
               left_out=float(left_out), raters=float(k))
for key, r in forms.items():
    for q, name in (('icc', 'form'), ('ci_lo', 'form_lo'), ('ci_hi', 'form_hi'),
                    ('f', 'form_f'), ('df1', 'form_df1'), ('df2', 'form_df2'), ('p', 'form_p')):
        results[name + '.' + key] = float(r[q])
print(results)";

/// The six forms of Shrout and Fleiss (1979): row label prefix in the tab "All forms", key
/// of the form and arguments of `icc()`.
const ICC_FORMS: [(&str, &str, &str); 6] = [
    ("ICC(1,1)", "1_1", "('oneway', 'agreement', 'single')"),
    ("ICC(2,1)", "2_1", "('twoway_random', 'agreement', 'single')"),
    ("ICC(3,1)", "3_1", "('twoway_mixed', 'consistency', 'single')"),
    ("ICC(1,k)", "1_k", "('oneway', 'agreement', 'average')"),
    ("ICC(2,k)", "2_k", "('twoway_random', 'agreement', 'average')"),
    ("ICC(3,k)", "3_k", "('twoway_mixed', 'consistency', 'average')"),
];

/// Exports the intraclass correlation (the form chosen and the six forms of Shrout and
/// Fleiss) to CSV + Python.
pub(crate) fn export_icc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let raters = &ctx.input.datasets;
    if raters.len() < 2 {
        return Err(PyExportError::Data(
            "The intraclass correlation needs at least two data sets (one per rater).".into(),
        ));
    }
    let titles: Vec<String> = raters.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let mut cols: Vec<Vec<Option<f64>>> = raters.iter().map(|&d| row_values(t, d)).collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&unique_names(&titles), &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Corrélation intraclasse (ICC)", "Intraclass correlation (ICC)");
    s.section("Corrélation intraclasse", "Intraclass correlation");
    s.note(
        "Une colonne par évaluateur, une ligne par sujet (la valeur de la ligne, ou la moyenne \
         de ses réplicats). Analyse de variance des sujets notés par tous les évaluateurs (une \
         valeur manquante écarte le sujet), puis l'ICC de McGraw et Wong (1996) : coefficient, \
         intervalle de confiance et test F de ICC = r0 (unilatéral). L'intervalle de la \
         moyenne des évaluateurs en accord absolu est la transformée de Spearman-Brown de celui \
         d'un seul évaluateur. Une somme des carrés au niveau du bruit d'arrondi, \
         (64ε)² · Σ x², vaut 0.",
        "One column per rater, one row per subject (the value of the row, or the mean of its \
         replicates). Analysis of variance of the subjects rated by every rater (a missing \
         value leaves the subject out), then the ICC of McGraw and Wong (1996): coefficient, \
         confidence interval and F test of ICC = r0 (one-tailed). The interval of the mean of \
         the raters in absolute agreement is the Spearman-Brown transform of the interval of a \
         single rater. A sum of squares at the level of the rounding noise, (64ε)² · Σ x², is \
         0.",
    );
    let forms: Vec<String> =
        ICC_FORMS.iter().map(|(_, key, args)| format!("    '{key}': {args},")).collect();
    s.code(&format!(
        "MODEL = {}\nTYPE = {}\nUNIT = {}\nR0 = {}\nCONF = {}\nFORMS = {{\n{}\n}}\n{ICC_PY}",
        pystr(ctx.s("model", "twoway_random")),
        pystr(ctx.s("type", "agreement")),
        pystr(ctx.s("unit", "single")),
        pynum(ctx.f("r0", 0.0).clamp(0.0, 0.99)),
        pynum(ctx.conf()),
        forms.join("\n"),
    ));
    let tab = ctx.book().rows("ICC");
    s.check("ICC", "results['icc']", num(find(tab, "ICC"), 0));
    let label = format!("{} of ICC", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of ICC, lower limit", "results['ci_lo']", lo);
    s.check("CI of ICC, upper limit", "results['ci_hi']", hi);
    s.check("F", "results['f']", num(find(tab, "F"), 0));
    s.check("DFn", "results['df1']", num(find(tab, "DFn"), 0));
    s.check("DFd", "results['df2']", num(find(tab, "DFd"), 0));
    s.check("P value", "results['p']", num(find(tab, "P value (one-tailed, ICC > r0)"), 0));
    for (label, key) in [
        ("Mean square between subjects", "msr"),
        ("Mean square within subjects", "msw"),
        ("Mean square between raters", "msc"),
        ("Residual mean square", "mse"),
        ("Number of subjects", "n"),
        ("Subjects left out (a value is missing)", "left_out"),
        ("Number of raters", "raters"),
    ] {
        s.check(label, format!("results['{key}']"), num(find(tab, label), 0));
    }
    let all = ctx.book().rows("All forms");
    for (prefix, key, _) in ICC_FORMS {
        let row = find_prefix(all, prefix);
        let q = |name: &str| format!("results['{name}.{key}']");
        s.check(prefix, q("form"), num(row, 0));
        let (lo, hi) = interval(row, 1);
        s.check(format!("{prefix}: CI, lower limit"), q("form_lo"), lo);
        s.check(format!("{prefix}: CI, upper limit"), q("form_hi"), hi);
        s.check(format!("{prefix}: F"), q("form_f"), num(row, 2));
        s.check(format!("{prefix}: DFn"), q("form_df1"), num(row, 3));
        s.check(format!("{prefix}: DFd"), q("form_df2"), num(row, 4));
        s.check(format!("{prefix}: P value"), q("form_p"), num(row, 5));
    }
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of Lin's concordance correlation coefficient (Lin, 1989; erratum 2000).
const CCC_PY: &str = r"a0, b0 = col_nums(headers[0]), col_nums(headers[1])
fa, fb = np.isfinite(a0), np.isfinite(b0)
keep = fa & fb
left_out = int(np.sum(fa ^ fb))
a, b = a0[keep], b0[keep]
n = len(a)
sh = a[0]
a, b = a - sh, b - sh
ma, mb = a.mean(), b.mean()
da, db = a - ma, b - mb
sa2, sb2, sab = float(np.mean(da * da)), float(np.mean(db * db)), float(np.mean(da * db))
sa, sb = math.sqrt(sa2), math.sqrt(sb2)
r = max(-1.0, min(1.0, sab / (sa * sb)))
v = sb / sa
u = (mb - ma) / math.sqrt(sa * sb)
cb = 2.0 / (v + 1.0 / v + u * u)
rho_c = max(-1.0, min(1.0, 2.0 * sab / (sa2 + sb2 + (mb - ma) ** 2)))
p2 = rho_c * rho_c
var_p = ((1 - r * r) * cb * cb * (1 - p2) + 2 * cb * p2 * (1 - rho_c) * u * u
         - 0.5 * cb * cb * p2 * (u ** 4)) / (n - 2)
se = math.sqrt(max(0.0, var_p))
if 1.0 - p2 <= 0.0:
    ci_lo = ci_hi = float(np.sign(rho_c))
else:
    z_est = math.atanh(rho_c)
    se_z = se / (1.0 - p2)
    zc = float(stats.norm.ppf(0.5 + CONF / 2))
    ci_lo, ci_hi = math.tanh(z_est - zc * se_z), math.tanh(z_est + zc * se_z)
results.update(rho_c=rho_c, ci_lo=ci_lo, ci_hi=ci_hi, se=se, r=r, cb=cb,
               scale_shift=v, location_shift=u, n=float(n), left_out=float(left_out))
print(results)";

/// Exports Lin's concordance correlation coefficient to CSV + Python.
pub(crate) fn export_ccc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    if ctx.input.datasets.len() < 2 {
        return Err(PyExportError::Data(
            "Lin's concordance correlation needs at least two data sets (methods A and B).".into(),
        ));
    }
    let (ia, ib) = variance_analysis::input::pick_pair(ctx.input, "a", "b", &ctx.input.datasets);
    let names = unique_names(&[t.datasets[ia].title.clone(), t.datasets[ib].title.clone()]);
    let mut cols = vec![row_values(t, ia), row_values(t, ib)];
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Concordance de Lin", "Lin's concordance correlation");
    s.section("Corrélation de concordance de Lin", "Lin's concordance correlation");
    s.note(
        "Une ligne par sujet mesuré par les deux méthodes (colonnes A et B). Coefficient de \
         concordance de Lin ρc = r · Cb (Lin, 1989 ; erratum Lin, 2000), précision r, exactitude \
         Cb, décalages d'échelle et de position, et intervalle par transformation z de Fisher.",
        "One row per subject measured by both methods (columns A and B). Lin's concordance \
         correlation ρc = r · Cb (Lin, 1989; erratum Lin, 2000), precision r, accuracy Cb, scale \
         and location shifts, and Fisher z-transformation confidence interval.",
    );
    s.code(&format!("CONF = {}\n{CCC_PY}", pynum(ctx.conf())));
    let tab = ctx.book().rows("Concordance");
    s.check(
        "Concordance correlation (ρc)",
        "results['rho_c']",
        num(find(tab, "Concordance correlation (ρc)"), 0),
    );
    let label = format!("{} of ρc", variance_analysis::build::ci_label(ctx.conf()));
    let (lo, hi) = interval(find(tab, &label), 0);
    s.check("CI of ρc, lower limit", "results['ci_lo']", lo);
    s.check("CI of ρc, upper limit", "results['ci_hi']", hi);
    for (label, key) in [
        ("Standard error (asymptotic)", "se"),
        ("Pearson r (precision)", "r"),
        ("Bias correction factor Cb (accuracy)", "cb"),
        ("Scale shift (SD B / SD A)", "scale_shift"),
        ("Location shift", "location_shift"),
        ("Number of pairs", "n"),
        ("Pairs left out (a value is missing)", "left_out"),
    ] {
        s.check(label, format!("results['{key}']"), num(find(tab, label), 0));
    }
    Ok(Export { script: s.finish(), data })
}

/// Python implementation of Passing-Bablok (1983) regression and the cusum linearity test.
const PABA_PY: &str = r"def paba_fit(x, y):
    n = len(x)
    i, j = np.triu_indices(n, k=1)
    def gap(u, v):
        return np.where(np.abs(u - v) < 1e-12 * (np.abs(u) + np.abs(v)) / 2, 0.0, u - v)
    dx, dy = gap(x[j], x[i]), gap(y[j], y[i])
    pos_cor = int(np.sum(dx * dy > 0)) >= int(np.sum(dx * dy < 0))
    yw = y if pos_cor else -y
    dy = dy if pos_cor else -dy
    size = np.max(np.abs([x[i], x[j], y[i], y[j]]), axis=0)
    minus_one = (dx != 0) & (dy != 0) & (np.abs(dx + dy) <= 1e-12 * size)
    keep = ((dx != 0) | (dy != 0)) & ~minus_one
    dx, dy = dx[keep], dy[keep]
    sl = np.sort(np.divide(dy, dx, out=np.full_like(dx, np.inf, dtype=float), where=dx != 0))
    N = len(sl)
    if N == 0:
        return None
    K = int(np.sum(sl < -1.0))
    def at_pos(p):
        return 0.5 * float(sl[int(math.floor(p)) - 1] + sl[int(math.ceil(p)) - 1])
    b_pos = (N + 1) / 2.0 + K
    if math.ceil(b_pos) > N:
        return None
    b = at_pos(b_pos)
    if not math.isfinite(b):
        return None
    a = float(np.median(yw - b * x))
    c_int = math.floor(float(stats.norm.ppf(0.5 + CONF / 2.0))
                       * math.sqrt(n * (n - 1) * (2 * n + 5) / 18.0) + 0.5)
    lo_p, hi_p = (N - c_int + 1) / 2.0 + K, (N + c_int + 1) / 2.0 + K
    if math.floor(lo_p) < 1 or math.ceil(hi_p) > N:
        b_lo, b_hi, a_lo, a_hi = -math.inf, math.inf, -math.inf, math.inf
    else:
        b_lo, b_hi = at_pos(lo_p), at_pos(hi_p)
        a_lo = float(np.median(yw - b_hi * x)) if math.isfinite(b_hi) else -math.inf
        a_hi = float(np.median(yw - b_lo * x)) if math.isfinite(b_lo) else math.inf
    if not pos_cor:
        b, b_lo, b_hi = -b, -b_hi, -b_lo
        a, a_lo, a_hi = -a, -a_hi, -a_lo
    res = (y - b * x) - a
    tol = 1e-12 * max(float(np.max(np.abs(y) + np.abs(b * x))), abs(a))
    n_pos, n_neg = int(np.sum(res > tol)), int(np.sum(res < -tol))
    if n_pos == 0 or n_neg == 0:
        cusum_h, cusum_p = 0.0, 1.0
    else:
        d = (x - x[0]) + b * (y - y[0])
        o = np.argsort(d)
        apart = np.diff(d[o]) > 1e-12 * float(np.max(np.abs(x) + np.abs(b * y)))
        d[o] = np.concatenate(([0], np.cumsum(apart)))
        d_ks = float(stats.ks_2samp(d[res > tol], d[res < -tol]).statistic)
        cusum_h = math.sqrt(n_pos * n_neg / (n_pos + n_neg)) * d_ks
        cusum_p = float(stats.kstwobign.sf(cusum_h)) if cusum_h > 0.0 else 1.0
    return dict(slope=b, intercept=a,
                x_intercept=float('nan') if b == 0.0 else -a / b,
                ci_slope_lo=b_lo, ci_slope_hi=b_hi,
                ci_intercept_lo=a_lo, ci_intercept_hi=a_hi,
                cusum_h=cusum_h, cusum_p=cusum_p, n=float(n), n_slopes=float(N))

def run_paba(ycols, nm):
    x_all = col_nums('X')
    xx, yy = [], []
    for cn in ycols:
        yv = col_nums(cn)
        ok = np.isfinite(x_all) & np.isfinite(yv)
        xx.extend(x_all[ok].tolist())
        yy.extend(yv[ok].tolist())
    if len(xx) < 3:
        return
    xa, ya = np.array(xx, dtype=float), np.array(yy, dtype=float)
    if np.ptp(xa) == 0.0 or np.ptp(ya) == 0.0:
        return
    fit = paba_fit(xa, ya)
    if fit is not None:
        for k, v in fit.items():
            results[f'{k}.{nm}'] = v";

/// Appends Passing-Bablok comparison checks for one dataset column `j`.
fn check_paba_set(ctx: &Ctx<'_>, s: &mut PyScript, j: usize, nm: &str) {
    let book = ctx.book();
    let best = book.section("Main results", "Fitted parameters");
    let ci_rows = book.section("Main results", &ctx.ci_label());
    let lin_rows = book.section("Main results", "Linearity (cusum test)");
    let data_rows = book.section("Main results", "Data");
    let key = |q: &str| format!("results[{}]", pystr(&format!("{q}.{nm}")));
    s.check(format!("{nm}: Slope"), key("slope"), num(find(best, "Slope"), j));
    s.check(format!("{nm}: Y-intercept"), key("intercept"), num(find(best, "Y-intercept"), j));
    s.check(format!("{nm}: X-intercept"), key("x_intercept"), num(find(best, "X-intercept"), j));
    let (slo, shi) = interval(find(ci_rows, "Slope"), j);
    s.check(format!("{nm}: CI slope lower"), key("ci_slope_lo"), slo);
    s.check(format!("{nm}: CI slope upper"), key("ci_slope_hi"), shi);
    let (ilo, ihi) = interval(find(ci_rows, "Y-intercept"), j);
    s.check(format!("{nm}: CI Y-intercept lower"), key("ci_intercept_lo"), ilo);
    s.check(format!("{nm}: CI Y-intercept upper"), key("ci_intercept_hi"), ihi);
    s.check(
        format!("{nm}: Cusum statistic H"),
        key("cusum_h"),
        num(find(lin_rows, "Cusum statistic H"), j),
    );
    s.check(format!("{nm}: Cusum P value"), key("cusum_p"), num(find(lin_rows, "P value"), j));
    s.check(
        format!("{nm}: Number of XY pairs"),
        key("n"),
        num(find(data_rows, "Number of XY pairs"), j),
    );
    s.check(
        format!("{nm}: Valid pairwise slopes"),
        key("n_slopes"),
        num(find(data_rows, "Valid pairwise slopes"), j),
    );
}

/// Exports a Passing-Bablok regression results sheet to CSV + Python.
pub(crate) fn export_passing_bablok(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, sets) =
        xy_wide_csv(ctx.table(), &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    if sets.is_empty() {
        return Err(PyExportError::Data(
            "Passing-Bablok regression needs at least one XY data set.".into(),
        ));
    }
    let mut s = ctx.script("Régression de Passing-Bablok", "Passing-Bablok regression");
    s.section("Régression de Passing-Bablok", "Passing-Bablok regression");
    s.note(
        "Régression non paramétrique de Passing-Bablok (1983) : médiane décalée des pentes entre \
         paires (pentes égales à −1 exclues), ordonnée à l'origine médiane, intervalles analytiques \
         sans hypothèse de distribution et test cusum de linéarité (Kolmogorov-Smirnov \
         asymptotique). Un nombre décimal n'est pas exact en binaire : les écarts inférieurs à \
         1e-12 des valeurs sont donc tenus pour nuls.",
        "Nonparametric Passing-Bablok (1983) regression: shifted median of pairwise slopes (slopes \
         equal to −1 excluded), median intercept, distribution-free analytical confidence \
         intervals and cusum linearity test (asymptotic Kolmogorov-Smirnov). A decimal is not \
         exact in binary, so gaps below 1e-12 of the values are taken as zero.",
    );
    s.code(&format!("CONF = {}\n{PABA_PY}", pynum(ctx.conf())));
    let tab_cols = ctx.book().columns("Main results");
    for (j, set) in sets.iter().enumerate() {
        let nm = tab_cols.get(j).map_or(set.title.as_str(), String::as_str);
        s.code(&format!("run_paba({}, {})", pystr_list(&set.columns), pystr(nm)));
        check_paba_set(ctx, &mut s, j, nm);
    }
    Ok(Export { script: s.finish(), data })
}
