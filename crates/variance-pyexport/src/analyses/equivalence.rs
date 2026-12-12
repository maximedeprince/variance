//! Equivalence and non-inferiority tests: one-sided t tests against margins, on the difference
//! of the means or on the ratio of the geometric means.

use super::{
    Ctx, close_values, column_values, log10_rel_function, need_raw_values, row_values, trim_rows,
    wide_columns_csv,
};
use crate::script::{PyScript, fill, find, interval, num, pynum, pystr, pystr_list, unique_names};
use crate::{Export, PyExportError};

/// The loop over the groups. `@prepare@` gives `diff`, `se` and `df` on the scale of the test.
const LOOP_PY: &str = r"for j, name in enumerate(groups):
    @prepare@
    if not se > 0:
        continue
    @kept@
    half = stats.t.ppf(1 - alpha, df) * se
    results[f'effect_{j}'] = @shown@(diff)
    results[f'se_{j}'] = se
    results[f'df_{j}'] = df
    results[f'ci_lo_{j}'] = @shown@(diff - half)
    results[f'ci_hi_{j}'] = @shown@(diff + half)
    results[f't_{j}'] = diff / se
    results[f'p_{j}'] = 2 * stats.t.sf(abs(diff / se), df)
    p_margins = []
    if lower is not None:
        results[f't_lower_{j}'] = (diff - lower) / se
        results[f'p_lower_{j}'] = stats.t.sf((diff - lower) / se, df)
        p_margins.append(results[f'p_lower_{j}'])
    if upper is not None:
        results[f't_upper_{j}'] = (diff - upper) / se
        results[f'p_upper_{j}'] = stats.t.cdf((diff - upper) / se, df)
        p_margins.append(results[f'p_upper_{j}'])
    results[f'p_test_{j}'] = max(p_margins)
    print(name, results[f'effect_{j}'], results[f'ci_lo_{j}'], results[f'ci_hi_{j}'],
          'P =', results[f'p_test_{j}'])";

/// Exports an equivalence results sheet to CSV and Python.
pub(crate) fn export_equivalence(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.table();
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let design = ctx.s("design", "unpaired");
    let one_sample = design == "one_sample";
    if gs.len() < if one_sample { 1 } else { 2 } {
        return Err(PyExportError::Data("This analysis needs data sets with values.".into()));
    }
    let chosen = variance_analysis::input::dataset_param(ctx.input, "reference", 0);
    let reference = (!one_sample).then(|| gs.iter().position(|g| g.dataset == chosen).unwrap_or(0));
    let titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&titles);
    let mut cols: Vec<Vec<Option<f64>>> = gs
        .iter()
        .map(|g| {
            if design == "paired" { row_values(t, g.dataset) } else { column_values(t, g.dataset) }
        })
        .collect();
    trim_rows(&mut cols);
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let tested: Vec<usize> = (0..gs.len()).filter(|i| Some(*i) != reference).collect();
    let ratio = ctx.s("scale", "difference") == "ratio";
    let mu = ctx.f("mu", 0.0);
    let (fr, en) = if ctx.s("goal", "equivalence") == "equivalence" {
        ("Test d'équivalence (TOST)", "Equivalence test (TOST)")
    } else {
        ("Test de non-infériorité", "Non-inferiority test")
    };
    let mut s = ctx.script(fr, en);
    emit_margins(ctx, &mut s, ratio);
    let tested_names: Vec<String> = tested.iter().map(|&i| names[i].clone()).collect();
    let which = match reference {
        Some(i) => format!("reference = {}", pystr(&names[i])),
        None => format!("mu = {}", pynum(mu)),
    };
    s.code(&format!("groups = {}\n{which}", pystr_list(&tested_names)));
    let values: Vec<f64> =
        cols.iter().flatten().flatten().copied().chain(one_sample.then_some(mu)).collect();
    emit_loop(ctx, &mut s, design, ratio, ratio && close_values(&values));
    checks(ctx, &mut s, &titles, &tested, ratio);
    Ok(Export { script: s.finish(), data })
}

/// Emits the margins and the level of the tests.
fn emit_margins(ctx: &Ctx<'_>, s: &mut PyScript, ratio: bool) {
    s.section("Marges et seuil", "Margins and level");
    let goal = ctx.s("goal", "equivalence");
    let (lo, hi) = if ratio {
        (ctx.f("ratio_lower", 0.8), ctx.f("ratio_upper", 1.25))
    } else {
        (ctx.f("lower", 0.0), ctx.f("upper", 0.0))
    };
    let margin = |v: f64, used: bool| match (used, ratio) {
        (false, _) => "None".to_string(),
        (true, true) => format!("math.log10({})", pynum(v)),
        (true, false) => pynum(v),
    };
    s.note(
        "Deux tests t unilatéraux (Schuirmann, 1987) : l'effet doit être au-dessus de la marge \
         basse et au-dessous de la marge haute. La P du test est la plus grande des deux ; pour \
         une non-infériorité, une seule marge compte (l'autre vaut None). Au seuil alpha, la \
         décision est la même que celle de l'intervalle à 100(1 − 2 alpha) %.",
        "Two one-sided t tests (Schuirmann, 1987): the effect must be above the lower margin and \
         below the upper one. The P value of the test is the larger of the two; for \
         non-inferiority, only one margin counts (the other is None). At the level alpha, the \
         decision is that of the 100(1 − 2 alpha)% interval.",
    );
    if ratio {
        s.note(
            "Le rapport des moyennes géométriques se teste sur les logarithmes : les marges \
             aussi sont en logarithmes, et 10**x redonne des rapports.",
            "The ratio of the geometric means is tested on the logarithms: the margins are in \
             logarithms too, and 10**x gives ratios back.",
        );
    }
    s.code(&format!(
        "lower = {}\nupper = {}\nalpha = {}\n\n\ndef ratio_of(x):\n    return 10 ** x",
        margin(lo, goal != "lower"),
        margin(hi, goal != "higher"),
        pynum(ctx.f("alpha", 0.05))
    ));
}

/// Emits the loop of the t tests over the groups.
fn emit_loop(ctx: &Ctx<'_>, s: &mut PyScript, design: &str, ratio: bool, relative: bool) {
    s.section("Chaque groupe contre la référence", "Each group against the reference");
    if relative {
        log10_rel_function(s);
    }
    let log = |x: &str, common: &str| match (ratio, relative) {
        (false, _) => format!("{x} - {common}"),
        (true, true) => format!("log10_rel({x}, {common})"),
        (true, false) => format!("np.log10({x} / {common})"),
    };
    let mean = |x: &str| {
        if ratio { format!("10 ** np.mean(np.log10({x}))") } else { format!("np.mean({x})") }
    };
    s.note(
        "Les valeurs sont prises relativement à une valeur commune (la référence, ou sa première \
         valeur), ce qui ne change ni la différence ni le rapport.",
        "The values are taken relatively to a common value (the reference, or its first value), \
         which changes neither the difference nor the ratio.",
    );
    // Variance refuses a ratio when a value is not positive.
    let positive = if !ratio {
        ""
    } else if design == "one_sample" {
        " or mu <= 0 or np.any(x <= 0)"
    } else {
        " or np.any(x <= 0) or np.any(y <= 0)"
    };
    let means = format!(
        "results[f'mean_{{j}}'] = {}\n    results[f'ref_mean_{{j}}'] = {}",
        mean("x"),
        mean("y")
    );
    let (prepare, kept) = match design {
        "one_sample" => (
            format!(
                "x = col_nums(name)\n    x = x[np.isfinite(x)]\n    \
                 if len(x) < 2{positive}:\n        continue\n    g = {}\n    \
                 diff, df = np.mean(g), len(g) - 1\n    \
                 se = np.std(g, ddof=1) / math.sqrt(len(g))",
                log("x", "mu")
            ),
            format!("results[f'n_{{j}}'] = len(x)\n    results[f'mean_{{j}}'] = {}", mean("x")),
        ),
        "paired" => (
            format!(
                "x, y = col_nums(name), col_nums(reference)\n    keep = np.isfinite(x) & \
                 np.isfinite(y)  # complete pairs\n    x, y = x[keep], y[keep]\n    \
                 if len(x) < 2{positive}:\n        continue\n    \
                 d = {} - ({})\n    diff, df = np.mean(d), len(d) - 1\n    \
                 se = np.std(d, ddof=1) / math.sqrt(len(d))",
                log("x", "y[0]"),
                log("y", "y[0]")
            ),
            format!("results[f'n_{{j}}'] = len(x)\n    {means}"),
        ),
        _ => {
            let se = if ctx.s("variances", "welch") == "equal" {
                "df = len(g) + len(r) - 2\n    \
                 pooled = ((len(g) - 1) * np.var(g, ddof=1) + (len(r) - 1) * np.var(r, ddof=1)) / df\n    \
                 se = math.sqrt(pooled * (1 / len(g) + 1 / len(r)))"
            } else {
                "vg, vr = np.var(g, ddof=1) / len(g), np.var(r, ddof=1) / len(r)\n    \
                 se = math.sqrt(vg + vr)\n    if not se > 0:\n        continue\n    \
                 df = (vg + vr) ** 2 / (vg ** 2 / (len(g) - 1) + vr ** 2 / (len(r) - 1))"
            };
            (
                format!(
                    "x, y = col_nums(name), col_nums(reference)\n    \
                     x, y = x[np.isfinite(x)], y[np.isfinite(y)]\n    \
                     if len(x) < 2 or len(y) < 2{positive}:\n        continue\n    \
                     g, r = {}, {}\n    diff = np.mean(g) - np.mean(r)\n    {se}",
                    log("x", "y[0]"),
                    log("y", "y[0]")
                ),
                format!(
                    "results[f'n_{{j}}'], results[f'ref_n_{{j}}'] = len(x), len(y)\n    {means}"
                ),
            )
        }
    };
    let shown = if ratio { "ratio_of" } else { "float" };
    s.code(&fill(LOOP_PY, &[("prepare", &prepare), ("kept", &kept), ("shown", shown)]));
}

/// Appends the comparison with the values shown by Variance.
fn checks(ctx: &Ctx<'_>, s: &mut PyScript, titles: &[String], tested: &[usize], ratio: bool) {
    const TAB: &str = "Equivalence results";
    let rows = ctx.book().rows(TAB);
    let kind = if ratio { "Geometric mean" } else { "Mean" };
    let usual = ctx.book().section(TAB, "Usual test of a difference (two-tailed t test)");
    let level = variance_analysis::build::ci_label(1.0 - 2.0 * ctx.f("alpha", 0.05));
    let goal = ctx.s("goal", "equivalence");
    for (j, &i) in tested.iter().enumerate() {
        let title = &titles[i];
        let mut check = |label: &str, key: &str, row: &str| {
            if find(rows, row).is_some() {
                s.check(
                    format!("{label} ({title})"),
                    format!("results['{key}_{j}']"),
                    num(find(rows, row), j),
                );
            }
        };
        check("Mean of the group", "mean", &format!("{kind} of the group"));
        check("Mean of the reference", "ref_mean", &format!("{kind} of the reference"));
        check("Number of values", "n", "Number of values of the group");
        check("Number of values of the reference", "ref_n", "Number of values of the reference");
        check("Number of pairs", "n", "Number of pairs");
        check("Difference", "effect", "Difference (group - reference)");
        check("Ratio", "effect", "Ratio (group / reference)");
        check("Standard error", "se", "Standard error of the difference");
        check("df", "df", "df");
        check("t against the lower margin", "t_lower", "t against the lower margin");
        check("P against the lower margin", "p_lower", "P value against the lower margin");
        check("t against the upper margin", "t_upper", "t against the upper margin");
        check("P against the upper margin", "p_upper", "P value against the upper margin");
        check("P value of the test", "p_test", "P value of the test (larger of the two)");
        let t_margin = if goal == "higher" { "t_lower" } else { "t_upper" };
        check("t against the margin", t_margin, "t against the margin");
        check("P value of the test", "p_test", "P value of the test");
        let (lo, hi) = interval(find(rows, &level), j);
        s.check(format!("{level}, lower limit ({title})"), format!("results['ci_lo_{j}']"), lo);
        s.check(format!("{level}, upper limit ({title})"), format!("results['ci_hi_{j}']"), hi);
        s.check(format!("t ({title})"), format!("results['t_{j}']"), num(find(usual, "t"), j));
        s.check(
            format!("P value of a difference ({title})"),
            format!("results['p_{j}']"),
            num(find(usual, "P value"), j),
        );
    }
}
