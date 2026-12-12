//! Analysis of covariance: F tests of the groups and of the covariate, parallel lines,
//! adjusted means and their comparisons.

use super::regression::emit_points;
use super::{Ctx, XyColumns, noise_rule, xy_wide_csv};
use crate::Export;
use crate::script::{PyScript, find, interval, num, pynum};

/// Puts the points of every group in one data set and fits the parallel lines.
fn emit_model(s: &mut PyScript) {
    s.section("Le modèle : des droites parallèles", "The model: parallel lines");
    s.note(
        "X est la covariable, g le numéro du groupe. Chaque groupe a sa propre hauteur (une \
         colonne de 0 et de 1 par groupe) et tous ont la même pente (la colonne x). Les valeurs \
         sont centrées sur leur moyenne : mêmes tests, même pente, calcul plus précis.",
        "X is the covariate, g the number of the group. Each group has its own height (one \
         column of 0s and 1s per group) and all of them have the same slope (column x). The \
         values are centered on their mean: same tests, same slope, more accurate computation.",
    );
    s.code(
        r"names = list(point_sets)
k = len(names)
X = np.concatenate([point_sets[m][0] for m in names])
Y = np.concatenate([point_sets[m][1] for m in names])
g = np.repeat(np.arange(k), [len(point_sets[m][0]) for m in names])
x_mean, y_mean = float(np.mean(X)), float(np.mean(Y))
x, y = X - x_mean, Y - y_mean
heights = (g[:, None] == np.arange(k)).astype(float)

def least_squares(columns):
    # Coefficients, fitted values and inverse of M'M, by QR decomposition.
    M = np.column_stack(columns)
    Q, R = np.linalg.qr(M)
    coef = np.linalg.solve(R, Q.T @ y)
    R_inv = np.linalg.inv(R)
    return coef, M @ coef, R_inv @ R_inv.T
",
    );
    noise_rule(s, "Y");
    s.code(
        r"b, fitted, inverse = least_squares([x, heights])
df_res = len(Y) - k - 1
ss_res = clean(np.sum((y - fitted) ** 2))
ms_res = ss_res / df_res
V = inverse * ms_res",
    );
}

/// The F tests of the groups and of the covariate, each adjusted for the other one, and the
/// common slope.
fn emit_tests(ctx: &Ctx<'_>, s: &mut PyScript) {
    s.section(
        "Les groupes et la covariable, chacun ajusté sur l'autre",
        "The groups and the covariate, each adjusted for the other one",
    );
    s.note(
        "La somme des carrés d'un effet est l'écart entre les valeurs ajustées avec et sans lui, \
         l'autre effet restant dans le modèle (type II, égal ici au type III puisque le modèle \
         n'a pas d'interaction). Êta² partiel = SC effet / (SC effet + SC résiduelle).",
        "The sum of squares of an effect is the gap between the values fitted with and without \
         it, the other effect staying in the model (Type II, equal here to Type III since the \
         model has no interaction). Partial eta squared = effect SS / (effect SS + residual \
         SS).",
    );
    s.code(&format!(
        r"def f_test(ss, df1, ss_error, df2):
    with np.errstate(divide='ignore', invalid='ignore'):
        f = float(np.float64(ss / df1) / np.float64(ss_error / df2))
    return f, float(stats.f.sf(f, df1, df2))

def effect(ss, df):
    f, p = f_test(ss, df, ss_res, df_res)
    total = ss + ss_res
    return dict(ss=ss, df=df, ms=ss / df, f=f, p=p, eta2=ss / total if total > 0 else float('nan'))

without_groups = least_squares([x, np.ones(len(x))])[1]
without_covariate = least_squares([heights])[1]
groups = effect(clean(np.sum((fitted - without_groups) ** 2)), k - 1)
covariate = effect(clean(np.sum((fitted - without_covariate) ** 2)), 1)
print('groups', groups)
print('covariate', covariate)
if covariate['ss'] == 0:
    b[0] = 0.0
slope, se_slope = float(b[0]), math.sqrt(V[0, 0])
t_crit = stats.t.ppf(0.5 + {conf} / 2, df_res)
ss_total = clean(np.sum((Y - np.mean(Y)) ** 2))
r_squared = 1 - ss_res / ss_total if ss_total > 0 else float('nan')",
        conf = pynum(ctx.conf())
    ));
    check_tests(ctx, s);
}

/// Records the checks of the F tests, of the slope and of the ANOVA table.
fn check_tests(ctx: &Ctx<'_>, s: &mut PyScript) {
    let book = ctx.book();
    let table = book.rows("ANCOVA table");
    for (header, var, name) in [
        ("Groups, adjusted for the covariate", "groups", "Groups"),
        ("Covariate", "covariate", "Covariate"),
    ] {
        let rows = book.section("ANCOVA results", header);
        let at = |c: &str| format!("{var}['{c}']");
        s.check(format!("{name}: F"), at("f"), num(find(rows, "F"), 0));
        s.check(format!("{name}: DFn"), at("df"), num(find(rows, "DFn"), 0));
        s.check(format!("{name}: DFd"), "df_res", num(find(rows, "DFd"), 0));
        s.check(format!("{name}: P value"), at("p"), num(find(rows, "P value"), 0));
        s.check(
            format!("{name}: partial eta squared"),
            at("eta2"),
            num(find(rows, "Partial eta squared"), 0),
        );
        s.check(format!("{name}: SS"), at("ss"), num(find(table, name), 0));
        s.check(format!("{name}: MS"), at("ms"), num(find(table, name), 2));
    }
    s.check("Residual: SS", "ss_res", num(find(table, "Residual"), 0));
    s.check("Residual: MS", "ms_res", num(find(table, "Residual"), 2));
    s.check("Total: SS", "ss_total", num(find(table, "Total"), 0));
    let cov = book.section("ANCOVA results", "Covariate");
    let cl = ctx.ci_label();
    s.check("Common slope", "slope", num(find(cov, "Common slope"), 0));
    s.check("SE of the slope", "se_slope", num(find(cov, "Standard error of the slope"), 0));
    let (lo, hi) = interval(find(cov, &format!("{cl} of the slope")), 0);
    s.check(format!("{cl} of the slope, lower limit"), "slope - t_crit * se_slope", lo);
    s.check(format!("{cl} of the slope, upper limit"), "slope + t_crit * se_slope", hi);
    let gof = book.section("ANCOVA results", "Goodness of Fit");
    s.check("R squared", "r_squared", num(find(gof, "R squared"), 0));
    s.check("SD of the residuals", "math.sqrt(ms_res)", num(find(gof, "SD of the residuals"), 0));
    let data = book.section("ANCOVA results", "Data summary");
    s.check("Number of points", "len(Y)", num(find(data, "Number of points"), 0));
}

/// The test of the assumption of parallel lines, when Variance could compute it.
fn emit_slopes(ctx: &Ctx<'_>, s: &mut PyScript) {
    let rows = ctx.book().section("ANCOVA results", "Parallel lines (equal slopes)");
    if find(rows, "F").is_none() {
        return;
    }
    s.section("Les droites sont-elles parallèles ?", "Are the lines parallel?");
    s.note(
        "Une pente par groupe contre une pente commune. Si le test est significatif, l'écart \
         entre les groupes dépend de la covariable et les moyennes ajustées ne suffisent pas à \
         le décrire. Un groupe dont la covariable est constante n'a pas de pente et ne compte \
         pas.",
        "One slope per group against a common slope. If the test is significant, the gap \
         between the groups depends on the covariate and the adjusted means are not enough to \
         describe it. A group whose covariate is constant has no slope and does not count.",
    );
    s.code(
        r"sloped = [i for i in range(k) if np.ptp(X[g == i]) > 0]
own = [np.where(g == i, x - np.mean(x[g == i]), 0.0) for i in sloped]
separate = least_squares([heights] + own)[1]
slopes_df1, slopes_df2 = len(sloped) - 1, len(Y) - k - len(sloped)
slopes_f, slopes_p = f_test(clean(np.sum((separate - fitted) ** 2)), slopes_df1,
                            clean(np.sum((y - separate) ** 2)), slopes_df2)
print('slopes: F =', slopes_f, ' P =', slopes_p)",
    );
    for (label, expr, row) in [
        ("Slopes: F", "slopes_f", "F"),
        ("Slopes: DFn", "slopes_df1", "DFn"),
        ("Slopes: DFd", "slopes_df2", "DFd"),
        ("Slopes: P value", "slopes_p", "P value"),
    ] {
        s.check(label, expr, num(find(rows, row), 0));
    }
}

/// The adjusted means, their standard errors and their intervals.
fn emit_means(ctx: &Ctx<'_>, s: &mut PyScript, sets: &[&XyColumns]) {
    s.section("Moyennes ajustées", "Adjusted means");
    s.note(
        "La moyenne ajustée d'un groupe est la hauteur de sa droite à une même valeur `at` de la \
         covariable. Chaque ligne de L contient les coefficients du modèle pour un groupe : \
         moyenne = L·b, variance = L·V·L'.",
        "The adjusted mean of a group is the height of its line at the same value `at` of the \
         covariate. Each row of L holds the coefficients of the model for a group: mean = L·b, \
         variance = L·V·L'.",
    );
    let at = if ctx.s("at", "mean") == "custom" {
        pynum(ctx.f("at_value", 0.0))
    } else {
        "x_mean".to_string()
    };
    s.code(&format!(
        r"at = {at}
L = np.column_stack([np.full(k, at - x_mean), np.eye(k)])
adj = y_mean + L @ b
adj_se = np.sqrt(np.sum((L @ V) * L, axis=1))

def own_slope(i):
    dx = X[g == i] - np.mean(X[g == i])
    dy = Y[g == i] - np.mean(Y[g == i])
    return float(np.sum(dx * dy) / np.sum(dx * dx)) if np.ptp(X[g == i]) > 0 else float('nan')

adjusted = [dict(n=int(np.sum(g == i)), mean_x=np.mean(X[g == i]), mean_y=np.mean(Y[g == i]),
                 mean=adj[i], se=adj_se[i], slope=own_slope(i),
                 lo=adj[i] - t_crit * adj_se[i], hi=adj[i] + t_crit * adj_se[i])
            for i in range(k)]
for name, row in zip(names, adjusted):
    print(name, row)"
    ));
    let rows = ctx.book().rows("Adjusted means");
    // The rows follow the order of the groups: two data sets may share a title.
    for (i, (set, r)) in sets.iter().zip(rows).enumerate() {
        let at = |c: &str| format!("adjusted[{i}]['{c}']");
        let lab = |q: &str| format!("{q} ({})", set.title);
        for (label, col, index) in [
            ("Number of points", "n", 0),
            ("Mean of X", "mean_x", 1),
            ("Mean of Y", "mean_y", 2),
            ("Adjusted mean", "mean", 3),
            ("SE of the adjusted mean", "se", 4),
            ("Slope of the group alone", "slope", 6),
        ] {
            s.check(lab(label), at(col), num(Some(r), index));
        }
        let (lo, hi) = interval(Some(r), 5);
        s.check(lab("CI of the adjusted mean, lower limit"), at("lo"), lo);
        s.check(lab("CI of the adjusted mean, upper limit"), at("hi"), hi);
    }
}

/// The comparisons of the adjusted means; `control` is the position of the control group.
fn emit_comparisons(ctx: &Ctx<'_>, s: &mut PyScript, control: usize) {
    let which = ctx.s("comparisons", "all");
    if which == "none" {
        return;
    }
    let against_control = which == "control";
    let asked = ctx.s("mc_test", "tukey");
    let test = if against_control && asked == "tukey" { "sidak" } else { asked };
    s.section("Comparaisons multiples", "Multiple comparisons");
    s.note(
        "La différence entre deux moyennes ajustées ne dépend pas de la valeur de la covariable, \
         les droites étant parallèles. Son erreur standard tient compte de l'écart entre les \
         moyennes de X des deux groupes.",
        "The difference between two adjusted means does not depend on the value of the \
         covariate, the lines being parallel. Its standard error takes into account the gap \
         between the means of X of the two groups.",
    );
    if against_control {
        if asked == "tukey" {
            s.note(
                "Le test de Tukey vaut pour toutes les paires : contre un témoin, Variance \
                 utilise celui de Šídák.",
                "Tukey's test is meant for all the pairs: against a control, Variance uses \
                 Šídák's.",
            );
        }
        s.code(&format!(
            "control = {control}\npairs = [(control, j) for j in range(k) if j != control]"
        ));
    } else {
        s.code("pairs = [(i, j) for i in range(k) for j in range(i + 1, k)]");
    }
    super::mc::compare_contrasts_function(s, test);
    s.note(
        "Une différence dont la somme des carrés d² / (L·(M'M)⁻¹·L') est au niveau du bruit \
         d'arrondi vaut 0, selon la même règle que plus haut.",
        "A difference whose sum of squares d² / (L·(M'M)⁻¹·L') is at the level of the rounding \
         noise is 0, by the same rule as above.",
    );
    s.code(&format!(
        r"D = np.array([L[i] - L[j] for i, j in pairs])
unscaled = np.sum((D @ inverse) * D, axis=1)
differences = np.array([d if clean(d * d / u) > 0 else 0.0 for d, u in zip(D @ b, unscaled)])
mc = compare_contrasts(names, pairs, differences, np.sqrt(ms_res * unscaled), df_res, {conf})
for pair, row in mc.items():
    print(pair, row)",
        conf = pynum(ctx.conf())
    ));
    super::mc::check_pairs(
        s,
        "mc",
        ctx.book().rows("Multiple comparisons"),
        ctx.book().rows("Multiple comparisons (details)"),
        test,
        "",
    );
}

/// Exports an analysis of covariance results sheet to CSV + Python.
pub(crate) fn export_ancova(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let means = ctx.s("replicates", "each") == "mean";
    let used: Vec<usize> = variance_analysis::input::xy_sets(t, &ctx.input.datasets, means)
        .iter()
        .filter(|s| !s.x.is_empty())
        .map(|s| s.dataset)
        .collect();
    let (data, sets) = xy_wide_csv(t, &ctx.input.datasets, ctx.opts.decimal_comma, false, false);
    let groups: Vec<&XyColumns> = ctx
        .input
        .datasets
        .iter()
        .zip(&sets)
        .filter(|(d, _)| used.contains(d))
        .map(|(_, set)| set)
        .collect();
    let first = used.first().copied().unwrap_or(0);
    let chosen = variance_analysis::input::dataset_param(ctx.input, "control", first);
    let control = used.iter().position(|&d| d == chosen).unwrap_or(0);

    let mut s = ctx.script("Analyse de covariance (ANCOVA)", "Analysis of covariance (ANCOVA)");
    emit_points(&mut s, &sets, means, 1);
    emit_model(&mut s);
    emit_tests(ctx, &mut s);
    emit_slopes(ctx, &mut s);
    emit_means(ctx, &mut s, &groups);
    emit_comparisons(ctx, &mut s, control);
    Export { script: s.finish(), data }
}
