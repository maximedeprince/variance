//! Agreement between raters: Cohen's kappa.

use super::Ctx;
use super::tables::{READ_COUNTS, counts_csv};
use crate::script::{find, interval, num, pynum, pystr, unique_names};
use crate::{Export, PyExportError};

/// Python implementation of Cohen's kappa, its standard errors (Fleiss, Cohen and Everitt,
/// 1969), interval, z test and maximum kappa.
const KAPPA_PY: &str = r"k = counts.shape[0]
dist = np.abs(np.subtract.outer(np.arange(k), np.arange(k))) / (k - 1)
W = {'linear': 1 - dist, 'quadratic': 1 - dist ** 2}.get(WEIGHTS, np.eye(k))
n = counts.sum()
p = counts / n
pr, pc = p.sum(axis=1), p.sum(axis=0)
po = float(np.sum(W * p))
pe = float(np.sum(W * np.outer(pr, pc)))
kappa = (po - pe) / (1 - pe)
wr, wc = W @ pc, W.T @ pr
wrc = np.add.outer(wr, wc)
s1 = np.sum(p * (W - wrc * (1 - kappa)) ** 2) - (kappa - pe * (1 - kappa)) ** 2
s0 = np.sum(np.outer(pr, pc) * (W - wrc) ** 2) - pe ** 2
se = math.sqrt(max(0.0, s1 / (n * (1 - pe) ** 2)))
se0 = math.sqrt(max(0.0, s0 / (n * (1 - pe) ** 2)))
zc = float(stats.norm.ppf(0.5 + CONF / 2))
z = kappa / se0 if se0 > 0 else float('nan')
results.update(po=po, pe=pe, kappa=kappa, se=se, ci_lo=kappa - zc * se,
               ci_hi=kappa + zc * se, se0=se0, z=z, p=float(2 * stats.norm.sf(abs(z))),
               n=float(n), k=float(k))
if WEIGHTS == 'none':
    results['kmax'] = (float(np.minimum(pr, pc).sum()) - pe) / (1 - pe)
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
