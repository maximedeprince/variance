//! Three-way ANOVA: ordinary Type III sums of squares (sum-to-zero contrasts) and matched
//! REML random-intercept mixed-effects model, plus cell means and multiple comparisons.

use super::mc::{check_pairs, compare_pairs_function, has_ci};
use super::{Ctx, need_raw_values, noise_rule, p_adjust_function};
use crate::script::{
    Csv, CsvField, PyScript, find, find_prefix, num, pybool, pynum, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{ResultRow, RowStyle};

/// Parsed three-way design geometry and long-format observations.
struct Design3 {
    nr: usize,
    bl: usize,
    cl: usize,
    nd: usize,
    row_names: Vec<String>,
    col_names: Vec<String>,
    csv: String,
}

/// Extracts three-way design metadata and builds the long-format CSV.
fn build_design(ctx: &Ctx<'_>) -> Result<Design3, PyExportError> {
    let t = ctx.table();
    let bl = ctx.f("b_levels", 2.0).round().max(1.0) as usize;
    let nd = ctx.input.datasets.len();
    if nd < 2 * bl || !nd.is_multiple_of(bl) {
        return Err(PyExportError::Data(format!(
            "Three-way ANOVA needs a multiple of {bl} data sets."
        )));
    }
    let cl = nd / bl;
    let active_rows: Vec<usize> = (0..t.n_rows)
        .filter(|&r| {
            ctx.input.datasets.iter().any(|&d| {
                t.datasets[d]
                    .subcolumns
                    .iter()
                    .any(|sc| sc.get(r).and_then(variance_core::Cell::num).is_some())
            })
        })
        .collect();
    if active_rows.len() < 2 {
        return Err(PyExportError::Data(
            "Three-way ANOVA needs at least two rows (levels of factor A).".into(),
        ));
    }
    let raw_rows: Vec<String> = active_rows
        .iter()
        .map(|&r| {
            let s = t.row_titles.get(r).map_or("", String::as_str).trim();
            if s.is_empty() { format!("Row {}", r + 1) } else { s.to_string() }
        })
        .collect();
    let raw_cols: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let row_names = unique_names(&raw_rows);
    let col_names = unique_names(&raw_cols);
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&["A".into(), "B".into(), "C".into(), "Replicate".into(), "Value".into()]);
    for (ri, &r) in active_rows.iter().enumerate() {
        for (j, &d) in ctx.input.datasets.iter().enumerate() {
            let b_lvl = (j % bl) + 1;
            let c_lvl = (j / bl) + 1;
            for (k, sc) in t.datasets[d].subcolumns.iter().enumerate() {
                let Some(v) = sc.get(r).and_then(variance_core::Cell::num) else { continue };
                csv.row(&[
                    CsvField::Num(Some((ri + 1) as f64)),
                    CsvField::Num(Some(b_lvl as f64)),
                    CsvField::Num(Some(c_lvl as f64)),
                    CsvField::Num(Some((k + 1) as f64)),
                    CsvField::Num(Some(v)),
                ]);
            }
        }
    }
    Ok(Design3 { nr: active_rows.len(), bl, cl, nd, row_names, col_names, csv: csv.finish() })
}

/// Sum-to-zero (`contr.sum`) design matrix builder for 3 factors (with or without interactions).
const DESIGN3_PY: &str = r"A_col = col_nums('A').astype(int)
B_col = col_nums('B').astype(int)
C_col = col_nums('C').astype(int)
R_col = col_nums('Replicate').astype(int)
val_col = col_nums('Value')
y_s = val_col - val_col[0]

def sum_encode(levels, k):
    # contr.sum: levels 1..k-1 have 1 in their column, level k has -1 in every column.
    M = np.zeros((len(levels), k - 1), dtype=float)
    for col in range(k - 1):
        M[levels == (col + 1), col] = 1.0
        M[levels == k, col] = -1.0
    return M

def kron_cols(M1, M2):
    return np.column_stack([M1[:, i] * M2[:, j] for j in range(M2.shape[1]) for i in range(M1.shape[1])])

def build_design3(a_v, b_v, c_v, with_inter):
    mA, mB, mC = sum_encode(a_v, NR), sum_encode(b_v, BL), sum_encode(c_v, CL)
    blocks = [('int', np.ones((len(a_v), 1), dtype=float)), ('a', mA), ('b', mB), ('c', mC)]
    if with_inter:
        mAB = kron_cols(mA, mB)
        blocks += [('ab', mAB), ('ac', kron_cols(mA, mC)), ('bc', kron_cols(mB, mC)),
                   ('abc', kron_cols(mAB, mC))]
    X = np.hstack([b[1] for b in blocks])
    asg = []
    tags = []
    for tag, mat in blocks:
        if tag != 'int':
            tags.append(tag)
        asg.extend([tag] * mat.shape[1])
    return X, np.array(asg), tags";

/// Ordinary Type III three-way ANOVA via drop-term least squares.
const ORDINARY3_PY: &str = r"yc = y_s - float(np.mean(y_s))
X, asg, tags = build_design3(A_col, B_col, C_col, INTERACTION)
N = len(yc)
b_full, _, rank_full, _ = np.linalg.lstsq(X, yc, rcond=1e-10)
df_res = N - int(rank_full)
ss_tot = float(np.sum((yc - float(np.mean(yc))) ** 2))
rss_full = clean(float(np.sum((yc - X @ b_full) ** 2)))
ms_res = rss_full / df_res if df_res > 0 else float('nan')
for tag in tags:
    X0 = X[:, asg != tag]
    b0, _, rank0, _ = np.linalg.lstsq(X0, yc, rcond=1e-10)
    rss0 = clean(float(np.sum((yc - X0 @ b0) ** 2)))
    ss = max(0.0, rss0 - rss_full)
    df = int(rank_full) - int(rank0)
    fv = (ss / df) / ms_res if (df > 0 and df_res > 0) else float('nan')
    results[f'ss.{tag}'] = ss
    results[f'df.{tag}'] = float(df)
    results[f'ms.{tag}'] = ss / df if df > 0 else float('nan')
    if df_res > 0:
        results[f'f.{tag}'] = fv
        results[f'dfd.{tag}'] = float(df_res)
    results[f'p.{tag}'] = float(stats.f.sf(fv, df, df_res)) if (df > 0 and df_res > 0) else float('nan')
    results[f'pct.{tag}'] = 100.0 * ss / ss_tot if ss_tot > 0.0 else float('nan')
results['ss.resid'] = rss_full
results['df.resid'] = float(df_res)
results['ms.resid'] = ms_res
results['ss.total'] = ss_tot
results['df.total'] = float(N - 1)
mse = ms_res
df_err = df_res";

/// Matched REML three-way ANOVA using exact profiled Woodbury likelihood for `(1 | subj)`.
const MIXED3_PY: &str = r"from scipy import optimize

X, asg, tags = build_design3(A_col, B_col, C_col, INTERACTION)
N, p = X.shape
subj_keys = [('*' if RM_A else int(A_col[i]), '*' if RM_B else int(B_col[i]),
              '*' if RM_C else int(C_col[i]), int(R_col[i])) for i in range(N)]
subjs = list(dict.fromkeys(subj_keys))
nsub = len(subjs)
s_idx = np.array([subjs.index(k) for k in subj_keys], dtype=int)
n_i = np.bincount(s_idx, minlength=nsub).astype(float)
SX = np.zeros((nsub, p), dtype=float)
np.add.at(SX, s_idx, X)
SY = np.bincount(s_idx, weights=y_s, minlength=nsub)
dof = N - p

def reml3(lam):
    c = lam / (1.0 + lam * n_i)
    W = X.T @ X - (SX.T * c) @ SX
    u = X.T @ y_s - (SX.T * c) @ SY
    beta = np.linalg.solve(W, u)
    e = y_s - X @ beta
    se = np.bincount(s_idx, weights=e, minlength=nsub)
    r = float(e @ e - np.sum(c * (se ** 2)))
    s2 = max(r / dof, 1e-300)
    sign, logdet = np.linalg.slogdet(W)
    if sign <= 0:
        raise np.linalg.LinAlgError('non-positive W')
    ll = -0.5 * (dof * math.log(2.0 * math.pi * s2) + float(np.sum(np.log1p(lam * n_i))) + float(logdet) + dof)
    return ll, beta, W, r

def profile3(theta):
    try:
        return reml3(math.exp(theta))[0]
    except (np.linalg.LinAlgError, OverflowError, ValueError):
        return -math.inf

best, theta = -12.0, -12.0
while theta <= 8.0 + 1e-9:
    if profile3(theta) > profile3(best):
        best = theta
    theta += 0.5
while best >= theta - 0.5 - 1e-9 and theta <= 60.0:
    if profile3(theta) > profile3(best):
        best = theta
    theta += 0.5
opt = optimize.minimize_scalar(lambda t: -profile3(t), bounds=(best - 0.5, best + 0.5),
                               method='bounded', options={'xatol': 1e-10})
ll0 = reml3(0.0)[0]
ll_opt = profile3(opt.x)
lam = 0.0 if ll0 >= ll_opt - 1e-12 * abs(ll_opt) else math.exp(opt.x)
ll_fit, b_fix, W_fit, r_fit = reml3(lam)
s2 = r_fit / dof
s2s = lam * s2
V_fix = s2 * np.linalg.inv(W_fit)
rm_map = {'a': RM_A, 'b': RM_B, 'c': RM_C}
within = {tag: any(rm_map[ch] for ch in tag) for tag in tags}
width = {tag: int(np.sum(asg == tag)) for tag in tags}
within_df = N - nsub - sum(width[t] for t in tags if within[t])
between_df = nsub - 1 - sum(width[t] for t in tags if not within[t])
for tag in tags:
    df2 = within_df if within[tag] else between_df
    idx = np.flatnonzero(asg == tag)
    bb = b_fix[idx]
    VV = V_fix[np.ix_(idx, idx)]
    fv = float(bb @ np.linalg.solve(VV, bb)) / len(idx)
    results[f'df.{tag}'] = float(len(idx))
    results[f'f.{tag}'] = fv
    results[f'dfd.{tag}'] = float(df2)
    results[f'p.{tag}'] = float(stats.f.sf(fv, len(idx), df2))
results['sd_subject'] = math.sqrt(max(0.0, s2s))
results['sd_resid'] = math.sqrt(max(0.0, s2))
results['lrt_chi2'] = max(0.0, 2.0 * (ll_fit - ll0))
results['lrt_p'] = float(0.5 * stats.chi2.sf(results['lrt_chi2'], 1))";

/// Checks residual/total rows (ordinary) or variance components + matching LRT (mixed).
fn check_anova_tail(ctx: &Ctx<'_>, s: &mut PyScript, at: &[ResultRow], mixed: bool) {
    let tol = 1e-4;
    if mixed {
        if let Some(r) = find_prefix(at, "SD of ")
            && r.label != "SD of the residual"
        {
            let sd_res = num(find(at, "SD of the residual"), 0).unwrap_or(0.0);
            s.check_tol(
                "SD of subjects",
                "results['sd_subject']",
                num(Some(r), 0),
                tol,
                1e-4 * sd_res.abs(),
            );
        }
        s.check_tol(
            "SD of the residual",
            "results['sd_resid']",
            num(find(at, "SD of the residual"), 0),
            tol,
            1e-6,
        );
        let m = ctx.book().section("ANOVA table", "Effectiveness of the matching");
        if !m.is_empty() {
            s.check_tol(
                "Matching LRT chi-square",
                "results['lrt_chi2']",
                num(find(m, "Chi-square (likelihood ratio)"), 0),
                tol,
                1e-5,
            );
            s.check_tol(
                "Matching LRT P value",
                "results['lrt_p']",
                num(find(m, "P value"), 0),
                tol,
                1e-5,
            );
        }
    } else {
        let res = find(at, "Residual");
        s.check("Residual: SS", "results['ss.resid']", num(res, 0));
        s.check("Residual: DF", "results['df.resid']", num(res, 1));
        s.check("Residual: MS", "results['ms.resid']", num(res, 2));
        let tot = find(at, "Total");
        s.check("Total: SS", "results['ss.total']", num(tot, 0));
        s.check("Total: DF", "results['df.total']", num(tot, 1));
    }
}

/// Checks every term, residual/total or random-effect SD, and LRT row in `ANOVA table`.
fn check_anova_table(ctx: &Ctx<'_>, s: &mut PyScript, fnames: &[&str; 3], mixed: bool) {
    let book = ctx.book();
    let at = book.rows("ANOVA table");
    let cols = book.columns("ANOVA table");
    let col = |name: &str| cols.iter().position(|c| c == name).unwrap_or(usize::MAX);
    let (f_col, dfd_col) = (col("F"), col("DFd"));
    let (p_col, pct_col) = (col("P value"), col("Share of the total variation (%)"));
    let tol = 1e-4;
    for r in at.iter().filter(|r| r.style == RowStyle::Normal) {
        let tag: Option<String> = r
            .label
            .split(" × ")
            .map(|part| fnames.iter().position(|&n| n == part).map(|i| ['a', 'b', 'c'][i]))
            .collect();
        let Some(tag) = tag else { continue };
        if !mixed {
            s.check(format!("{}: SS", r.label), format!("results['ss.{tag}']"), num(Some(r), 0));
            s.check(format!("{}: MS", r.label), format!("results['ms.{tag}']"), num(Some(r), 2));
            s.check(
                format!("{}: share (%)", r.label),
                format!("results['pct.{tag}']"),
                num(Some(r), pct_col),
            );
        }
        s.check(format!("{}: DF", r.label), format!("results['df.{tag}']"), num(Some(r), 1));
        s.check_tol(
            format!("{}: F", r.label),
            format!("results['f.{tag}']"),
            num(Some(r), f_col),
            tol,
            1e-6,
        );
        s.check(
            format!("{}: DFd", r.label),
            format!("results['dfd.{tag}']"),
            num(Some(r), dfd_col),
        );
        s.check_tol(
            format!("{}: P value", r.label),
            format!("results['p.{tag}']"),
            num(Some(r), p_col),
            tol,
            1e-6,
        );
    }
    check_anova_tail(ctx, s, at, mixed);
}

/// Pair builder shared by ordinary and mixed-effects three-way multiple comparisons.
const MC3_PAIRS_PY: &str = r"k_mc = NR if BY_ROWS else NR * ND
def level_of(gi):
    r = gi // ND + 1
    dd = gi % ND
    return r, (dd % BL) + 1, (dd // BL) + 1
def gname(gi):
    return ROW_T[gi] if BY_ROWS else f'{ROW_T[gi // ND]}:{COL_T[gi % ND]}'
allp = [(a, b) for a in range(k_mc) for b in range(a + 1, k_mc)]
if SCHEME in ('all', 'rows'):
    pairs = allp
elif SCHEME == 'control':
    pairs = [(0, b) for b in range(1, k_mc)]
elif SCHEME == 'one_factor':
    pairs = [(a, b) for a, b in allp if sum(x != y for x, y in zip(level_of(a), level_of(b))) == 1]
elif SCHEME == 'below':
    pairs = [(d, ND + d) for d in range(ND)]
else:
    pairs = [(CTL_ROW, b) for b in range(k_mc) if b != CTL_ROW]
def cell_vals(gi):
    if BY_ROWS:
        return y_s[A_col == (gi + 1)]
    r, bv, cv = level_of(gi)
    return y_s[(A_col == r) & (B_col == bv) & (C_col == cv)]
filled = [len(cell_vals(gi)) > 0 for gi in range(k_mc)]
pairs = [(a, b) for a, b in pairs if filled[a] and filled[b]]
used = sorted({x for pr in pairs for x in pr})";

/// Contrast-based multiple comparisons for matched REML three-way ANOVA.
const MIXED_MC3_PY: &str = r"def xrow(mat):
    mat = np.asarray(mat, dtype=int)
    Xm, _, _ = build_design3(mat[:, 0], mat[:, 1], mat[:, 2], INTERACTION)
    return np.mean(Xm, axis=0)

def des(gi):
    if BY_ROWS:
        return xrow([[gi + 1, (dd % BL) + 1, (dd // BL) + 1] for dd in range(ND)])
    return xrow([list(level_of(gi))])

rm_flags = (RM_A, RM_B, RM_C)
diffs, ses, dfs = [], [], []
for a, b in pairs:
    lv = des(a) - des(b)
    w = RM_A if BY_ROWS else all((x == y) or rmf for x, y, rmf in zip(level_of(a), level_of(b), rm_flags))
    diffs.append(float(lv @ b_fix))
    ses.append(math.sqrt(max(0.0, float(lv @ V_fix @ lv))))
    dfs.append(float(within_df if w else between_df))
diff_v, se_v, df_v = np.array(diffs), np.array(ses), np.array(dfs)
m_c, k_u = len(pairs), len(used)
if MC_TEST == 'tukey':
    q_v = np.abs(diff_v) / (se_v / math.sqrt(2.0))
    p_adj = np.array([float(stats.studentized_range.sf(q, k_u, d)) for q, d in zip(q_v, df_v)])
    hw = np.array([float(stats.studentized_range.ppf(CONF, k_u, d)) for d in df_v]) / math.sqrt(2.0) * se_v
else:
    t_v = np.abs(diff_v) / se_v
    p_raw = 2.0 * stats.t.sf(t_v, df_v)
    p_adj = p_adjust(p_raw, ADJ_METHOD)
    if MC_TEST == 'bonferroni':
        hw = stats.t.ppf(1.0 - (1.0 - CONF) / (2.0 * m_c), df_v) * se_v
    elif MC_TEST in ('sidak', 'dunnett'):
        hw = stats.t.ppf(1.0 - (1.0 - CONF ** (1.0 / m_c)) / 2.0, df_v) * se_v
    else:
        hw = stats.t.ppf(0.5 + CONF / 2.0, df_v) * se_v
mc = {}
for idx, (a, b) in enumerate(pairs):
    lbl = f'{gname(a)} vs. {gname(b)}'
    mc[lbl] = dict(
        diff=float(diff_v[idx]),
        lo=float(diff_v[idx] - hw[idx]) if HAS_CI else float('nan'),
        hi=float(diff_v[idx] + hw[idx]) if HAS_CI else float('nan'),
        p_adj=float(p_adj[idx]),
        se=float(se_v[idx]),
        stat=float(abs(diff_v[idx]) / se_v[idx]),
        df=float(df_v[idx]),
        p_raw=float(2.0 * stats.t.sf(abs(diff_v[idx]) / se_v[idx], df_v[idx])),
    )";

/// Emits cell means and multiple comparisons checks for three-way ANOVA.
fn emit_means_and_mc(ctx: &Ctx<'_>, s: &mut PyScript, d: &Design3, mixed: bool) {
    let book = ctx.book();
    let mt_means = book.rows("Cell means");
    if !mt_means.is_empty() {
        s.section("Moyennes des cases", "Cell means");
        s.code(
            "for ri in range(1, NR + 1):\n\
             \x20   for j in range(ND):\n\
             \x20       bv, cv = (j % BL) + 1, (j // BL) + 1\n\
             \x20       x = val_col[(A_col == ri) & (B_col == bv) & (C_col == cv)]\n\
             \x20       results[f'mean.{ri - 1}.{j}'] = float(np.mean(x)) if len(x) else float('nan')",
        );
        for (i, r) in mt_means.iter().filter(|r| r.style == RowStyle::Normal).enumerate() {
            for j in 0..d.nd {
                s.check(
                    format!("Cell mean ({}, {})", r.label, d.col_names[j]),
                    format!("results['mean.{i}.{j}']"),
                    num(Some(r), j),
                );
            }
        }
    }
    let mt = book.rows("Multiple comparisons");
    if mt.is_empty() {
        return;
    }
    let scheme = ctx.s("comparisons", "none");
    let mut test = ctx.s("mc_test", "tukey");
    if test == "dunnett" && !matches!(scheme, "control" | "rows_control") {
        test = "sidak";
    }
    let by_rows = matches!(scheme, "rows" | "rows_control");
    let ctl_row = (ctx.f("control_row", 1.0).round() as usize).clamp(1, d.nr) - 1;
    s.section("Comparaisons multiples", "Multiple comparisons");
    s.code(&format!(
        "BY_ROWS = {}\nROW_T = {}\nCOL_T = {}\nSCHEME = {}\nCTL_ROW = {ctl_row}\nCONF = {}",
        pybool(by_rows),
        pystr_list(&d.row_names),
        pystr_list(&d.col_names),
        pystr(scheme),
        pynum(ctx.conf()),
    ));
    s.code(MC3_PAIRS_PY);
    if mixed {
        let adj_method = match test {
            "bonferroni" => "bonferroni",
            "sidak" | "dunnett" => "sidak",
            "holm_sidak" => "holm_sidak",
            "hochberg" => "hochberg",
            "fdr_bky" => "fdr_bky",
            "fdr_bh" => "fdr_bh",
            "fdr_by" => "fdr_by",
            _ => "none",
        };
        if test != "tukey" {
            p_adjust_function(s);
        }
        s.code(&format!(
            "MC_TEST = {}\nADJ_METHOD = {}\nHAS_CI = {}",
            pystr(test),
            pystr(adj_method),
            pybool(has_ci(test)),
        ));
        s.code(MIXED_MC3_PY);
    } else {
        compare_pairs_function(s, test);
        s.code(
            "groups_mc = {gname(gi): cell_vals(gi) for gi in used}\n\
             pr_mc = [(used.index(a), used.index(b)) for a, b in pairs]\n\
             mc = compare_pairs(groups_mc, pr_mc, mse, df_err, CONF)",
        );
    }
    check_pairs(s, "mc", mt, &[], test, "");
}

/// Exports a three-way ANOVA results sheet (ordinary or matched REML) to CSV + Python.
pub(crate) fn export_anova3(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    need_raw_values(ctx.table())?;
    let d = build_design(ctx)?;
    let interaction = ctx.b("interaction", true);
    let rm = [ctx.b("rm_a", false), ctx.b("rm_b", false), ctx.b("rm_c", false)];
    let mixed = rm.iter().any(|&b| b);
    let fnames =
        [ctx.s("a_name", "Factor A"), ctx.s("b_name", "Factor B"), ctx.s("c_name", "Factor C")];
    let mut s = ctx.script("ANOVA à trois facteurs", "Three-way ANOVA");
    s.section("Les trois facteurs", "The three factors");
    s.code(&format!(
        "NR = {}\nBL = {}\nCL = {}\nND = {}\nINTERACTION = {}\nRM_A = {}\nRM_B = {}\nRM_C = {}",
        d.nr,
        d.bl,
        d.cl,
        d.nd,
        pybool(interaction),
        pybool(rm[0]),
        pybool(rm[1]),
        pybool(rm[2]),
    ));
    s.code(DESIGN3_PY);
    noise_rule(&mut s, "val_col");
    if mixed {
        s.section(
            "ANOVA à trois facteurs - modèle mixte (REML)",
            "Three-way ANOVA - mixed model (REML)",
        );
        s.note(
            "Plan apparié : modèle mixte REML à intercept aléatoire par sujet maximisé sur la \
             vraisemblance restreinte profilée en λ = σ²_sujet / σ², avec tests F de Wald.",
            "Matched design: REML mixed model with random intercept per subject maximized on the \
             profiled restricted likelihood in λ = σ²_subject / σ², with Wald F tests.",
        );
        s.code(MIXED3_PY);
    } else {
        s.section("ANOVA à trois facteurs (Type III)", "Three-way ANOVA (Type III)");
        s.note(
            "Sommes des carrés de type III avec contrastes de somme nulle : chaque terme est \
             évalué par comparaison entre le modèle complet et le modèle sans ce terme.",
            "Type III sums of squares with sum-to-zero contrasts: each term is tested by \
             comparing the full model against the model without that term.",
        );
        s.code(ORDINARY3_PY);
    }
    check_anova_table(ctx, &mut s, &fnames, mixed);
    emit_means_and_mc(ctx, &mut s, &d, mixed);
    Ok(Export { script: s.finish(), data: d.csv })
}
