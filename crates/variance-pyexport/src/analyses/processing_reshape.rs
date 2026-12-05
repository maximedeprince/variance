//! Data reshaping & filtering exports: Thin Out Rows (`prune`), Transpose (`transpose`),
//! Extract and Rearrange (`extract`), and Filter and Compute (`select_transform`).

use super::Ctx;
use super::multireg::variables_csv;
use super::processing::{check_output_table, emit_proc_unpack, proc_csv};
use crate::Export;
use crate::script::{find, num, pybool, pynum, pystr, pystr_list};
use variance_core::table::TableKind;

/// Thin-out-rows (chunk averaging or X range filtering) body in `NumPy`.
const PRUNE_PY: &str = r"rows_i = np.flatnonzero(np.isfinite(x_in))
rows_i = rows_i[np.argsort(x_in[rows_i], kind='stable')]
def mean_of(z):
    return float(z[0] + np.mean(z - z[0]))
if IS_AVG:
    chunks = [rows_i[i:i + K_VAL] for i in range(0, len(rows_i), K_VAL)]
    xo = np.array([mean_of(x_in[cc]) for cc in chunks], dtype=float)
    out_mats = []
    for m in mats:
        col = []
        for cc in chunks:
            z = np.array([proc_row_val(m, int(r)) for r in cc], dtype=float)
            z = z[np.isfinite(z)]
            col.append(mean_of(z) if len(z) else float('nan'))
        out_mats.append(np.array(col, dtype=float).reshape(-1, 1))
else:
    kept = [int(r) for r in rows_i if LO_X <= x_in[r] <= HI_X]
    xo = np.array([x_in[r] for r in kept], dtype=float)
    out_mats = [np.array([[proc_row_val(m, r)] for r in kept], dtype=float).reshape(-1, 1) for m in mats]
results['rows'] = float(len(xo))
results = pack_output(results, out_mats, xo, nsub_o=1)";

/// Exports `prune` (thin out rows by averaging chunks of K or filtering X range) to CSV + Python.
pub(crate) fn export_prune(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let mode = ctx.s("mode", "average");
    let k = (ctx.f("k", 2.0).round() as usize).max(2);
    let lo = ctx.s("x_min", "").trim().parse::<f64>().unwrap_or(f64::NEG_INFINITY);
    let hi = ctx.s("x_max", "").trim().parse::<f64>().unwrap_or(f64::INFINITY);
    let mut s = ctx.script("Réduction des lignes", "Thin out rows");
    s.section("Réduction des lignes", "Thin out rows");
    emit_proc_unpack(&mut s, has_x, t.y_format, false, &set_cols);
    s.code(&format!(
        "IS_AVG = {}\nK_VAL = {k}\nLO_X = {}\nHI_X = {}",
        pybool(mode == "average"),
        pynum(lo),
        pynum(hi),
    ));
    s.code(PRUNE_PY);
    let tab = ctx.book().rows("Thin out rows");
    s.check("Rows in result", "results['rows']", num(find(tab, "Rows in result"), 0));
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Exports `transpose` (swap rows and data sets) to CSV + Python.
pub(crate) fn export_transpose(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let (data, has_x, _nsub, set_cols) = proc_csv(ctx);
    let mut s = ctx.script("Transposition", "Transpose");
    s.section("Transposition", "Transpose");
    emit_proc_unpack(&mut s, has_x, t.y_format, t.kind == TableKind::Grouped, &set_cols);
    s.code(
        "used = proc_used_rows()\nnds = len(mats)\n\
         out_mats = [np.array([[proc_row_val(mats[d], r)] for d in range(nds)], dtype=float).reshape(-1, 1) \
                     for r in range(used)]\n\
         results['rows_out'] = float(nds)\nresults['sets_out'] = float(used)\n\
         results = pack_output(results, out_mats, None, nsub_o=1)",
    );
    let tab = ctx.book().rows("Transpose");
    s.check("Output rows", "results['rows_out']", num(find(tab, "Rows"), 0));
    s.check("Output data sets", "results['sets_out']", num(find(tab, "Data sets"), 0));
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Extract-and-rearrange body converting a multiple-variables table into XY or Column layout.
const EXTRACT_PY: &str = r"y = col_nums(RC)
def pack_out(out_mats, xo=None):
    res = {'nsub': 1.0, 'ndatasets': float(len(out_mats))}
    if xo is not None:
        for r, xv in enumerate(xo):
            res[f'x.{r}'] = float(xv) if math.isfinite(xv) else float('nan')
    for d, m in enumerate(out_mats):
        for r in range(m.shape[0]):
            z = float(m[r, 0])
            res[f'y.{d}.0.{r}'] = z if math.isfinite(z) else float('nan')
    return res

if IS_XY:
    x = col_nums(GC)
    ok = np.isfinite(x) & np.isfinite(y)
    results = pack_out([y[ok].reshape(-1, 1)], x[ok])
else:
    if LEVELS is not None:
        g_txt = [v.strip() for v in raw_cols[GC]]
        lv = LEVELS
    else:
        g_num = col_nums(GC)
        g_txt = [f'{v:g}' if math.isfinite(v) else '' for v in g_num]
        lv = list(dict.fromkeys(v for v in g_txt if v))
    gs = [[float(y[i]) for i, gv in enumerate(g_txt) if gv == l and math.isfinite(y[i])] for l in lv]
    nr_out = max((len(c) for c in gs), default=0)
    out_mats = [np.array(c + [float('nan')] * (nr_out - len(c)), dtype=float).reshape(-1, 1) for c in gs]
    results = pack_out(out_mats, None)";

/// Exports `extract` (extract and rearrange from multiple-variables table to column or XY).
pub(crate) fn export_extract(ctx: &Ctx<'_>) -> Export {
    let g_var = variance_analysis::input::dataset_param(ctx.input, "group", 0);
    let r_var = variance_analysis::input::dataset_param(ctx.input, "response", 1);
    let vars = if g_var == r_var { vec![g_var] } else { vec![g_var, r_var] };
    let (data, cols) = variables_csv(ctx, &vars);
    let target = ctx.s("target", "column");
    let r_idx = usize::from(g_var != r_var);
    let levels_py =
        if cols[0].levels.is_empty() { "None".to_string() } else { pystr_list(&cols[0].levels) };
    let mut s = ctx.script("Extraire et réarranger", "Extract and rearrange");
    s.section("Extraction et réarrangement", "Extract and rearrange");
    s.code(&format!(
        "GC = {}\nRC = {}\nLEVELS = {levels_py}\nIS_XY = {}",
        pystr(&cols[0].name),
        pystr(&cols[r_idx].name),
        pybool(target == "xy"),
    ));
    s.code(EXTRACT_PY);
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}

/// Sanitizes a variable title to an expression identifier matching `variance-analysis`.
fn sanitize_var(s: &str) -> String {
    let mut out: String =
        s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, 'V');
    }
    out
}

/// Exports `select_transform` (filter rows and compute new variables) to CSV + Python.
pub(crate) fn export_select_transform(ctx: &Ctx<'_>) -> Export {
    let t = ctx.table();
    let all_vars: Vec<usize> = (0..t.datasets.len()).collect();
    let (data, cols) = variables_csv(ctx, &all_vars);
    let san_names: Vec<String> =
        cols.iter().map(|c| sanitize_var(&t.datasets[c.dataset].title)).collect();
    let san_refs: Vec<&str> = san_names.iter().map(String::as_str).collect();
    let py_inputs: Vec<String> = (0..cols.len()).map(|i| format!("v_in[{i}]")).collect();
    let py_in_refs: Vec<&str> = py_inputs.iter().map(String::as_str).collect();
    let keep: Vec<usize> = {
        let mut ks: Vec<usize> = ctx
            .input
            .params
            .numbers("variables")
            .iter()
            .map(|&v| v as usize)
            .filter(|&v| v < cols.len())
            .collect();
        if ks.is_empty() {
            ks = (0..cols.len()).collect();
        }
        ks
    };
    let filt_src = ctx.s("filter", "").trim().to_string();
    let filt_body = if filt_src.is_empty() {
        "    return 1.0".to_string()
    } else {
        variance_expr::Program::compile_expression(&filt_src, &san_refs).map_or_else(
            |_| "    return 1.0".into(),
            |p| format!("{}\n    return float(_res)", p.to_py_body(&py_in_refs, "[]", 4)),
        )
    };
    let mut new_fn_defs = Vec::new();
    let mut new_fn_names = Vec::new();
    for (idx, line) in
        ctx.s("new_vars", "").lines().map(str::trim).filter(|l| !l.is_empty()).enumerate()
    {
        let rhs = line.split_once('=').map_or(line, |(_, r)| r).trim();
        let body = variance_expr::Program::compile_expression(rhs, &san_refs).map_or_else(
            |_| "    return float('nan')".into(),
            |p| format!("{}\n    return float(_res)", p.to_py_body(&py_in_refs, "[]", 4)),
        );
        let fname = format!("new_var_{idx}");
        new_fn_defs.push(format!("def {fname}(v_in):\n{body}"));
        new_fn_names.push(fname);
    }
    let col_names: Vec<String> = cols.iter().map(|c| c.name.clone()).collect();
    let is_num: Vec<&str> = cols.iter().map(|c| pybool(c.levels.is_empty())).collect();
    let keep_str: Vec<String> = keep.iter().map(usize::to_string).collect();
    let mut s = ctx.script("Filtrer et calculer", "Filter and compute");
    s.section("Filtrer et calculer", "Filter and compute");
    s.code("from scipy import special\nnp.seterr(all='ignore')");
    s.code(&format!(
        "CNAMES = {}\nIS_NUM = [{}]\nKEEP_VARS = [{}]\n\
         nr = len(raw_cols[CNAMES[0]]) if CNAMES else 0\n\
         num_mat = np.column_stack([col_nums(c) if ok else np.full(nr, np.nan) for c, ok in zip(CNAMES, IS_NUM)]) if CNAMES else np.zeros((nr, 0))\n\
         def filt_fn(v_in):\n{filt_body}\n\n{defs}\nNEW_FNS = [{fns}]\n\
         keep_rows = [r for r in range(nr) if (lambda z: math.isfinite(z) and z != 0.0)(filt_fn(num_mat[r]))]\n\
         out_mats = [num_mat[keep_rows, d].reshape(-1, 1) for d in KEEP_VARS]\n\
         for fn in NEW_FNS:\n\
         \x20   z = [fn(num_mat[r]) for r in keep_rows]\n\
         \x20   out_mats.append(np.array([v if math.isfinite(v) else float('nan') for v in z], dtype=float).reshape(-1, 1))\n\
         results['rows_kept'] = float(len(keep_rows))\n\
         results['variables'] = float(len(out_mats))\n\
         results['nsub'] = 1.0\nresults['ndatasets'] = float(len(out_mats))\n\
         for d, m in enumerate(out_mats):\n\
         \x20   for r in range(m.shape[0]):\n\
         \x20       v = float(m[r, 0])\n\
         \x20       results[f'y.{{d}}.0.{{r}}'] = v if math.isfinite(v) else float('nan')",
        pystr_list(&col_names),
        is_num.join(", "),
        keep_str.join(", "),
        defs = new_fn_defs.join("\n\n"),
        fns = new_fn_names.join(", "),
    ));
    let tab = ctx.book().rows("Filter and compute");
    s.check("Rows kept", "results['rows_kept']", num(find(tab, "Rows kept"), 0));
    s.check("Variables", "results['variables']", num(find(tab, "Variables"), 0));
    if let Some(out) = ctx.book().book.outputs.first() {
        check_output_table(&mut s, &out.table, 20);
    }
    Export { script: s.finish(), data }
}
