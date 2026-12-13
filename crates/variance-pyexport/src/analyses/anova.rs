//! One-way ANOVA (ordinary, Welch and Brown-Forsythe, repeated measures), Kruskal-Wallis and
//! Friedman tests with Dunn's comparisons, ordinary two-way ANOVA, and their multiple
//! comparisons.

use super::mc::{check_pairs, compare_pairs_function};
use super::{
    Ctx, center_note, close_values, column_values, log10_rel_function, need_raw_values, noise_rule,
    offset_values, p_adjust_function, row_values, trim_rows, wide_columns_csv,
};
use crate::script::{Csv, CsvField, PyScript, find, num, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};
use variance_core::results::{ResultRow, RowStyle};

/// Exports a one-way ANOVA (or Kruskal-Wallis / Friedman test) to CSV + Python.
pub(crate) fn export_anova1(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data(
            "This analysis needs at least two data sets with values.".into(),
        ));
    }
    let paired = ctx.s("design", "unpaired") == "paired";
    let dist = ctx.s("distribution", "normal");
    let mixed = !ctx.book().section("ANOVA results", "Mixed-effects model (REML)").is_empty();
    if mixed && dist != "nonparametric" {
        return Err(PyExportError::OptionNotCovered(
            "the mixed-effects model (REML) of repeated measures (Check in R reproduces it)".into(),
        ));
    }
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs
        .iter()
        .map(|g| if paired { row_values(t, g.dataset) } else { column_values(t, g.dataset) })
        .collect();
    trim_rows(&mut cols);
    let rel_logs = dist == "lognormal" && close_values(cols.iter().flatten().flatten());
    let center = dist == "normal" && offset_values(cols.iter().flatten().flatten());
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);

    let (fr, en) = match (dist, paired) {
        ("nonparametric", true) => {
            ("ANOVA à un facteur - test de Friedman", "One-way ANOVA - Friedman test")
        }
        ("nonparametric", false) if ctx.s("nonparam", "kruskal") == "jonckheere" => (
            "ANOVA à un facteur - test de Jonckheere-Terpstra",
            "One-way ANOVA - Jonckheere-Terpstra test",
        ),
        ("nonparametric", false) => {
            ("ANOVA à un facteur - test de Kruskal-Wallis", "One-way ANOVA - Kruskal-Wallis test")
        }
        (_, true) => ("ANOVA à un facteur - mesures répétées", "One-way ANOVA - repeated measures"),
        ("lognormal", false) => {
            ("ANOVA à un facteur sur les logarithmes", "One-way ANOVA on logarithms")
        }
        _ => ("ANOVA à un facteur", "One-way ANOVA"),
    };
    let mut s = ctx.script(fr, en);
    groups_block(&mut s, &names, dist, rel_logs, center);
    s.code(&format!("CONF = {}", pynum(ctx.conf())));
    let res = ctx.book().rows("ANOVA results");
    match (dist, paired) {
        ("nonparametric", true) => friedman(ctx, &mut s, res),
        ("nonparametric", false) if ctx.s("nonparam", "kruskal") == "jonckheere" => {
            jonckheere(ctx, &mut s, res);
        }
        ("nonparametric", false) => kruskal(ctx, &mut s, res),
        (_, true) => {
            repeated(ctx, &mut s);
            comparisons(ctx, &mut s, &names);
        }
        _ => {
            ordinary(ctx, &mut s);
            comparisons(ctx, &mut s, &names);
        }
    }
    Ok(Export { script: s.finish(), data })
}

/// Reads the groups (logarithms, centering, noise rule) into `groups`.
fn groups_block(s: &mut PyScript, names: &[String], dist: &str, rel_logs: bool, center: bool) {
    s.section("Les groupes", "The groups");
    s.code(&format!(
        "columns = {}\ndata = {{name: col_nums(name) for name in columns}}",
        pystr_list(names)
    ));
    if dist == "lognormal" {
        s.note(
            "ANOVA sur les logarithmes : toutes les statistiques portent sur les logarithmes \
             décimaux des valeurs (positives).",
            "ANOVA on logarithms: every statistic works on the base-10 logarithms of the \
             (positive) values.",
        );
        if rel_logs {
            log10_rel_function(s);
            s.code(&format!(
                "log_ref = data[{first}][np.isfinite(data[{first}])][0]\n\
                 data = {{name: log10_rel(v, log_ref) for name, v in data.items()}}",
                first = pystr(&names[0])
            ));
        } else {
            s.code("data = {name: np.log10(v) for name, v in data.items()}");
        }
    }
    if dist != "nonparametric" {
        noise_rule(s, "np.concatenate(list(data.values()))");
    }
    if center {
        center_note(s);
        s.code(
            "center = np.nanmean(np.concatenate(list(data.values())))\n\
             data = {name: v - center for name, v in data.items()}",
        );
    }
    s.note(
        "groups : les valeurs de chaque groupe, sans les valeurs manquantes.",
        "groups: the values of each group, without the missing values.",
    );
    s.code("groups = {name: v[np.isfinite(v)] for name, v in data.items()}");
}

/// Emits the ordinary one-way ANOVA, the Welch and Brown-Forsythe tests, the tests of equal
/// variances and the test for linear trend.
fn ordinary(ctx: &Ctx<'_>, s: &mut PyScript) {
    s.section("ANOVA à un facteur", "One-way ANOVA");
    s.note(
        "Table d'ANOVA : sommes des carrés entre groupes et dans les groupes, ddl, carrés \
         moyens, F et P (scipy.stats.f_oneway donne le même F). R² = SC entre groupes / SC \
         totale.",
        "ANOVA table: between- and within-group sums of squares, df, mean squares, F and P \
         (scipy.stats.f_oneway gives the same F). R squared = between-group SS / total SS.",
    );
    s.code(
        r"used = [g for g in groups.values() if len(g)]
values = np.concatenate(used)
grand = np.mean(values)
results['ss.between'] = clean(sum(len(g) * (np.mean(g) - grand) ** 2 for g in used))
results['ss.within'] = clean(sum(np.sum((g - np.mean(g)) ** 2) for g in used))
results['df.between'] = len(used) - 1
results['df.within'] = len(values) - len(used)
results['ms.between'] = results['ss.between'] / results['df.between']
results['ms.within'] = results['ss.within'] / results['df.within']
results['f'] = results['ms.between'] / results['ms.within']
results['p'] = float(stats.f.sf(results['f'], results['df.between'], results['df.within']))
results['ss.total'] = float(np.sum((values - grand) ** 2))
results['df.total'] = len(values) - 1
results['r2'] = results['ss.between'] / results['ss.total']
print(stats.f_oneway(*used))
mse = results['ms.within']
df_err = results['df.within']",
    );
    let summary = ctx.book().section("ANOVA results", "ANOVA summary");
    s.check("F", "results['f']", num(find(summary, "F"), 0));
    s.check("P value", "results['p']", num(find(summary, "P value"), 0));
    s.check("R squared", "results['r2']", num(find(summary, "R squared"), 0));
    let at = ctx.book().rows("ANOVA table");
    for (label, tag) in
        [("Between groups", "between"), ("Within groups (residual)", "within"), ("Total", "total")]
    {
        let row = find(at, label);
        s.check(format!("{label}: SS"), format!("results['ss.{tag}']"), num(row, 0));
        s.check(format!("{label}: DF"), format!("results['df.{tag}']"), num(row, 1));
        if tag != "total" {
            s.check(format!("{label}: MS"), format!("results['ms.{tag}']"), num(row, 2));
        }
    }
    welch_brown_forsythe(ctx, s);
    variance_tests(ctx, s);
    linear_trend(ctx, s);
}

/// Emits the Brown-Forsythe and Welch ANOVA, which do not assume equal SDs, when shown.
fn welch_brown_forsythe(ctx: &Ctx<'_>, s: &mut PyScript) {
    let bf = ctx.book().section("ANOVA results", "Brown-Forsythe ANOVA test");
    let welch = ctx.book().section("ANOVA results", "Welch's ANOVA test");
    if bf.is_empty() && welch.is_empty() {
        return;
    }
    s.section("ANOVA de Brown-Forsythe et de Welch", "Brown-Forsythe and Welch ANOVA");
    s.note(
        "Ces deux tests ne supposent pas des écarts-types égaux ; ils utilisent les groupes d'au \
         moins deux valeurs. Welch : W = Σ wi (mi − m̄w)² / (k − 1) / (1 + 2(k − 2)Λ/(k² − 1)), \
         wi = ni/si², ddl (k − 1, (k² − 1)/(3Λ)). Brown-Forsythe : F* = Σ ni (mi − m)² / \
         Σ (1 − ni/N) si², avec les ddl de Satterthwaite au dénominateur.",
        "These two tests do not assume equal SDs; they use the groups of at least two values. \
         Welch: W = Σ wi (mi − m̄w)² / (k − 1) / (1 + 2(k − 2)Λ/(k² − 1)), wi = ni/si², df \
         (k − 1, (k² − 1)/(3Λ)). Brown-Forsythe: F* = Σ ni (mi − m)² / Σ (1 − ni/N) si², with \
         Satterthwaite's df in the denominator.",
    );
    s.code(
        r"big = [g for g in groups.values() if len(g) >= 2]
nu = np.array([len(g) for g in big], dtype=float)
mu = np.array([np.mean(g) for g in big])
vu = np.array([np.var(g, ddof=1) for g in big])
k_used = len(big)",
    );
    if !welch.is_empty() {
        s.code(
            r"w = nu / vu
mw = np.sum(w * mu) / np.sum(w)
lam = np.sum((1 - w / np.sum(w)) ** 2 / (nu - 1))
results['welch_f'] = (np.sum(w * (mu - mw) ** 2) / (k_used - 1)
                      / (1 + 2 * (k_used - 2) * lam / (k_used ** 2 - 1)))
results['welch_df1'] = k_used - 1
results['welch_df2'] = (k_used ** 2 - 1) / (3 * lam)
results['welch_p'] = float(stats.f.sf(results['welch_f'], results['welch_df1'],
                                      results['welch_df2']))",
        );
        s.check("Welch: W", "results['welch_f']", num(find(welch, "W"), 0));
        s.check("Welch: DFn", "results['welch_df1']", num(find(welch, "DFn"), 0));
        s.check("Welch: DFd", "results['welch_df2']", num(find(welch, "DFd"), 0));
        s.check("Welch: P value", "results['welch_p']", num(find(welch, "P value"), 0));
    }
    if !bf.is_empty() {
        s.code(
            r"cw = (1 - nu / np.sum(nu)) * vu
results['bf_f'] = np.sum(nu * (mu - np.mean(np.concatenate(big))) ** 2) / np.sum(cw)
results['bf_df1'] = k_used - 1
results['bf_df2'] = 1 / np.sum((cw / np.sum(cw)) ** 2 / (nu - 1))
results['bf_p'] = float(stats.f.sf(results['bf_f'], results['bf_df1'], results['bf_df2']))",
        );
        s.check("Brown-Forsythe: F*", "results['bf_f']", num(find(bf, "F*"), 0));
        s.check("Brown-Forsythe: DFn", "results['bf_df1']", num(find(bf, "DFn"), 0));
        s.check("Brown-Forsythe: DFd", "results['bf_df2']", num(find(bf, "DFd"), 0));
        s.check("Brown-Forsythe: P value", "results['bf_p']", num(find(bf, "P value"), 0));
    }
}

/// Emits the Brown-Forsythe (median-centered Levene) and Bartlett tests when shown.
fn variance_tests(ctx: &Ctx<'_>, s: &mut PyScript) {
    let lev = ctx.book().section("ANOVA results", "Brown-Forsythe test (equal variances)");
    let bart = ctx.book().section("ANOVA results", "Bartlett's test");
    if !lev.is_empty() || !bart.is_empty() {
        s.section("Égalité des variances", "Equality of the variances");
    }
    if !lev.is_empty() {
        s.note(
            "Test de Brown-Forsythe : ANOVA des écarts absolus de chaque valeur à la médiane de \
             son groupe (scipy.stats.levene, center='median').",
            "Brown-Forsythe test: ANOVA of the absolute deviations of each value from the median \
             of its group (scipy.stats.levene, center='median').",
        );
        s.code(
            r"levene = stats.levene(*used, center='median')
results['lev_f'] = float(levene.statistic)
results['lev_df1'] = len(used) - 1
results['lev_df2'] = len(values) - len(used)
results['lev_p'] = float(levene.pvalue)",
        );
        s.check("Brown-Forsythe test: F", "results['lev_f']", num(find(lev, "F"), 0));
        s.check("Brown-Forsythe test: DFn", "results['lev_df1']", num(find(lev, "DFn"), 0));
        s.check("Brown-Forsythe test: DFd", "results['lev_df2']", num(find(lev, "DFd"), 0));
        s.check("Brown-Forsythe test: P value", "results['lev_p']", num(find(lev, "P value"), 0));
    }
    if !bart.is_empty() {
        s.note(
            "Test de Bartlett sur les groupes d'au moins deux valeurs (scipy.stats.bartlett).",
            "Bartlett's test on the groups of at least two values (scipy.stats.bartlett).",
        );
        s.code(
            r"two_plus = [g for g in groups.values() if len(g) >= 2]
bartlett = stats.bartlett(*two_plus)
results['bart_chi2'] = float(bartlett.statistic)
results['bart_df'] = len(two_plus) - 1
results['bart_p'] = float(bartlett.pvalue)",
        );
        s.check(
            "Bartlett's statistic (corrected)",
            "results['bart_chi2']",
            num(find(bart, "Bartlett's statistic (corrected)"), 0),
        );
        s.check("Bartlett: DF", "results['bart_df']", num(find(bart, "DF"), 0));
        s.check("Bartlett: P value", "results['bart_p']", num(find(bart, "P value"), 0));
    }
}

/// Emits the test for linear trend across the order of the columns, when shown.
fn linear_trend(ctx: &Ctx<'_>, s: &mut PyScript) {
    let trend = ctx.book().rows("Test for linear trend");
    if trend.is_empty() {
        return;
    }
    s.section("Test de tendance linéaire", "Test for linear trend");
    s.note(
        "Les groupes reçoivent les rangs 1, 2, 3… dans l'ordre des colonnes ; la somme des \
         carrés expliquée par la droite valeur ~ rang est testée contre le carré moyen \
         résiduel de l'ANOVA (F à 1 et ddl résiduels).",
        "The groups get the ranks 1, 2, 3… in the order of the columns; the sum of squares \
         explained by the line value ~ rank is tested against the residual mean square of the \
         ANOVA (F with 1 and the residual df).",
    );
    s.code(
        r"score = np.concatenate([np.full(len(g), c + 1.0) for c, g in enumerate(groups.values())])
fit = stats.linregress(score, values)
ss_trend = clean(fit.slope ** 2 * np.sum((score - np.mean(score)) ** 2))
results['trend_slope'] = float(fit.slope)
results['trend_r2'] = ss_trend / results['ss.total']
results['trend_f'] = ss_trend / mse
results['trend_p'] = float(stats.f.sf(results['trend_f'], 1, df_err))",
    );
    s.check("Trend: slope", "results['trend_slope']", num(find(trend, "Slope"), 0));
    s.check("Trend: R squared", "results['trend_r2']", num(find(trend, "R squared"), 0));
    s.check("Trend: F (1, DFd)", "results['trend_f']", num(find(trend, "F (1, DFd)"), 0));
    s.check("Trend: P value", "results['trend_p']", num(find(trend, "P value"), 0));
}

/// Emits the repeated measures ANOVA of the complete rows, with Geisser-Greenhouse's epsilon.
fn repeated(ctx: &Ctx<'_>, s: &mut PyScript) {
    let gg = ctx.s("sphericity", "gg") == "gg";
    s.section("ANOVA à mesures répétées", "Repeated measures ANOVA");
    s.note(
        "Seules les lignes complètes (un sujet mesuré dans tous les groupes) entrent dans \
         l'ANOVA à mesures répétées, l'ANOVA à deux facteurs sans interaction valeur ~ \
         traitement + sujet. ε de Geisser-Greenhouse à partir de la matrice de covariance des \
         groupes centrée en lignes et en colonnes, borné à [1/(k − 1) ; 1] (1 par convention \
         quand cette matrice est nulle).",
        "Only the complete rows (a subject measured in every group) enter the repeated measures \
         ANOVA, the two-way ANOVA without interaction value ~ treatment + subject. \
         Geisser-Greenhouse's ε from the covariance matrix of the groups centered by rows and \
         by columns, bounded to [1/(k − 1); 1] (1 by convention when this matrix vanishes).",
    );
    s.code(
        r"complete = np.column_stack(list(data.values()))
complete = complete[np.all(np.isfinite(complete), axis=1)]
n, k = complete.shape
grand = np.mean(complete)
row_means = complete.mean(axis=1, keepdims=True)
col_means = complete.mean(axis=0, keepdims=True)
ss_t = clean(n * np.sum((col_means - grand) ** 2))
ss_s = clean(k * np.sum((row_means - grand) ** 2))
ss_r = clean(np.sum((complete - row_means - col_means + grand) ** 2))
df_t, df_s, df_r = k - 1, n - 1, (n - 1) * (k - 1)
results['f'] = (ss_t / df_t) / (ss_r / df_r)
results['subj_f'] = (ss_s / df_s) / (ss_r / df_r)
results['subj_p'] = float(stats.f.sf(results['subj_f'], df_s, df_r))
results['r2'] = ss_t / (ss_t + ss_r)
S = np.cov(complete, rowvar=False)
C = S - S.mean(axis=1, keepdims=True) - S.mean(axis=0, keepdims=True) + S.mean()
if np.sum(C ** 2) <= (64 * np.finfo(float).eps) ** 2 * np.sum(S ** 2):
    results['gg_eps'] = 1.0
else:
    results['gg_eps'] = min(1.0, max(1 / (k - 1), np.trace(C) ** 2 / ((k - 1) * np.sum(C ** 2))))",
    );
    if gg {
        s.note(
            "Sphéricité non supposée : les deux ddl de F sont multipliés par ε.",
            "Sphericity not assumed: both df of F are multiplied by ε.",
        );
        s.code(
            "results['p'] = float(stats.f.sf(results['f'], results['gg_eps'] * df_t, \
             results['gg_eps'] * df_r))",
        );
    } else {
        s.note("Sphéricité supposée : pas de correction.", "Sphericity assumed: no correction.");
        s.code("results['p'] = float(stats.f.sf(results['f'], df_t, df_r))");
    }
    s.code(
        r"for tag, ss, d in (('treat', ss_t, df_t), ('subj', ss_s, df_s), ('resid', ss_r, df_r)):
    results[f'ss.{tag}'], results[f'df.{tag}'], results[f'ms.{tag}'] = ss, d, ss / d
results['ss.total'] = float(np.sum((complete - grand) ** 2))
results['df.total'] = n * k - 1
mse = ss_r / df_r
df_err = df_r",
    );
    let main = ctx.book().section("ANOVA results", "Repeated measures ANOVA");
    s.check("F", "results['f']", num(find(main, "F"), 0));
    s.check("P value", "results['p']", num(find(main, "P value"), 0));
    s.check(
        "Geisser-Greenhouse's epsilon",
        "results['gg_eps']",
        num(find(main, "Geisser-Greenhouse's epsilon"), 0),
    );
    s.check("R squared", "results['r2']", num(find(main, "R squared"), 0));
    let m = ctx.book().section("ANOVA results", "Effectiveness of the matching");
    s.check("Matching: F", "results['subj_f']", num(find(m, "F"), 0));
    s.check("Matching: P value", "results['subj_p']", num(find(m, "P value"), 0));
    let at = ctx.book().rows("ANOVA table");
    for (label, tag) in [
        ("Between groups", "treat"),
        ("Between subjects (rows)", "subj"),
        ("Residual", "resid"),
        ("Total", "total"),
    ] {
        let row = find(at, label);
        s.check(format!("{label}: SS"), format!("results['ss.{tag}']"), num(row, 0));
        s.check(format!("{label}: DF"), format!("results['df.{tag}']"), num(row, 1));
        if tag != "total" {
            s.check(format!("{label}: MS"), format!("results['ms.{tag}']"), num(row, 2));
        }
    }
}

/// Position of the control among the groups analysed.
fn control_index(ctx: &Ctx<'_>) -> usize {
    let gs = variance_analysis::input::groups(ctx.input);
    let datasets: Vec<usize> = gs.iter().map(|g| g.dataset).collect();
    let first = datasets.first().copied().unwrap_or(0);
    let c = variance_analysis::input::dataset_param(ctx.input, "control", first);
    datasets.iter().position(|&d| d == c).unwrap_or(0)
}

/// Python list of the pairs of groups compared: every pair, or each group with the control.
fn pairs_code(ctx: &Ctx<'_>) -> String {
    if ctx.s("comparisons", "all") == "control" {
        format!(
            "control = {}\npairs = [(control, j) for j in range(len(groups)) if j != control]",
            control_index(ctx)
        )
    } else {
        "pairs = [(a, b) for a in range(len(groups)) for b in range(a + 1, len(groups))]".into()
    }
}

/// Emits the multiple comparisons after an ordinary or repeated measures ANOVA.
fn comparisons(ctx: &Ctx<'_>, s: &mut PyScript, names: &[String]) {
    let rows = ctx.book().rows("Multiple comparisons");
    if rows.is_empty() {
        return;
    }
    let mut test = ctx.s("mc_test", "tukey");
    if ctx.s("comparisons", "all") == "control" && test == "tukey" {
        test = "dunnett";
    }
    s.section("Comparaisons multiples", "Multiple comparisons");
    if test == "dunnett" && ctx.s("mc_test", "tukey") == "tukey" {
        s.note(
            "Comparaisons à un témoin : Variance remplace alors la méthode de Tukey par celle \
             de Dunnett.",
            "Comparisons with a control: Variance then replaces Tukey's method by Dunnett's.",
        );
    }
    if ctx.s("comparisons", "all") == "control" {
        let c = &names[control_index(ctx)];
        s.note(
            &format!("Chaque groupe est comparé au témoin « {c} »."),
            &format!("Each group is compared with the control \"{c}\"."),
        );
    }
    compare_pairs_function(s, test);
    s.code(&format!(
        "{}\nmc = compare_pairs(groups, pairs, mse, df_err, CONF)\nprint(mc)",
        pairs_code(ctx)
    ));
    let details = ctx.book().rows("Multiple comparisons (details)");
    check_pairs(s, "mc", rows, details, test, "");
}

/// Adjustment method of Dunn's comparisons (the methods that do not apply to ranks give
/// Bonferroni's correction).
fn dunn_method(ctx: &Ctx<'_>) -> &'static str {
    match ctx.s("mc_test", "tukey") {
        "sidak" => "sidak",
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fdr_bky" => "fdr_bky",
        "fdr_bh" => "fdr_bh",
        "fdr_by" => "fdr_by",
        "fisher" => "none",
        _ => "bonferroni",
    }
}

/// Checks the mean rank of each group.
fn mean_rank_checks(s: &mut PyScript, res: &[ResultRow]) {
    for r in res {
        if let Some(g) = r.label.strip_prefix("Mean rank of ") {
            s.check(
                format!("Mean rank of {g}"),
                format!("results['mean_rank'][{}]", pystr(g)),
                num(Some(r), 0),
            );
        }
    }
}

/// Emits Dunn's comparisons (the standard error `se_code` of each pair given in Python) and
/// their checks.
fn dunn(ctx: &Ctx<'_>, s: &mut PyScript, se_code: &str) {
    let mt = ctx.book().rows("Multiple comparisons");
    if mt.is_empty() {
        return;
    }
    let method = dunn_method(ctx);
    s.section("Comparaisons multiples de Dunn", "Dunn's multiple comparisons");
    p_adjust_function(s);
    s.code(&format!(
        "{pairs}\nnames = list(groups)\ndunn = {{}}\nrank_diff = np.array([results['mean_rank'][names[a]] \
         - results['mean_rank'][names[b]] for a, b in pairs])\n{se_code}\n\
         z = rank_diff / se\np_adj = p_adjust(2 * stats.norm.sf(np.abs(z)), {method})\n\
         for r, (a, b) in enumerate(pairs):\n\
         \x20   dunn[f'{{names[a]}} vs. {{names[b]}}'] = dict(rank_diff=rank_diff[r], p_adj=p_adj[r])\n\
         print(dunn)",
        pairs = pairs_code(ctx),
        method = pystr(method)
    ));
    for r in mt {
        if !r.label.contains(" vs. ") || r.cells.is_empty() {
            continue;
        }
        let at = |c: &str| format!("dunn[{}][{}]", pystr(&r.label), pystr(c));
        s.check(format!("{} - mean rank diff.", r.label), at("rank_diff"), num(Some(r), 0));
        s.check(format!("{} - adjusted P", r.label), at("p_adj"), num(Some(r), 3));
    }
}

/// Emits the Kruskal-Wallis test and Dunn's comparisons.
fn kruskal(ctx: &Ctx<'_>, s: &mut PyScript, res: &[ResultRow]) {
    s.section("Test de Kruskal-Wallis", "Kruskal-Wallis test");
    s.note(
        "scipy.stats.kruskal : statistique H sur les rangs de toutes les valeurs, corrigée des \
         ex aequo, comparée à la loi du χ² à k − 1 ddl.",
        "scipy.stats.kruskal: statistic H on the ranks of all the values, corrected for ties, \
         compared with the chi-square distribution with k − 1 df.",
    );
    s.code(
        r"used = [g for g in groups.values() if len(g)]
kw = stats.kruskal(*used)
print(kw)
results['stat'] = float(kw.statistic)
results['p'] = float(kw.pvalue)
values = np.concatenate(list(groups.values()))
ranks = stats.rankdata(values)
bounds = np.cumsum([0] + [len(g) for g in groups.values()])
results['mean_rank'] = {name: float(np.mean(ranks[bounds[c]:bounds[c + 1]]))
                        for c, name in enumerate(groups)}",
    );
    s.check("P value", "results['p']", num(find(res, "P value"), 0));
    s.check(
        "Kruskal-Wallis statistic",
        "results['stat']",
        num(find(res, "Kruskal-Wallis statistic"), 0),
    );
    mean_rank_checks(s, res);
    if !ctx.book().rows("Multiple comparisons").is_empty() {
        s.note(
            "Test de Dunn : z = (rang moyen i − rang moyen j) / √(S² (1/ni + 1/nj)), avec \
             S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrigé des ex aequo ; P bilatérale de la \
             loi normale, puis correction.",
            "Dunn's test: z = (mean rank i − mean rank j) / √(S² (1/ni + 1/nj)), with \
             S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrected for ties; two-tailed P value of \
             the normal distribution, then correction.",
        );
    }
    dunn(
        ctx,
        s,
        "N = len(values)\n_, ties = np.unique(values, return_counts=True)\n\
         s2 = N * (N + 1) / 12 - np.sum(ties ** 3 - ties) / (12 * (N - 1))\n\
         n_g = np.array([len(g) for g in groups.values()], dtype=float)\n\
         se = np.array([math.sqrt(s2 * (1 / n_g[a] + 1 / n_g[b])) for a, b in pairs])",
    );
}

/// Python (`NumPy` / `SciPy`) computation of the Jonckheere-Terpstra trend test.
const JONCKHEERE_PY: &str = r"used = [np.sort(g) for g in groups.values() if len(g)]
ns = np.array([len(g) for g in used], dtype=float)
N = int(ns.sum())
J = 0.0
for i in range(len(used)):
    for j in range(i + 1, len(used)):
        a, b = used[i], used[j]
        lo = np.searchsorted(b, a, side='left')
        hi = np.searchsorted(b, a, side='right')
        J += float(np.sum(len(b) - hi) + 0.5 * np.sum(hi - lo))
values = np.concatenate(list(groups.values()))
_, ts = np.unique(values, return_counts=True)
ts = ts.astype(float)
mu_j = (N * N - float(np.sum(ns ** 2))) / 4.0
var_j = (
    (N * (N - 1) * (2 * N + 5) - float(np.sum(ns * (ns - 1) * (2 * ns + 5))) - float(np.sum(ts * (ts - 1) * (2 * ts + 5)))) / 72.0
    + float(np.sum(ns * (ns - 1) * (ns - 2))) * float(np.sum(ts * (ts - 1) * (ts - 2))) / (36.0 * N * (N - 1) * (N - 2))
    + float(np.sum(ns * (ns - 1))) * float(np.sum(ts * (ts - 1))) / (8.0 * N * (N - 1))
)
z_j = (J - mu_j) / math.sqrt(var_j)
if len(ts) == N and N <= 100:
    def mw_pmf(a, b):
        s_len, t_len = (a, b) if a <= b else (b, a)
        prev = [np.array([1.0])] * (s_len + 1)
        for ii in range(1, t_len + 1):
            cur = [np.array([1.0])]
            for jj in range(1, s_len + 1):
                row = np.zeros(ii * jj + 1)
                left = cur[jj - 1]
                row[:len(left)] += left
                up = prev[jj]
                row[jj:jj + len(up)] += up
                cur.append(row)
            prev = cur
        c = prev[s_len]
        return c / c.sum()
    pmf = np.array([1.0])
    acc = int(ns[0])
    for nj in ns[1:]:
        pmf = np.convolve(pmf, mw_pmf(acc, int(nj)))
        acc += int(nj)
    idx = int(round(J))
    p_inc = 1.0 if idx == 0 else min(1.0, float(pmf[idx:].sum()))
    p_dec = 1.0 if idx + 1 >= len(pmf) else min(1.0, float(pmf[:idx + 1].sum()))
    if JT_ALT == 'increasing':
        p_jt = p_inc
    elif JT_ALT == 'decreasing':
        p_jt = p_dec
    else:
        p_jt = min(1.0, 2.0 * min(p_inc, p_dec))
else:
    if JT_ALT == 'increasing':
        p_jt = float(stats.norm.sf(z_j))
    elif JT_ALT == 'decreasing':
        p_jt = float(stats.norm.cdf(z_j))
    else:
        p_jt = min(1.0, float(2.0 * stats.norm.sf(abs(z_j))))
results['stat'] = float(J)
results['z'] = float(z_j)
results['p'] = float(p_jt)
ranks = stats.rankdata(values)
bounds = np.cumsum([0] + [len(g) for g in groups.values()])
results['mean_rank'] = {name: float(np.mean(ranks[bounds[c]:bounds[c + 1]]))
                        for c, name in enumerate(groups)}";

/// Emits the Jonckheere-Terpstra trend test for ordered independent groups and Dunn's comparisons.
fn jonckheere(ctx: &Ctx<'_>, s: &mut PyScript, res: &[ResultRow]) {
    let alt = ctx.s("jt_alternative", "two");
    s.section("Test de tendance de Jonckheere-Terpstra", "Jonckheere-Terpstra trend test");
    s.note(
        "Somme J des statistiques U de Mann-Whitney sur toutes les paires de groupes ordonnées \
         (i < j). P exacte par convolution de Harding sans ex aequo et N ≤ 100 ; approximation \
         normale à variance corrigée des ex aequo sinon.",
        "Sum J of Mann-Whitney U statistics over all ordered pairs of groups (i < j). Exact P \
         value by Harding convolution when untied and N ≤ 100; tie-corrected normal approximation \
         otherwise.",
    );
    s.code(&format!("JT_ALT = {}\n{JONCKHEERE_PY}", pystr(alt)));
    s.check("P value", "results['p']", num(find(res, "P value"), 0));
    s.check(
        "Jonckheere-Terpstra statistic (J)",
        "results['stat']",
        num(find(res, "Jonckheere-Terpstra statistic (J)"), 0),
    );
    s.check("Standardized J (z)", "results['z']", num(find(res, "Standardized J (z)"), 0));
    mean_rank_checks(s, res);
    if !ctx.book().rows("Multiple comparisons").is_empty() {
        s.note(
            "Test de Dunn : z = (rang moyen i − rang moyen j) / √(S² (1/ni + 1/nj)), avec \
             S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrigé des ex aequo ; P bilatérale de la \
             loi normale, puis correction.",
            "Dunn's test: z = (mean rank i − mean rank j) / √(S² (1/ni + 1/nj)), with \
             S² = N(N + 1)/12 − Σ(t³ − t)/(12(N − 1)) corrected for ties; two-tailed P value of \
             the normal distribution, then correction.",
        );
    }
    dunn(
        ctx,
        s,
        "N = len(values)\n_, ties = np.unique(values, return_counts=True)\n\
         s2 = N * (N + 1) / 12 - np.sum(ties ** 3 - ties) / (12 * (N - 1))\n\
         n_g = np.array([len(g) for g in groups.values()], dtype=float)\n\
         se = np.array([math.sqrt(s2 * (1 / n_g[a] + 1 / n_g[b])) for a, b in pairs])",
    );
}

/// Emits the Friedman test on the complete rows and Dunn's comparisons.
fn friedman(ctx: &Ctx<'_>, s: &mut PyScript, res: &[ResultRow]) {
    s.section("Test de Friedman", "Friedman test");
    s.note(
        "Sur les lignes complètes : les valeurs de chaque sujet sont classées entre elles, puis \
         Fr = (12 Σ Rj² − 3 n² k (k + 1)²) / (n k (k + 1) − Σ(t³ − t)/(k − 1)), corrigé des ex \
         aequo, comparé à la loi du χ² à k − 1 ddl (scipy.stats.friedmanchisquare donne la \
         même valeur à partir de trois groupes).",
        "On the complete rows: the values of each subject are ranked among themselves, then \
         Fr = (12 Σ Rj² − 3 n² k (k + 1)²) / (n k (k + 1) − Σ(t³ − t)/(k − 1)), corrected for \
         ties, compared with the chi-square distribution with k − 1 df \
         (scipy.stats.friedmanchisquare gives the same value from three groups on).",
    );
    s.code(
        r"complete = np.column_stack(list(data.values()))
complete = complete[np.all(np.isfinite(complete), axis=1)]
n, k = complete.shape
ranks = stats.rankdata(complete, axis=1)
rank_sums = ranks.sum(axis=0)
tie_term = 0.0
for row in complete:
    _, t_counts = np.unique(row, return_counts=True)
    tie_term += np.sum(t_counts ** 3 - t_counts)
results['stat'] = ((12 * np.sum(rank_sums ** 2) - 3 * n * n * k * (k + 1) ** 2)
                   / (n * k * (k + 1) - tie_term / (k - 1)))
results['p'] = float(stats.chi2.sf(results['stat'], k - 1))
results['mean_rank'] = dict(zip(groups, rank_sums / n))
print(results['stat'], results['p'])",
    );
    s.check("P value", "results['p']", num(find(res, "P value"), 0));
    s.check("Friedman statistic", "results['stat']", num(find(res, "Friedman statistic"), 0));
    mean_rank_checks(s, res);
    if !ctx.book().rows("Multiple comparisons").is_empty() {
        s.note(
            "Après le test de Friedman : z = (rang moyen i − rang moyen j) / √(k(k + 1)/(6n)), \
             P bilatérale de la loi normale, puis correction.",
            "After the Friedman test: z = (mean rank i − mean rank j) / √(k(k + 1)/(6n)), \
             two-tailed P value of the normal distribution, then correction.",
        );
    }
    dunn(ctx, s, "se = np.full(len(pairs), math.sqrt(k * (k + 1) / (6 * n)))");
}

/// Adjustment of a single family gathering every comparison of a two-way ANOVA.
fn family_method(test: &str) -> &'static str {
    match test {
        "bonferroni" => "bonferroni",
        "holm_sidak" => "holm_sidak",
        "hochberg" => "hochberg",
        "fisher" => "none",
        "fdr_bky" => "fdr_bky",
        "fdr_bh" => "fdr_bh",
        "fdr_by" => "fdr_by",
        _ => "sidak",
    }
}

/// Exports an ordinary two-way ANOVA (type III sums of squares) to CSV + Python.
pub(crate) fn export_anova2(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    if ctx.s("rm", "none") != "none" {
        return Err(PyExportError::OptionNotCovered(
            "two-way ANOVA with repeated measures (Check in R reproduces it)".into(),
        ));
    }
    let g = variance_analysis::input::grouped(t, &ctx.input.datasets);
    if g.rows.len() < 2 || g.cols.len() < 2 {
        return Err(PyExportError::Data(
            "This analysis needs at least two rows and two data sets.".into(),
        ));
    }
    let rows = unique_names(&g.rows);
    let cols = unique_names(&g.cols);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["Row".to_string(), "Column".to_string(), "Value".to_string()]);
    for (r, row) in g.cells.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            for &v in cell {
                csv.row(&[
                    CsvField::Text(&rows[r]),
                    CsvField::Text(&cols[c]),
                    CsvField::Num(Some(v)),
                ]);
            }
        }
    }
    let interaction = ctx.b("interaction", true);
    let row_name = ctx.s("row_name", "Row Factor");
    let col_name = ctx.s("col_name", "Column Factor");
    let mut s = ctx.script("ANOVA à deux facteurs", "Two-way ANOVA");
    s.section("Les deux facteurs", "The two factors");
    s.note(
        &format!(
            "Une ligne par valeur : Row = niveau du facteur des lignes (« {row_name} »), Column \
             = niveau du facteur des colonnes (« {col_name} »), Value = la valeur."
        ),
        &format!(
            "One line per value: Row = level of the row factor (\"{row_name}\"), Column = level \
             of the column factor (\"{col_name}\"), Value = the value."
        ),
    );
    s.code(&format!(
        "row_levels = {}\ncol_levels = {}\nrow_of = np.array(raw_cols['Row'])\n\
         col_of = np.array(raw_cols['Column'])\ny = col_nums('Value')\nCONF = {}",
        pystr_list(&rows),
        pystr_list(&cols),
        pynum(ctx.conf())
    ));
    noise_rule(&mut s, "y");
    if offset_values(g.cells.iter().flatten().flatten()) {
        center_note(&mut s);
        s.code("y = y - np.mean(y)");
    }
    type3_anova(ctx, &mut s, interaction, row_name, col_name);
    let mt = ctx.book().rows("Multiple comparisons");
    if !mt.is_empty() {
        two_way_comparisons(ctx, &mut s, mt);
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}

/// Emits the type III two-way ANOVA table and its checks.
fn type3_anova(ctx: &Ctx<'_>, s: &mut PyScript, interaction: bool, row_name: &str, col_name: &str) {
    s.section("ANOVA à deux facteurs", "Two-way ANOVA");
    s.note(
        "Sommes des carrés de type III : chaque effet est testé après ajustement pour tous les \
         autres, avec des contrastes de somme nulle. La somme des carrés d'un terme est \
         l'augmentation de la somme des carrés résiduelle quand on retire ses colonnes du \
         modèle complet (moindres carrés de numpy.linalg.lstsq). C'est la méthode de Variance, \
         valable aussi quand les cases n'ont pas toutes le même nombre de valeurs.",
        "Type III sums of squares: each effect is tested after adjusting for all the others, \
         with sum-to-zero contrasts. The sum of squares of a term is the increase of the \
         residual sum of squares when its columns are removed from the full model (least \
         squares of numpy.linalg.lstsq). This is Variance's method, also valid when the cells do \
         not all have the same number of values.",
    );
    if !interaction {
        s.note(
            "Modèle additif (sans interaction), comme choisi dans Variance.",
            "Additive model (without interaction), as chosen in Variance.",
        );
    }
    s.code(&format!(
        r"def sum_contrasts(labels, levels):
    m = np.zeros((len(labels), len(levels) - 1))
    for r, lab in enumerate(labels):
        c = levels.index(lab)
        if c < len(levels) - 1:
            m[r, c] = 1.0
        else:
            m[r, :] = -1.0
    return m

R = sum_contrasts(row_of, row_levels)
C = sum_contrasts(col_of, col_levels)
RC = np.column_stack([R[:, a] * C[:, b] for a in range(R.shape[1]) for b in range(C.shape[1])])
ones = np.ones((len(y), 1))
terms = dict(row=R, col=C)
if {inter}:
    terms['int'] = RC

def design(skip=None):
    return np.hstack([ones] + [m for name, m in terms.items() if name != skip])

def sse(x):
    beta = np.linalg.lstsq(x, y, rcond=None)[0]
    return float(np.sum((y - x @ beta) ** 2))

full = design()
ss_resid = clean(sse(full))
df_resid = len(y) - np.linalg.matrix_rank(full)
ss_total = float(np.sum((y - np.mean(y)) ** 2))
for name, m in terms.items():
    ss = clean(sse(design(skip=name)) - sse(full))
    d = np.linalg.matrix_rank(full) - np.linalg.matrix_rank(design(skip=name))
    results[f'ss.{{name}}'], results[f'df.{{name}}'] = ss, d
    results[f'ms.{{name}}'] = ss / d
    results[f'f.{{name}}'] = results[f'ms.{{name}}'] / (ss_resid / df_resid)
    results[f'dfd.{{name}}'] = df_resid
    results[f'p.{{name}}'] = float(stats.f.sf(results[f'f.{{name}}'], d, df_resid))
    results[f'pct.{{name}}'] = 100 * ss / ss_total
results['ss.resid'], results['df.resid'] = ss_resid, df_resid
results['ms.resid'] = ss_resid / df_resid
results['ss.total'], results['df.total'] = ss_total, len(y) - 1
print(results)",
        inter = if interaction { "True" } else { "False" }
    ));
    let at = ctx.book().rows("ANOVA table");
    let columns = ctx.book().tab("ANOVA table").map(|t| t.columns.clone()).unwrap_or_default();
    let col = |name: &str| columns.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    for (tag, label) in [("int", "Interaction"), ("row", row_name), ("col", col_name)] {
        if !interaction && tag == "int" {
            continue;
        }
        let Some(r) = find(at, label) else { continue };
        let r = Some(r);
        s.check(format!("{label}: SS"), format!("results['ss.{tag}']"), num(r, 0));
        s.check(format!("{label}: DF"), format!("results['df.{tag}']"), num(r, 1));
        s.check(format!("{label}: MS"), format!("results['ms.{tag}']"), num(r, 2));
        s.check(format!("{label}: F"), format!("results['f.{tag}']"), num(r, f_col));
        s.check(format!("{label}: DFd"), format!("results['dfd.{tag}']"), num(r, dfd_col));
        s.check(format!("{label}: P value"), format!("results['p.{tag}']"), num(r, p_col));
        s.check(
            format!("{label}: share of the total variation (%)"),
            format!("results['pct.{tag}']"),
            num(r, pct_col),
        );
    }
    let res = find(at, "Residual");
    s.check("Residual: SS", "results['ss.resid']", num(res, 0));
    s.check("Residual: DF", "results['df.resid']", num(res, 1));
    s.check("Residual: MS", "results['ms.resid']", num(res, 2));
    let tot = find(at, "Total");
    s.check("Total: SS", "results['ss.total']", num(tot, 0));
    s.check("Total: DF", "results['df.total']", num(tot, 1));
}

/// Emits the multiple comparisons of a two-way ANOVA, family by family.
fn two_way_comparisons(ctx: &Ctx<'_>, s: &mut PyScript, mt: &[ResultRow]) {
    let test = ctx.s("mc_test", "sidak");
    let comparisons = ctx.s("comparisons", "within_rows");
    s.section("Comparaisons multiples", "Multiple comparisons");
    s.note(
        "Comme le précise le guide, Variance compare les moyennes brutes des cases (ou des \
         lignes, des colonnes), avec le carré moyen résiduel du modèle et ses ddl.",
        "As the guide says, Variance compares the raw means of the cells (or of the rows, the \
         columns), with the residual mean square of the model and its df.",
    );
    compare_pairs_function(s, test);
    s.code(
        "mse = ss_resid / df_resid\ndf_err = df_resid\nfamilies = {}\n\
         def all_pairs(n):\n\
         \x20   return [(a, b) for a in range(n) for b in range(a + 1, n)]",
    );
    match comparisons {
        "within_cols" => s.code(
            r"for cl in col_levels:
    cells = {rw: y[(row_of == rw) & (col_of == cl)] for rw in row_levels}
    if any(len(v) == 0 for v in cells.values()):
        continue
    families[cl] = compare_pairs(cells, all_pairs(len(cells)), mse, df_err, CONF)",
        ),
        "main_cols" => s.code(
            r"cells = {cl: y[col_of == cl] for cl in col_levels}
families['Main effect'] = compare_pairs(cells, all_pairs(len(cells)), mse, df_err, CONF)",
        ),
        "main_rows" => s.code(
            r"cells = {rw: y[row_of == rw] for rw in row_levels}
families['Main effect'] = compare_pairs(cells, all_pairs(len(cells)), mse, df_err, CONF)",
        ),
        _ => s.code(
            r"for rw in row_levels:
    cells = {cl: y[(row_of == rw) & (col_of == cl)] for cl in col_levels}
    if any(len(v) == 0 for v in cells.values()):
        continue
    families[rw] = compare_pairs(cells, all_pairs(len(cells)), mse, df_err, CONF)",
        ),
    }
    let n_families = mt.iter().filter(|r| r.style == RowStyle::Header).count();
    if ctx.s("family", "per_row") == "all" && n_families > 1 {
        let method = family_method(test);
        s.note(
            "Une seule famille pour toutes les comparaisons : les P non ajustées de toutes les \
             familles sont ajustées ensemble (les intervalles restent ceux de chaque famille).",
            "A single family for every comparison: the unadjusted P values of all the families \
             are adjusted together (the intervals stay those of each family).",
        );
        p_adjust_function(s);
        s.code(&format!(
            "keys = [(f, pair) for f in families for pair in families[f]]\n\
             adjusted = p_adjust([families[f][pair]['p_raw'] for f, pair in keys], {})\n\
             for (f, pair), p in zip(keys, adjusted):\n\
             \x20   families[f][pair]['p_adj'] = p",
            pystr(method)
        ));
    }
    s.code("print(families)");
    // Families in Variance's order; the Python dictionary has the same order.
    let mut index = 0usize;
    let mut i = 0;
    while i < mt.len() {
        if mt[i].style != RowStyle::Header {
            i += 1;
            continue;
        }
        let title = mt[i].label.clone();
        let end = mt[i + 1..]
            .iter()
            .position(|r| r.style == RowStyle::Header)
            .map_or(mt.len(), |p| i + 1 + p);
        let frame = format!("list(families.values())[{index}]");
        index += 1;
        check_pairs(s, &frame, &mt[i + 1..end], &[], test, &format!("{title}: "));
        i = end;
    }
}
