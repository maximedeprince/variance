//! Python (`NumPy` / `SciPy`) verification script emitters for correlation, regression,
//! nonlinear curve fitting, ROC, Bland–Altman, PCA, AUC, and row-by-row multiple t tests.

use crate::analyses::{
    Ctx, dataset_column_values, dataset_row_values, need_raw_values, wide_columns_csv,
};
use crate::script::{
    Csv, CsvField, book_num, cell_num, pynum, pynum_list, pystr, pystr_list, unique_names,
};
use crate::{Export, PyExportError};
use variance_core::results::{RowStyle, find_row};

/// Exports Correlation (Pearson, Spearman, Kendall) to CSV + Python.
pub(crate) fn export_correlation(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    let raw_titles: Vec<String> = gs.iter().map(|g| g.name.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> = gs.iter().map(|g| dataset_row_values(t, g.dataset)).collect();
    if names.len() < 2 {
        return Err(PyExportError::Data("Correlation needs at least two variables.".into()));
    }
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let method = ctx.s("method", "pearson");
    let alt = ctx.scipy_alt();
    let mut s = ctx.script("Corrélation", "Correlation");
    s.code(&format!(
        "x = col_nums({nx})\n\
         y = col_nums({ny})\n\
         keep = np.isfinite(x) & np.isfinite(y)\n\
         x, y = x[keep], y[keep]\n",
        nx = pystr(&names[0]),
        ny = pystr(&names[1]),
    ));
    match method {
        "spearman" => s.code(&format!(
            "res = stats.spearmanr(x, y, alternative={alt})\n\
             results['r'] = float(res.statistic)\n\
             results['p'] = float(res.pvalue)\n",
            alt = pystr(alt)
        )),
        "kendall" => s.code(&format!(
            "res = stats.kendalltau(x, y, alternative={alt})\n\
             results['r'] = float(res.statistic)\n\
             results['p'] = float(res.pvalue)\n",
            alt = pystr(alt)
        )),
        _ => s.code(&format!(
            "res = stats.pearsonr(x, y, alternative={alt})\n\
             results['r'] = float(res.statistic)\n\
             results['r2'] = float(res.statistic ** 2)\n\
             results['p'] = float(res.pvalue)\n",
            alt = pystr(alt)
        )),
    }
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    let r_exp = book_num(ctx.req.book, tab, "Pearson r", 0)
        .or_else(|| book_num(ctx.req.book, tab, "Spearman r", 0))
        .or_else(|| book_num(ctx.req.book, tab, "Kendall tau-b", 0))
        .or_else(|| book_num(ctx.req.book, tab, "r", 0));
    s.check("Correlation coefficient", "results['r']", r_exp);
    s.check_tol("P value", "results['p']", book_num(ctx.req.book, tab, "P value", 0), 5e-3, 1e-4);
    Ok(Export { script: s.finish(), data })
}

/// Dataset display name paired with its exported CSV replicate column names.
type XyGroups = Vec<(String, Vec<String>)>;

/// Builds a wide XY CSV (`X` followed by one column per Y replicate).
fn xy_csv(ctx: &Ctx<'_>) -> Result<(String, XyGroups), PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let mut header = vec!["X".to_string()];
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    for (gi, &d) in ctx.input.datasets.iter().enumerate() {
        let mut cols = Vec::new();
        let nsub = t.datasets[d].subcolumns.len();
        for sub in 0..nsub {
            let cname =
                if nsub == 1 { names[gi].clone() } else { format!("{}_rep{}", names[gi], sub + 1) };
            header.push(cname.clone());
            cols.push(cname);
        }
        groups.push((names[gi].clone(), cols));
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&header);
    for r in 0..t.n_rows {
        let Some(x) = t.x_value(r) else { continue };
        let mut fields = vec![CsvField::Num(Some(x))];
        let mut any_y = false;
        for &d in &ctx.input.datasets {
            for sub in 0..t.datasets[d].subcolumns.len() {
                let v = t.value(d, sub, r);
                if v.is_some() {
                    any_y = true;
                }
                fields.push(CsvField::Num(v));
            }
        }
        if any_y {
            csv.row(&fields);
        }
    }
    Ok((csv.finish(), groups))
}

/// Exports Simple Linear Regression (`scipy.stats.linregress`) to CSV + Python.
pub(crate) fn export_linear(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, groups) = xy_csv(ctx)?;
    let mut s = ctx.script("Régression linéaire simple", "Simple linear regression");
    s.code("x_raw = col_nums('X')\n");
    for (idx, (_name, cols)) in groups.iter().enumerate() {
        s.code(&format!(
            "ys_{idx} = [col_nums(c) for c in {cols}]\n\
             xs_{idx}, yv_{idx} = [], []\n\
             for r_i, xv in enumerate(x_raw):\n\
             \x20   for ycol in ys_{idx}:\n\
             \x20       if np.isfinite(xv) and np.isfinite(ycol[r_i]):\n\
             \x20           xs_{idx}.append(xv); yv_{idx}.append(ycol[r_i])\n\
             lr_{idx} = stats.linregress(xs_{idx}, yv_{idx})\n\
             results['slope_{idx}'] = float(lr_{idx}.slope)\n\
             results['intercept_{idx}'] = float(lr_{idx}.intercept)\n\
             results['r2_{idx}'] = float(lr_{idx}.rvalue ** 2)\n\
             results['p_{idx}'] = float(lr_{idx}.pvalue)\n",
            cols = pystr_list(cols),
        ));
    }
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    for (i, (name, _)) in groups.iter().enumerate() {
        s.check(
            format!("{name}: Slope"),
            format!("results['slope_{i}']"),
            book_num(ctx.req.book, tab, "Slope", i),
        );
        s.check(
            format!("{name}: Y-intercept"),
            format!("results['intercept_{i}']"),
            book_num(ctx.req.book, tab, "Y-intercept", i),
        );
        s.check(
            format!("{name}: R squared"),
            format!("results['r2_{i}']"),
            book_num(ctx.req.book, tab, "R squared", i),
        );
        s.check(
            format!("{name}: P value"),
            format!("results['p_{i}']"),
            book_num(ctx.req.book, tab, "P value", i),
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Multiple Linear Regression (OLS via `numpy.linalg.lstsq`) to CSV + Python.
pub(crate) fn export_multiple_linear(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    let raw_titles: Vec<String> =
        ctx.input.datasets.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> =
        ctx.input.datasets.iter().map(|&d| dataset_row_values(t, d)).collect();
    if names.len() < 2 {
        return Err(PyExportError::Data(
            "Multiple linear regression needs a Y variable and at least one predictor.".into(),
        ));
    }
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let y_idx = ctx.input.params.f64("y", 0.0) as usize;
    let y_name = names.get(y_idx).unwrap_or(&names[0]).clone();
    let x_names: Vec<String> =
        names.iter().enumerate().filter(|(i, _)| *i != y_idx).map(|(_, n)| n.clone()).collect();

    let mut s = ctx.script("Régression linéaire multiple", "Multiple linear regression");
    s.code(&format!(
        "y = col_nums({yn})\n\
         X_raw = np.column_stack([col_nums(c) for c in {xs}])\n\
         keep = np.isfinite(y) & np.all(np.isfinite(X_raw), axis=1)\n\
         y, X_raw = y[keep], X_raw[keep]\n\
         X = np.column_stack([np.ones(len(y)), X_raw])\n\
         beta, *_ = np.linalg.lstsq(X, y, rcond=None)\n\
         y_hat = X @ beta\n\
         ss_res = float(np.sum((y - y_hat) ** 2))\n\
         ss_tot = float(np.sum((y - np.mean(y)) ** 2))\n\
         results['r2'] = 1.0 - ss_res / ss_tot if ss_tot > 0 else float('nan')\n\
         for i, b in enumerate(beta):\n\
         \x20   results[f'b_{{i}}'] = float(b)\n",
        yn = pystr(&y_name),
        xs = pystr_list(&x_names),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    s.check("R squared", "results['r2']", book_num(ctx.req.book, tab, "R squared", 0));
    Ok(Export { script: s.finish(), data })
}

/// Exports Nonlinear Regression (`scipy.optimize.curve_fit`) for any Variance equation!
pub(crate) fn export_nonlin(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let info = variance_analysis::nonlin_info(ctx.input)
        .map_err(|e| PyExportError::Data(e.to_string()))?;
    let (data, groups) = xy_csv(ctx)?;
    let py_body = equation_to_python_body(info.eq.source());
    let param_names = info.param_names.clone();
    let mut s = ctx.script(
        "Régression non linéaire (curve_fit)",
        "Nonlinear regression (scipy.optimize.curve_fit)",
    );
    s.code("from scipy.optimize import curve_fit\n");
    s.note(&format!("Modèle : {}", info.name), &format!("Model: {}", info.name));
    s.code(&format!(
        "def model(X, {params}):\n\
         {py_body}\n\
         \x20   return Y\n\n\
         x_raw = col_nums('X')\n",
        params = param_names.join(", "),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Best-fit values", |t| t.name.as_str());
    for (idx, (name, cols)) in groups.iter().enumerate() {
        let p0: Vec<f64> = param_names
            .iter()
            .map(|p| book_num(ctx.req.book, tab, p, idx).filter(|v| v.is_finite()).unwrap_or(1.0))
            .collect();
        s.code(&format!(
            "ys_{idx} = [col_nums(c) for c in {cols}]\n\
             xs_{idx}, yv_{idx} = [], []\n\
             for r_i, xv in enumerate(x_raw):\n\
             \x20   for ycol in ys_{idx}:\n\
             \x20       if np.isfinite(xv) and np.isfinite(ycol[r_i]):\n\
             \x20           xs_{idx}.append(xv); yv_{idx}.append(ycol[r_i])\n\
             xs_{idx}, yv_{idx} = np.array(xs_{idx}), np.array(yv_{idx})\n\
             popt_{idx}, _ = curve_fit(model, xs_{idx}, yv_{idx}, p0={p0}, maxfev=20000)\n\
             y_hat_{idx} = model(xs_{idx}, *popt_{idx})\n\
             ss_res = float(np.sum((yv_{idx} - y_hat_{idx}) ** 2))\n\
             ss_tot = float(np.sum((yv_{idx} - np.mean(yv_{idx})) ** 2))\n\
             results['r2_{idx}'] = 1.0 - ss_res / ss_tot if ss_tot > 0 else float('nan')\n",
            cols = pystr_list(cols),
            p0 = pynum_list(&p0),
        ));
        for (pi, pname) in param_names.iter().enumerate() {
            s.code(&format!("results['p_{idx}_{pi}'] = float(popt_{idx}[{pi}])"));
            s.check_tol(
                format!("{name}: {pname}"),
                format!("results['p_{idx}_{pi}']"),
                book_num(ctx.req.book, tab, pname, idx),
                1e-2,
                1e-4,
            );
        }
        s.check_tol(
            format!("{name}: R squared"),
            format!("results['r2_{idx}']"),
            book_num(ctx.req.book, tab, "R squared", idx),
            1e-2,
            1e-4,
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Translates a multi-line Variance equation program into indented vectorized `NumPy` Python
/// statements ending with `Y = ...`.
fn equation_to_python_body(source: &str) -> String {
    let mut out = Vec::new();
    for raw in source.lines() {
        let stripped = raw.split(';').next().unwrap_or("").split("//").next().unwrap_or("").trim();
        if stripped.is_empty() {
            continue;
        }
        let mut line = stripped.replace('^', "**");
        for (src, dst) in [
            ("exp(", "np.exp("),
            ("log10(", "np.log10("),
            ("log2(", "np.log2("),
            ("ln(", "np.log("),
            ("sqrt(", "np.sqrt("),
            ("abs(", "np.abs("),
            ("sin(", "np.sin("),
            ("cos(", "np.cos("),
            ("tan(", "np.tan("),
        ] {
            line = line.replace(src, dst);
        }
        out.push(format!("    {line}"));
    }
    if out.is_empty() { "    Y = X".into() } else { out.join("\n") }
}

/// Exports ROC curve AUC analysis to CSV + Python.
pub(crate) fn export_roc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("ROC curve requires control and patient columns.".into()));
    }
    let names = unique_names(&[gs[0].name.clone(), gs[1].name.clone()]);
    let cols =
        vec![dataset_column_values(t, gs[0].dataset), dataset_column_values(t, gs[1].dataset)];
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Courbe ROC", "ROC curve analysis");
    s.code(&format!(
        "ctrl = col_nums({na}); ctrl = ctrl[np.isfinite(ctrl)]\n\
         pat = col_nums({nb}); pat = pat[np.isfinite(pat)]\n\
         u = stats.mannwhitneyu(pat, ctrl).statistic\n\
         auc = float(u / (len(ctrl) * len(pat)))\n\
         results['auc'] = max(auc, 1.0 - auc)\n",
        na = pystr(&names[0]),
        nb = pystr(&names[1]),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    s.check("Area under the ROC curve", "results['auc']", book_num(ctx.req.book, tab, "Area", 0));
    Ok(Export { script: s.finish(), data })
}

/// Exports Bland–Altman method-comparison analysis to CSV + Python.
pub(crate) fn export_bland_altman(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    let gs = variance_analysis::input::groups(ctx.input);
    if gs.len() < 2 {
        return Err(PyExportError::Data("Bland-Altman requires two measurement columns.".into()));
    }
    let names = unique_names(&[gs[0].name.clone(), gs[1].name.clone()]);
    let cols = vec![dataset_row_values(t, gs[0].dataset), dataset_row_values(t, gs[1].dataset)];
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let mut s = ctx.script("Analyse de Bland-Altman", "Bland-Altman analysis");
    s.code(&format!(
        "a = col_nums({na}); b = col_nums({nb})\n\
         keep = np.isfinite(a) & np.isfinite(b)\n\
         diff = b[keep] - a[keep]\n\
         bias = float(np.mean(diff))\n\
         sd = float(np.std(diff, ddof=1))\n\
         results['bias'] = bias\n\
         results['sd'] = sd\n\
         results['lo'] = bias - 1.96 * sd\n\
         results['hi'] = bias + 1.96 * sd\n",
        na = pystr(&names[0]),
        nb = pystr(&names[1]),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    s.check("Bias", "results['bias']", book_num(ctx.req.book, tab, "Bias", 0));
    s.check("SD of bias", "results['sd']", book_num(ctx.req.book, tab, "SD of bias", 0));
    Ok(Export { script: s.finish(), data })
}

/// Exports Principal Component Analysis (SVD via `numpy.linalg.svd`) to CSV + Python.
pub(crate) fn export_pca(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    let vars: Vec<usize> = variance_analysis::input::datasets_param(ctx.input, "variables")
        .into_iter()
        .filter(|&d| {
            !variance_analysis::input::is_categorical(t, d)
                && t.variable_type(d) != variance_core::table::VariableType::Label
        })
        .collect();
    if vars.len() < 2 {
        return Err(PyExportError::Data("PCA requires at least two continuous variables.".into()));
    }
    let raw_titles: Vec<String> = vars.iter().map(|&d| t.datasets[d].title.clone()).collect();
    let names = unique_names(&raw_titles);
    let cols: Vec<Vec<Option<f64>>> = vars.iter().map(|&d| dataset_row_values(t, d)).collect();
    let data = wide_columns_csv(&names, &cols, ctx.opts.decimal_comma);
    let standardize = ctx.b("standardize", true);
    let mut s = ctx
        .script("Analyse en composantes principales (ACP)", "Principal component analysis (PCA)");
    s.code(&format!(
        "X = np.column_stack([col_nums(c) for c in {cols}])\n\
         X = X[np.all(np.isfinite(X), axis=1)]\n\
         X = X - np.mean(X, axis=0)\n\
         if {std}:\n\
         \x20   X = X / np.std(X, axis=0, ddof=1)\n\
         _u, sv, _vt = np.linalg.svd(X, full_matrices=False)\n\
         eigs = (sv ** 2) / (len(X) - 1)\n\
         props = 100.0 * eigs / np.sum(eigs)\n\
         for k, (e, p) in enumerate(zip(eigs, props)):\n\
         \x20   results[f'eig_{{k}}'] = float(e)\n\
         \x20   results[f'prop_{{k}}'] = float(p)\n",
        cols = pystr_list(&names),
        std = if standardize { "True" } else { "False" },
    ));
    if let Some(tab) = ctx.req.book.tabs.iter().find(|t| t.name == "Components") {
        let r_eig = find_row(&tab.rows, "Eigenvalue");
        let r_prop = find_row(&tab.rows, "Proportion of variance (%)");
        for k in 0..tab.columns.len() {
            s.check(
                format!("PC{}: Eigenvalue", k + 1),
                format!("results['eig_{k}']"),
                cell_num(r_eig, k),
            );
            s.check(
                format!("PC{}: Variance (%)", k + 1),
                format!("results['prop_{k}']"),
                cell_num(r_prop, k),
            );
        }
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Area Under the Curve (`numpy.trapezoid` / `np.trapz`) to CSV + Python.
pub(crate) fn export_auc(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let (data, groups) = xy_csv(ctx)?;
    let baseline = ctx.f("baseline", 0.0);
    let mut s = ctx.script("Aire sous la courbe (AUC)", "Area under the curve (AUC)");
    s.code(&format!(
        "x_raw = col_nums('X')\n\
         trapz = getattr(np, 'trapezoid', np.trapz)\n\
         baseline = {base}\n",
        base = pynum(baseline),
    ));
    let tab = ctx.req.book.tabs.first().map_or("Results", |t| t.name.as_str());
    for (idx, (name, cols)) in groups.iter().enumerate() {
        s.code(&format!(
            "ym = np.nanmean(np.column_stack([col_nums(c) for c in {cols}]), axis=1)\n\
             keep = np.isfinite(x_raw) & np.isfinite(ym)\n\
             results['auc_{idx}'] = float(trapz(ym[keep] - baseline, x_raw[keep]))\n",
            cols = pystr_list(cols),
        ));
        s.check(
            format!("{name}: Net area"),
            format!("results['auc_{idx}']"),
            book_num(ctx.req.book, tab, "Net area", idx),
        );
    }
    Ok(Export { script: s.finish(), data })
}

/// Exports Row-by-Row Multiple t Tests with Benjamini–Hochberg / Bonferroni adjustment.
pub(crate) fn export_multiple_t(ctx: &Ctx<'_>) -> Result<Export, PyExportError> {
    let t = ctx.input.table;
    need_raw_values(t)?;
    if ctx.input.datasets.len() < 2 {
        return Err(PyExportError::Data("Multiple t tests require two grouped data sets.".into()));
    }
    let d0 = ctx.input.datasets[0];
    let d1 = ctx.input.datasets[1];
    let mut hdr = vec!["Row".to_string()];
    let mut c0 = Vec::new();
    let mut c1 = Vec::new();
    for s in 0..t.datasets[d0].subcolumns.len() {
        let name = format!("A_{}", s + 1);
        hdr.push(name.clone());
        c0.push(name);
    }
    for s in 0..t.datasets[d1].subcolumns.len() {
        let name = format!("B_{}", s + 1);
        hdr.push(name.clone());
        c1.push(name);
    }
    let mut csv = Csv::new(ctx.opts.decimal_comma);
    csv.header(&hdr);
    for r in 0..t.n_rows {
        let rlabel = t.row_titles.get(r).cloned().unwrap_or_else(|| format!("Row {}", r + 1));
        let mut fields = vec![CsvField::Text(&rlabel)];
        let mut any = false;
        for &d in &[d0, d1] {
            for sub in 0..t.datasets[d].subcolumns.len() {
                let v = t.value(d, sub, r);
                any |= v.is_some();
                fields.push(CsvField::Num(v));
            }
        }
        if any {
            csv.row(&fields);
        }
    }
    let mut s = ctx.script("Tests t multiples ligne par ligne", "Row-by-row multiple t tests");
    s.code(&format!(
        "A = np.column_stack([col_nums(c) for c in {c0}])\n\
         B = np.column_stack([col_nums(c) for c in {c1}])\n\
         pvals = []\n\
         for r in range(len(A)):\n\
         \x20   a = A[r][np.isfinite(A[r])]; b = B[r][np.isfinite(B[r])]\n\
         \x20   res = stats.ttest_ind(b, a, equal_var=True)\n\
         \x20   pvals.append(float(res.pvalue))\n\
         \x20   results[f'p_{{r}}'] = float(res.pvalue)\n",
        c0 = pystr_list(&c0),
        c1 = pystr_list(&c1),
    ));
    if let Some(tab) = ctx.req.book.tabs.first() {
        let p_col = tab
            .columns
            .iter()
            .position(|c| c.to_ascii_lowercase().contains("p value"))
            .unwrap_or(0);
        for (i, row) in tab.rows.iter().filter(|r| r.style == RowStyle::Normal).enumerate().take(8)
        {
            s.check_tol(
                format!("{}: P value", row.label),
                format!("results.get('p_{i}')"),
                cell_num(Some(row), p_col),
                5e-3,
                1e-4,
            );
        }
    }
    Ok(Export { script: s.finish(), data: csv.finish() })
}
