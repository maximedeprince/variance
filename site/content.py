"""Project metadata loader, validation report parsers, and bilingual site copy."""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

from md import plain_text

REPO_URL = "https://github.com/maximedeprince/variance"
RELEASES_URL = f"{REPO_URL}/releases"
LATEST_RELEASE_URL = f"{REPO_URL}/releases/latest"
ISSUES_URL = f"{REPO_URL}/issues"

CHAPTER_FILES: list[str] = [
    "00-index",
    "01-getting-started",
    "02-interface",
    "03-data-tables",
    "04-graphs",
    "05-layouts-results-info",
    "06-import-export-print",
    "07-prism-transition",
    "10-statistics-principles",
    "11-choosing-a-test",
    "12-data-processing",
    "13-describing-and-exploring",
    "14-comparing-groups",
    "15-contingency-tables",
    "16-correlation-regression",
    "17-curve-fitting",
    "18-survival",
    "19-method-comparison-roc",
    "20-multivariate",
    "21-simulation",
    "22-agreement-reliability",
]


@dataclass
class ProjectMeta:
    version: str
    doi: str
    doi_url: str
    date_released: str
    license_id: str
    frozen_cases: str
    r_cases: str
    r_comparisons: str
    r_discrepancies: str
    r_agreement: str
    r_quantities: str
    r_version: str
    r_seed: str
    py_scripts: str
    py_quantities: str
    py_stack: str
    r_rows: list[dict[str, str]]
    py_rows: list[dict[str, str]]


def load_project_meta(repo_root: Path) -> ProjectMeta:
    cargo = tomllib.loads((repo_root / "Cargo.toml").read_text(encoding="utf-8"))
    pkg = cargo["workspace"]["package"]
    version = str(pkg["version"])
    license_id = str(pkg.get("license", "GPL-3.0-or-later"))

    cff = (repo_root / "CITATION.cff").read_text(encoding="utf-8")
    doi_m = re.search(r"^doi:\s*(.+)$", cff, re.M)
    date_m = re.search(r'^date-released:\s*"?([^"\n]+)"?$', cff, re.M)
    doi = doi_m.group(1).strip() if doi_m else "10.5281/zenodo.24693963"
    date_released = date_m.group(1).strip() if date_m else "2026-12-05"

    r_report = (repo_root / "validation" / "REPORT.md").read_text(encoding="utf-8")
    r_rows = _parse_r_report_table(r_report)
    r_cases_m = re.search(r"-\s+([\d,]+)\s+cases,\s+([\d,]+)\s+comparisons", r_report)
    r_seed_m = re.search(r"^- Suite `all`, seed (\d+)", r_report, re.M)
    r_qty_m = re.search(r"([\d,]+)\s+numerical quantities compared", r_report)
    r_agree_m = re.search(r"Agreement rate: ([\d.]+%|-)", r_report)
    r_ver_m = re.search(r"\bR\s+(\d+\.\d+\.\d+)\b", r_report)

    py_report = (repo_root / "validation" / "PYTHON_REPORT.md").read_text(encoding="utf-8")
    py_rows = _parse_py_report_table(py_report)
    py_scripts_m = re.search(r"\*\*Executed scripts:\*\*\s+\*\*([\d,]+)\*\*", py_report)
    py_qty_m = re.search(r"\*\*Individual quantities compared:\*\*\s+\*\*([\d,]+)\*\*", py_report)
    py_stack_m = re.search(r"\*\*Reference stack:\*\*\s+(.+)", py_report)

    if not (r_cases_m and r_seed_m and r_qty_m and r_agree_m and r_rows):
        raise ValueError("Missing validation campaign totals or summary table in REPORT.md")
    if not (py_scripts_m and py_qty_m and py_stack_m and py_rows):
        raise ValueError("Missing verification totals or summary table in PYTHON_REPORT.md")

    frozen_cases = 0
    for path in (repo_root / "validation" / "golden").glob("*.jsonl"):
        with path.open("rb") as cases:
            frozen_cases += sum(1 for row in cases if row.strip())

    return ProjectMeta(
        version=version,
        doi=doi,
        doi_url=f"https://doi.org/{doi}",
        date_released=date_released,
        license_id=license_id,
        frozen_cases=f"{frozen_cases:,}",
        r_cases=r_cases_m.group(1),
        r_seed=r_seed_m.group(1),
        r_comparisons=r_cases_m.group(2),
        r_discrepancies=str(sum(int(row["differ"]) for row in r_rows)),
        r_agreement=r_agree_m.group(1),
        r_quantities=r_qty_m.group(1),
        r_version=r_ver_m.group(1) if r_ver_m else "4.6.2",
        py_scripts=py_scripts_m.group(1),
        py_quantities=py_qty_m.group(1),
        py_stack=py_stack_m.group(1).strip(),
        r_rows=r_rows,
        py_rows=py_rows,
    )


def _parse_r_report_table(text: str) -> list[dict[str, str]]:
    rows: list[dict[str, str]] = []
    in_summary = False
    for line in text.splitlines():
        if line.startswith("## Summary"):
            in_summary = True
            continue
        if in_summary and line.startswith("## "):
            break
        if in_summary and line.startswith("|") and not line.startswith("| Analysis") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) >= 11:
                rows.append(
                    {
                        "analysis": cells[0],
                        "cases": cells[1],
                        "agree": cells[2],
                        "both_refuse": cells[3],
                        # Numerical disagreements, one-sided refusals and unreadable results.
                        "differ": str(sum(int(value.replace(",", "")) for value in cells[4:8])),
                        "not_covered": cells[8],
                        "agreement": cells[9],
                        "worst": cells[10],
                    }
                )
    return rows


def _parse_py_report_table(text: str) -> list[dict[str, str]]:
    rows: list[dict[str, str]] = []
    in_summary = False
    for line in text.splitlines():
        if line.startswith("## Summary by Analysis"):
            in_summary = True
            continue
        if in_summary and line.startswith("## "):
            break
        if in_summary and line.startswith("|") and not line.startswith("| Analysis ID") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) >= 7:
                aid = cells[0].strip("`* ")
                if aid.lower().startswith("total"):
                    continue
                rows.append(
                    {
                        "id": aid,
                        "name": cells[1],
                        "scripts": cells[2],
                        "values": cells[3],
                        "declined": cells[4],
                        "disagreements": cells[5],
                        "agreement": cells[6],
                    }
                )
    return rows


def extract_index_summaries(index_md: str) -> list[str]:
    """Extracts the 19 numbered summaries from 00-index.md."""
    summaries: list[str] = []
    in_contents = False
    current: list[str] = []

    def flush() -> None:
        if not current:
            return
        full = " ".join(current).strip()
        current.clear()
        m = re.match(r"^\*\*[^*]+\*\*\s*:?\s*(.*)$", full)
        summary = m.group(1).strip() if m else full
        summaries.append(plain_text(summary))

    for line in index_md.splitlines():
        s = line.strip()
        if s.startswith("## "):
            h = s[3:].strip().lower()
            if h in ("contents", "sommaire", "table des matières"):
                in_contents = True
                continue
            elif in_contents:
                flush()
                break
        if not in_contents:
            continue
        if s.startswith("### ") or not s:
            flush()
            continue
        m_item = re.match(r"^\d+\.\s+(.*)$", s)
        if m_item:
            flush()
            current.append(m_item.group(1).strip())
        elif current:
            current.append(s)
    flush()
    return summaries


def chapter_part(file_stem: str) -> int:
    num = int(file_stem.split("-", 1)[0])
    if num == 0:
        return 0
    return 1 if num <= 9 else 2


def fmt_num(raw_en: str, lang: str) -> str:
    grouped = f"{int(raw_en.replace(',', '')):,}"
    return grouped.replace(",", "\u202f") if lang == "fr" else grouped


def release_asset_url(version: str, filename: str) -> str:
    return f"{RELEASES_URL}/download/v{version}/{filename}"


CHECK_OUTPUT_SAMPLE = """Comparison with Variance

 Quantity                     Variance     R            Agree
 F                            92.12422     92.12422     yes
 P value                      4.02128e-11  4.02128e-11  yes
 R squared                    0.897685     0.897685     yes
 Between groups: SS           1285.528     1285.528     yes
 Between groups: DF           2            2            yes
 Within groups: SS            146.5205     146.5205     yes
 Brown-Forsythe: P value      0.4604015    0.4604015    yes
 Bartlett (corrected)         2.589494     2.589494     yes
 Control vs Treated A (diff)  -7.0125      -7.0125      yes
 Control vs Treated A (adj P) 0.000185     0.000185     yes
 Control vs Treated A (CI lo) -10.23395    -10.23395    yes
 Control vs Treated B (adj P) 3.27e-11     3.27e-11     yes

R and Variance agree on all compared values (42 values)."""

CHECK_R_SAMPLE = """# One-way ANOVA (exported by Variance, Check in R)
data <- read.csv("Three_groups.csv", check.names = FALSE)
columns <- c("Control", "Treated A", "Treated B")

groups <- lapply(setNames(columns, columns), function(name) {
  x <- data[[name]]
  x[!is.na(x)]
})
long <- data.frame(
  value = unlist(groups, use.names = FALSE),
  group = factor(rep(columns, lengths(groups)), levels = columns)
)

fit <- aov(value ~ group, data = long)
tab <- summary(fit)[[1]]
bf  <- car::leveneTest(value ~ group, data = long, center = median)
tk  <- TukeyHSD(fit, conf.level = 0.95)$group

check("F",                       tab[1, "F value"],  92.12422)
check("P value",                 tab[1, "Pr(>F)"],   4.021277e-11)
check("Brown-Forsythe: P value", bf[1, "Pr(>F)"],    0.4604015)
sessionInfo()"""

CHECK_PY_SAMPLE = """# One-way ANOVA (exported by Variance, Check in Python)
import sys
import numpy as np
import scipy
from scipy import stats

columns = ["Control", "Treated A", "Treated B"]
groups = [col_nums(name) for name in columns]

f_stat, p_val = stats.f_oneway(*groups)
_, bf_p = stats.levene(*groups, center="median")
bart_stat, bart_p = stats.bartlett(*groups)
tukey = stats.tukey_hsd(*groups)

check("F",                       f_stat, 92.12422)
check("P value",                 p_val,  4.021277e-11)
check("Brown-Forsythe: P value", bf_p,   0.4604015)
print(f"Python {sys.version.split()[0]} | NumPy {np.__version__} | SciPy {scipy.__version__}")"""

CLI_SAMPLE = """variance-cli recalc study.var --save
variance-cli export study.var all ./figures --format pdf
variance-cli export study.var "Dose-response" fig1.tiff --dpi 600
variance-cli convert legacy.pzfx study.var
variance-cli run pipeline.vrs --project study.var --save updated.var"""

JOURNAL_PRESETS: list[tuple[str, str]] = [
    ("Nature", "89 / 183 mm"),
    ("Science", "55 / 120 mm"),
    ("Cell", "85 / 174 mm"),
    ("PNAS", "87 / 178 mm"),
    ("PLOS", "190.5 mm"),
]


STRINGS: dict[str, dict[str, object]] = {
    "en": {
        "lang_code": "en",
        "site_title": "Variance | Biostatistics, curve fitting and scientific graphing",
        "site_desc": (
            "Free, open-source desktop application written in Rust for biostatistics, "
            "nonlinear regression, and scientific graphing. Validated against R and NIST StRD, "
            "with 1-click Check in R and Check in Python across all 61 analyses."
        ),
        "nav": {
            "home": "Overview",
            "download": "Download",
            "validation": "Validation",
            "prism": "Prism import",
            "linux": "Linux",
            "guide": "Guide",
        },
        "try": {
            "nav": "Try online",
            "cta": "Try it in your browser",
            "note": "Nothing to install and no account. Opens on a demo project, and your data stays on your computer.",
            "small_screen": "Made for a computer: a phone screen is too small for it.",
            "launch": "Launch Variance here",
            "launch_sub": "The real application, on its demo project",
            "fullscreen": "Full screen",
            "close": "Close the application",
            "frame_title": "Variance running in this page",
            "live_caption": "Variance is running in this page: change a value in a table and watch the results and graphs follow.",
            "sec_title": "The whole application, in a browser tab",
            "sec_lead": (
                "The same Rust code as the desktop version, compiled to WebAssembly. Everything is "
                "calculated on your computer: there is no server behind it, and no file ever leaves "
                "the page. The first visit downloads about 6 MB."
            ),
            "web_title": "Ready in the browser",
            "web_items": [
                "Every table type, analysis, equation and graph of Variance",
                "Your own files: .var projects, Excel, CSV, .prism and .pzfx, opened or dropped on the page",
                "Cells pasted from a spreadsheet",
                "Figures saved as PDF, SVG, PNG, Word or PowerPoint",
                "Projects saved as .var files, to carry on in the desktop version",
            ],
            "desk_title": "What the desktop version adds",
            "desk_items": [
                "Check in R and Check in Python run in one click (the browser saves the script for you to run)",
                "Automatic backups, and preferences kept from one session to the next",
                "Graphs copied straight into Word or PowerPoint, and printing",
                "Files linked to a table and imported again when they change",
                "The variance-cli command line, for batch work",
            ],
            "strip_dl": "Want to see it before you install it? Variance also runs in your browser.",
            "strip_prism": "See your own Prism file in Variance now: open the online version and drop the file on it. It stays on your computer.",
        },
        "theme_toggle": "Switch light / dark theme",
        "menu_toggle": "Menu",
        "hero": {
            "title": "Biostatistics, curve fitting, and publication figures.",
            "subtitle": (
                "Compare diagnostic markers with DeLong’s test, check questionnaire reliability, "
                "or adjust a correlation for age. Explore 61 linked analyses with 44 worked "
                "datasets on your desktop or in your browser."
            ),
            "meta": "v{version} · GPL-3.0+ · Windows, macOS & Linux · Offline, zero telemetry",
            "demo_play": "Play 21s walkthrough",
            "demo_stop": "Back to static screenshot",
            "all_downloads": "Checksums & source build",
            "caption": "Four-panel publication layout in Variance (built-in demo project). Tables, fits, brackets, and layouts update automatically when data changes.",
            "dl_win": "Windows (.exe)",
            "dl_mac_arm": "macOS Apple Silicon (.dmg)",
            "dl_mac_x64": "macOS Intel (.dmg)",
            "dl_linux": "Linux x64 (.tar.gz)",
            "dl_win_zip": "Windows .zip (+ CLI)",
            "dl_primary_win": "Download for Windows",
            "dl_primary_mac": "Download for macOS (Apple Silicon)",
            "dl_primary_lin": "Download for Linux (x64)",
            "dl_primary_default": "Download Variance",
        },
        "tables_sec": {
            "title": "Tables designed for experimental data",
            "lead": (
                "Eight table structures match the analysis they prepare: XY, One factor, Two "
                "factors, Contingency, Survival, Proportions, Multivariable, and Nested. Enter "
                "replicates in subcolumns or pre-summarized mean and SD/SEM directly. Excluded "
                "values remain visible while leaving all calculations."
            ),
            "caption": "XY table with triplicate subcolumns, live right-hand Inspector, and linked sheet navigator.",
            "items": [
                ("Flexible import", "CSV, TSV, single or multi-sheet Excel/ODS (.xlsx, .xls, .xlsb, .ods), XML, .pzfx, and .prism/.prismt with drag-and-drop and live preview."),
                ("44 sample datasets", "Built-in worked datasets across all 8 table types matching every step-by-step example in the guide."),
                ("Non-destructive edits", "Exclude individual values without deleting them, style specific points, and undo or redo across linked sheets."),
            ],
        },
        "verify_sec": {
            "title": "Verify any result in R or Python",
            "lead": (
                "Every results sheet across all 61 analyses includes Check in R and Check in Python "
                "(NumPy/SciPy) buttons, alongside Copy Methods for a manuscript-ready statistical "
                "paragraph. Run the script locally inside Variance for a value-by-value verdict, "
                "or export the CSV and commented script for supplementary materials."
            ),
            "img_caption": "One-Way ANOVA results sheet: F, P, R², Brown-Forsythe and Bartlett tests, multiple comparisons, narrative summary, Copy Methods, Check in R and Check in Python.",
            "tabs": [
                ("output", "Comparison output"),
                ("r", "R script"),
                ("python", "Python (NumPy/SciPy)"),
            ],
            "validation_summary": (
                "The published campaign with seed {r_seed} includes {r_comparisons} comparisons against "
                "R {r_version} and NIST certified datasets ({r_quantities} values). The Python "
                "verification report covers {py_scripts} independently executed scripts."
            ),
            "validation_link": "View full R & Python validation tables",
        },
        "figures_sec": {
            "title": "Publication-ready graphs and layouts",
            "lead": (
                "48 graph types across all 8 table families, including native SuperPlots and "
                "raincloud plots. Screen rendering and exports share the same DisplayList and "
                "PDF font metrics, so figures look identical on screen and in print."
            ),
            "plates": [
                ("graphe-dose-reponse.png", "Nonlinear regression", "4PL dose-response curves, error bars, 95% confidence bands."),
                ("graphe-comparaisons.png", "Group comparisons", "Scatter plot, mean ± SEM, draggable Tukey brackets."),
                ("graphe-survie.png", "Kaplan-Meier survival", "Step curves, censoring ticks, number-at-risk table."),
                ("graphe-bulles.png", "Multivariable bubble plot", "Color, size, and 95% group confidence ellipses."),
                ("graphe-barres-erreurs.png", "Two-factor bars", "Grouped bars with mean ± SD error bars."),
                ("graphe-anneau.png", "Parts of a whole", "Donut chart with percentage labels."),
            ],
            "presets_label": "Journal column presets (1-click)",
            "exports_label": "Export formats",
            "exports_val": "PDF, SVG, EPS, EMF, WMF, PNG, JPEG, TIFF (RGB & CMYK LZW), BMP, PCX, native .docx (Word) and .pptx (PowerPoint), plus Windows vector EMF + 300 dpi PNG clipboard.",
        },
        "nonlin_sec": {
            "title": "Nonlinear regression and 61 linked analyses",
            "lead": (
                "Fit any of 104 built-in equations across 15 families (dose-response, binding, "
                "enzyme kinetics, growth, decay, peaks, radiobiology, standard curves) or write "
                "your own explicit, implicit, or differential (ODE) equation saved in the project. "
                "Not sure which analysis you need? “Which Test?” asks four questions at most, says "
                "why an analysis suits, and opens it with its settings filled in."
            ),
            "cap_left": "Equation library with search, global shared parameters, constraints, weighting (1/Y²), robust/ROUT fitting, and AICc / F model comparison.",
            "cap_right": "Parameter estimates, standard errors, asymmetric profile-likelihood 95% CIs, EC50, R², and AICc.",
            "families": [
                ("Compare groups", "Unpaired/paired/Welch t tests, Mann-Whitney, Wilcoxon, one-sample, 1/2/3-way ANOVA (ordinary, repeated measures, REML mixed models with random slopes / AR(1) / unstructured covariance, Welch/Brown-Forsythe, Kruskal-Wallis, Friedman), nested t & ANOVA, row-by-row t tests, contingency (Fisher/chi-square), McNemar, Cochran’s Q, stratified 2×2 tables (CMH and Breslow-Day), Jonckheere-Terpstra trend, ANCOVA, equivalence and non-inferiority."),
                ("Agreement and Diagnostics", "Cohen’s and Fleiss’ kappas, ICC, Lin’s concordance, Bland-Altman, Cronbach’s alpha, McDonald’s omega, ROC curves and DeLong comparisons."),
                ("Curves & regression", "Nonlinear regression, standard-curve interpolation, simple and multiple linear, logistic, Poisson and negative binomial regression, Deming & Passing-Bablok regression, Cox proportional hazards (Schoenfeld residuals), spline & LOWESS, function plotting."),
                ("Describe & explore", "Descriptive statistics, row statistics, Pearson, Spearman, Kendall and partial correlation, frequency distribution, normality tests, observed vs. expected, smoothing, derivative & integral, AUC, PCA, multiple P values (FDR)."),
                ("Data processing", "Transforms & concentration rescaling, normalize, baseline subtraction & column math, prune rows, transpose, share of total, outlier detection (ROUT/Grubbs), reshape, filter rows & compute variables."),
                ("Survival, clustering & simulation", "Kaplan-Meier curves, log-rank & Gehan-Breslow-Wilcoxon tests, hazard ratios, hierarchical clustering (dendrograms), k-means, random XY/groups/2×2 tables, and Monte Carlo simulations."),
            ],
        },
        "direct_dl": {
            "title": "Download Variance v{version}",
            "lead": "Self-contained prebuilt packages, with nothing else to install. No account, no license key, and no automatic background connections.",
            "more_link": "SHA-256 verification, macOS first launch & source build",
        },
        "extras_sec": {
            "prism_title": "Opening GraphPad Prism files",
            "prism_text": (
                "Open or drag-and-drop .prism, .prismt, or .pzfx files to import data tables "
                "(replicates, subcolumn titles, dates, elapsed times, exclusions, categorical "
                "levels), info sheets, and best-effort linked graphs. An import summary lists "
                "everything transferred and any skipped sheet."
            ),
            "prism_link": "Prism transition guide",
            "cli_title": "Batch automation with variance-cli",
            "cli_text": (
                "Every archive bundles variance-cli to recalculate .var projects, convert .pzfx "
                "files, run .vrs automation scripts, and export figures from terminals or CI."
            ),
            "cite_title": "Free software (GPL-3.0+) and citation",
            "cite_text": (
                "Variance is free software licensed under GNU GPL v3.0 or later, with unsafe Rust "
                "forbidden workspace-wide. Cite it via the permanent Zenodo Concept DOI "
                "({doi}) or CITATION.cff."
            ),
            "copy_bibtex": "Copy BibTeX",
            "copy": "Copy",
            "copied": "Copied",
        },
        "footer": {
            "tagline": "Native biostatistics, curve fitting, and scientific graphing written in Rust.",
            "trademark": "GraphPad Prism is a registered trademark of GraphPad Software, LLC. Variance is an independent open-source project with no affiliation with GraphPad Software.",
            "cols": [
                ("Download", [("Online version", "app"), ("All platforms", "download"), ("Linux guide", "linux"), ("Prism import", "prism"), ("Validation", "validation")]),
                ("Documentation", [("Guide home", "guide"), ("Getting started", "guide/01-getting-started"), ("Curve fitting", "guide/17-curve-fitting"), ("Choosing a test", "guide/11-choosing-a-test")]),
                ("Project", [("GitHub", REPO_URL), ("Releases", LATEST_RELEASE_URL), ("Issues", ISSUES_URL), ("Zenodo DOI", "https://doi.org/10.5281/zenodo.24693963")]),
            ],
        },
        "download_page": {
            "title": "Download Variance | Windows, macOS and Linux",
            "desc": "Direct downloads for Variance on Windows (x64), macOS (Apple Silicon and Intel), and Linux (x64) with SHA-256 checksums.",
            "h1": "Download Variance v{version}",
            "lead": "Prebuilt standalone packages for Windows, macOS, and Linux. Every release includes SHA256SUMS.txt and third-party license notices.",
            "detected_badge": "This device",
            "all_releases": "All releases on GitHub",
            "nightly_note": "Development builds from main are published for 7 days under GitHub Actions › Release builds.",
            "checksums_title": "Verify checksums (SHA-256)",
            "source_title": "Build from source",
            "source_note": "Requires Rust stable 1.89+ (edition 2024). On Linux, install X11/Wayland development libraries and xdg-desktop-portal.",
        },
        "validation_page": {
            "title": "Validation against R, NIST StRD and Python | Variance",
            "desc": "See how Variance compares its results with R, NIST certified datasets and exported NumPy/SciPy scripts, with agreement and coverage by analysis.",
            "h1": "Validation against R, NIST StRD and Python",
            "lead": "Two independent suites check Variance continuously: a differential validation bench against R and certified NIST StRD datasets, and an execution suite running every exported Python (NumPy/SciPy) script.",
            "tab_r": "R & NIST StRD ({n} entries)",
            "tab_py": "Python NumPy/SciPy ({n} analyses)",
            "filter_placeholder": "Filter analyses...",
            "tolerances_title": "Numerical tolerances",
            "tolerances": [
                ("1e-9 relative", "Closed-form formulas (means, sums of squares, F/t statistics, exact probabilities)."),
                ("1e-6 relative", "Numerical integration and iterative solvers (studentized range, multivariate t, REML mixed models)."),
                ("1e-5 relative", "Nonlinear regression parameters, standard errors, and profile-likelihood confidence intervals."),
                ("80 defects fixed", "Tolerances are never loosened. Every defect uncovered by the bench is logged in DISCREPANCIES.md with a regression test."),
            ],
            "raw_links_title": "Full reports in repository",
        },
        "prism_page": {
            "title": "Opening .pzfx and .prism files | Variance",
            "desc": "Open .prism, .prismt, and .pzfx files natively on Windows, macOS, and Linux in Variance, rebuild analyses, and verify results in R or Python.",
            "h1": "Coming from GraphPad Prism",
            "lead": "Open .prism, .prismt, and .pzfx files directly in Variance to transfer your data tables, exclusions, info sheets, and best-effort linked graphs, then check any rebuilt analysis in R or Python.",
            "transfer_title": "What transfers from each format",
            "transfer_rows": [
                (".prism / .prismt", "Data tables (replicates, subcolumn titles, dates, elapsed times, exclusions, categorical levels), info sheets (notes & constants), and best-effort linked graph sheets (type, titles, orientation, legend, axes).", "Prism analyses, results sheets, and page layouts stay untouched in the source file. An import summary lists every transferred or skipped sheet."),
                (".pzfx XML", "Data tables (values, titles, subcolumn titles, dates/elapsed times, exclusions, categorical levels) and info sheets (notes & constants).", "Analyses, results, graphs, and layouts stay in the source file. Save as native .var once reviewed."),
                ("CSV / Excel / ODS", "Single or multi-worksheet import with live preview, dot or comma decimals, filters, unstacking, and optional live links.", "Drag-and-drop onto the Variance window or use File › Import Data."),
            ],
            "commands_title": "Command equivalents",
            "commands": [
                ("Column / Grouped table", "Sheet › New Table -> One factor or Two factors"),
                ("XY table with replicates", "Sheet › New Table -> XY (replicates in adjacent subcolumns)"),
                ("Exclude / include values", "Edit › Exclude or Include Values (Ctrl+Shift+D)"),
                ("Run an analysis", "Click Analyze above any data table grid"),
                ("Change analysis settings", "Results sheet -> Settings (Ctrl+Shift+A)"),
                ("Multi-panel figure layout", "Sheet › New Layout -> Arrange Graphs + 9 journal presets"),
                ("Verify results independently", "Click Check in R or Check in Python on the results sheet"),
            ],
            "cta_guide": "Read Chapter 07: Coming from GraphPad Prism",
        },
        "linux_page": {
            "title": "Variance on Linux | Biostatistics and curve fitting",
            "desc": "Native open-source biostatistics, nonlinear regression, and scientific graphing on Linux (X11 and Wayland), written in pure Rust.",
            "h1": "Variance on Linux",
            "lead": "Native Rust binary supporting Wayland and X11, bundled with a desktop launcher and headless variance-cli for scripts and pipelines.",
            "highlights": [
                ("Native Wayland and X11", "No Electron, no JVM, no Wine. Fast startup and native file dialogs through xdg-desktop-portal."),
                ("Desktop launcher included", "Extract the tarball and run ./install.sh to install variance, variance-cli, icon, and variance.desktop into ~/.local."),
                ("Headless variance-cli", "Recalculate .var projects, run .vrs scripts, convert .pzfx files, and export PDF/SVG/TIFF figures from a terminal or SSH."),
                ("System R and Python", "Check in R and Check in Python call your installed Rscript or Python (NumPy/SciPy) directly."),
            ],
            "install_title": "Quick install",
            "build_title": "Build from source",
        },
        "guide_ui": {
            "title": "Variance Guide | User guide and statistics tutorial",
            "desc": "Complete 20-chapter bilingual user guide and statistics tutorial for Variance: formulas, assumptions, worked examples, and pitfalls.",
            "h1": "Variance Guide",
            "lead": "User guide and statistics tutorial: assumptions of every analysis, exact formulas, degrees of freedom, worked examples, and pitfalls to avoid.",
            "part1_name": "User guide",
            "part1_blurb": "The application task by task: tables, graphs, layouts, import, export, and transition from Prism.",
            "part2_name": "Statistics tutorial",
            "part2_blurb": "Every analysis: when to use it, assumptions, formulas, worked examples, and pitfalls.",
            "search_placeholder": "Search 20 chapters...",
            "search_hint": "Type at least 2 characters to search the guide.",
            "search_empty": "No matching passages found.",
            "search_results": "{n} matching passages",
            "chapter_label": "Chapter",
            "min_read": "{m} min read",
            "sections_count": "{n} sections",
            "on_this_page": "In this chapter",
            "prev": "Previous",
            "next": "Next",
            "home_link": "Guide home",
            "toc_toggle": "Chapters",
            "chapters_count": "{n} chapters",
            "hours_reading": "~{h} h reading",
            "bilingual_badge": "English / Français",
            "start_user_guide": "Open user guide",
            "start_stats": "Open statistics tutorial",
        },
    },
    "fr": {
        "lang_code": "fr",
        "site_title": "Variance | Biostatistiques, ajustement de courbes et graphiques scientifiques",
        "site_desc": (
            "Application de bureau libre écrite en Rust pour les biostatistiques, la régression "
            "non linéaire et les graphiques scientifiques. Validée contre R et NIST StRD, avec "
            "vérification en 1 clic dans R et Python sur les 61 analyses."
        ),
        "nav": {
            "home": "Présentation",
            "download": "Télécharger",
            "validation": "Validation",
            "prism": "Import Prism",
            "linux": "Linux",
            "guide": "Guide",
        },
        "try": {
            "nav": "Essayer en ligne",
            "cta": "Essayer dans le navigateur",
            "note": "Rien à installer, aucun compte. Un projet de démonstration s'ouvre, et vos données restent sur votre ordinateur.",
            "small_screen": "Conçu pour un ordinateur : l'écran d'un téléphone est trop petit.",
            "launch": "Lancer Variance ici",
            "launch_sub": "La vraie application, sur son projet de démonstration",
            "fullscreen": "Plein écran",
            "close": "Fermer l'application",
            "frame_title": "Variance en marche dans cette page",
            "live_caption": "Variance tourne dans cette page : changez une valeur dans une table, les résultats et les graphes suivent.",
            "sec_title": "Toute l'application dans un onglet",
            "sec_lead": (
                "Le même code Rust que la version de bureau, compilé en WebAssembly. Tout est calculé "
                "sur votre ordinateur : il n'y a pas de serveur derrière, et aucun fichier ne quitte "
                "la page. La première visite télécharge environ 6 Mo."
            ),
            "web_title": "Disponible dans le navigateur",
            "web_items": [
                "Tous les types de tables, analyses, équations et graphes de Variance",
                "Vos fichiers : projets .var, Excel, CSV, .prism et .pzfx, ouverts ou déposés sur la page",
                "Les cellules collées depuis un tableur",
                "Les figures enregistrées en PDF, SVG, PNG, Word ou PowerPoint",
                "Les projets enregistrés en .var, pour continuer dans la version de bureau",
            ],
            "desk_title": "Ce que la version de bureau ajoute",
            "desk_items": [
                "La vérification dans R et dans Python en un clic (le navigateur enregistre le script, à lancer vous-même)",
                "Les sauvegardes automatiques, et les préférences gardées d'une session à l'autre",
                "Les graphes copiés directement dans Word ou PowerPoint, et l'impression",
                "Les fichiers liés à une table, réimportés quand ils changent",
                "La ligne de commande variance-cli, pour les traitements par lot",
            ],
            "strip_dl": "Envie de voir avant d'installer ? Variance fonctionne aussi dans votre navigateur.",
            "strip_prism": "Voyez tout de suite votre fichier Prism dans Variance : ouvrez la version en ligne et déposez-le dessus. Il reste sur votre ordinateur.",
        },
        "theme_toggle": "Changer de thème clair / sombre",
        "menu_toggle": "Menu",
        "hero": {
            "title": "Biostatistiques, ajustement de courbes et figures publiables.",
            "subtitle": (
                "Comparez des marqueurs diagnostiques avec le test de DeLong, évaluez la fiabilité "
                "d’un questionnaire ou ajustez une corrélation sur l’âge. Explorez 61 analyses "
                "liées et 44 jeux d’exemple sur votre ordinateur ou dans votre navigateur."
            ),
            "meta": "v{version} · GPL-3.0+ · Windows, macOS & Linux · Hors ligne, zéro télémétrie",
            "demo_play": "Voir l'aperçu animé (21 s)",
            "demo_stop": "Revenir à la capture fixe",
            "all_downloads": "Empreintes SHA-256 et compilation",
            "caption": "Mise en page à quatre graphes dans Variance (projet de démonstration intégré). Tables, courbes, crochets et planches se mettent à jour ensemble.",
            "dl_win": "Windows (.exe)",
            "dl_mac_arm": "macOS Apple Silicon (.dmg)",
            "dl_mac_x64": "macOS Intel (.dmg)",
            "dl_linux": "Linux x64 (.tar.gz)",
            "dl_win_zip": "Windows .zip (+ CLI)",
            "dl_primary_win": "Télécharger pour Windows",
            "dl_primary_mac": "Télécharger pour macOS (Apple Silicon)",
            "dl_primary_lin": "Télécharger pour Linux (x64)",
            "dl_primary_default": "Télécharger Variance",
        },
        "tables_sec": {
            "title": "Des tables pensées pour la statistique",
            "lead": (
                "Huit types de tables correspondent au plan expérimental préparé : XY, Un facteur, "
                "Deux facteurs, Contingence, Survie, Proportions, Multivariable et Emboîté. Les "
                "réplicats se saisissent en sous-colonnes, ou directement en moyenne et SD/SEM. "
                "Les valeurs exclues restent visibles sans entrer dans les calculs."
            ),
            "caption": "Table XY en triplicats avec l'Inspecteur à droite et le navigateur de feuilles liées à gauche.",
            "items": [
                ("Import souple", "CSV, TSV, Excel/ODS simple ou multi-feuilles (.xlsx, .xls, .xlsb, .ods), XML, .pzfx et .prism/.prismt par glisser-déposer avec aperçu."),
                ("44 jeux d'exemple", "Jeux de données prêts à l'emploi sur les 8 types de tables, correspondant aux exemples pas à pas du guide."),
                ("Édition non destructive", "Exclusion de cellules sans suppression, mise en forme par point et annulation multi-niveaux sur toute la famille de feuilles."),
            ],
        },
        "verify_sec": {
            "title": "Vérifier un résultat dans R ou Python",
            "lead": (
                "Chaque feuille de résultats (sur l'ensemble des 61 analyses) propose les boutons "
                "Vérifier dans R et Vérifier dans Python (NumPy/SciPy), ainsi que Copier les "
                "méthodes pour générer un paragraphe statistique prêt pour un article. Le script "
                "s'exécute directement dans Variance ou s'enregistre avec son CSV pour les annexes."
            ),
            "img_caption": "Feuille de résultats ANOVA à un facteur : F, P, R², tests de Brown-Forsythe et Bartlett, comparaisons multiples, résumé narratif, Copy Methods, Check in R et Check in Python.",
            "tabs": [
                ("output", "Comparaison"),
                ("r", "Script R"),
                ("python", "Python (NumPy/SciPy)"),
            ],
            "validation_summary": (
                "La campagne publiée (graine {r_seed}) compte {r_comparisons} comparaisons avec "
                "R {r_version} et les jeux certifiés du NIST ({r_quantities} valeurs). Le bilan "
                "Python porte sur {py_scripts} scripts exécutés indépendamment."
            ),
            "validation_link": "Voir les tableaux complets R et Python",
        },
        "figures_sec": {
            "title": "Des graphes et mises en page prêts à publier",
            "lead": (
                "48 types de graphes sur les 8 familles de tables, dont les SuperPlots et "
                "raincloud plots natifs. L'affichage écran et les exports partagent la même "
                "DisplayList et les métriques de polices PDF pour un rendu identique à l'impression."
            ),
            "plates": [
                ("graphe-dose-reponse.png", "Régression non linéaire", "Courbes 4PL ajustées, barres d'erreur et bandes de confiance 95 %."),
                ("graphe-comparaisons.png", "Comparaisons de groupes", "Nuage de points, moyenne ± SEM et crochets de Tukey déplaçables."),
                ("graphe-survie.png", "Survie de Kaplan-Meier", "Courbes en escalier, censures et tableau des effectifs à risque."),
                ("graphe-bulles.png", "Graphe à bulles", "Couleur, taille et ellipses de confiance par groupe."),
                ("graphe-barres-erreurs.png", "Barres groupées", "Barres côte à côte avec moyenne ± SD."),
                ("graphe-anneau.png", "Parts d'un tout", "Graphe en anneau avec pourcentages."),
            ],
            "presets_label": "Préréglages de revues (1 clic)",
            "exports_label": "Formats d'export",
            "exports_val": "PDF, SVG, EPS, EMF, WMF, PNG, JPEG, TIFF (RGB et CMYK LZW), BMP, PCX, export natif .docx (Word) et .pptx (PowerPoint), copie EMF vectoriel + PNG 300 dpi sous Windows.",
        },
        "nonlin_sec": {
            "title": "Régression non linéaire et 61 analyses liées",
            "lead": (
                "Ajustez l'une des 104 équations intégrées réparties en 15 familles (dose-réponse, "
                "liaison, cinétique enzymatique, croissance, exponentielles, pics, radiobiologie, "
                "courbes étalons) ou écrivez vos propres équations explicites, implicites ou "
                "différentielles (EDO) enregistrées dans le projet. Si vous hésitez, l'aide « Quel test "
                "choisir ? » pose quatre questions au plus, dit pourquoi une analyse convient et "
                "l'ouvre déjà réglée."
            ),
            "cap_left": "Bibliothèque de 104 équations avec recherche, ajustement global à paramètres partagés, contraintes, pondération (1/Y²), méthode robuste/ROUT et comparaison AICc / F.",
            "cap_right": "Paramètres ajustés, erreurs types, intervalles de confiance asymétriques par profil de vraisemblance, EC50, R² et AICc.",
            "families": [
                ("Comparer des groupes", "Tests t (Student, Welch, apparié), Mann-Whitney, Wilcoxon, tests à un échantillon, ANOVA à 1, 2 et 3 facteurs (ordinaire, mesures répétées, modèles mixtes REML avec pentes aléatoires / AR(1) / covariance non structurée, Welch/Brown-Forsythe, Kruskal-Wallis, Friedman), test t et ANOVA emboîtés, tests t ligne par ligne, contingence (Fisher/chi-deux), McNemar, Q de Cochran, tables 2×2 stratifiées (CMH et Breslow-Day), tendance de Jonckheere-Terpstra, ANCOVA, équivalence et non-infériorité."),
                ("Accord et diagnostic", "Kappas de Cohen et de Fleiss, ICC, concordance de Lin, Bland-Altman, alpha de Cronbach, oméga de McDonald, courbes ROC et comparaison de DeLong."),
                ("Courbes et régression", "Régression non linéaire, interpolation sur courbe étalon, régressions linéaire, logistique, de Poisson et binomiale négative (simples et multiples), régressions de Deming et de Passing-Bablok, modèle de Cox (résidus de Schoenfeld), splines et LOWESS, tracé de fonctions."),
                ("Décrire et explorer", "Statistiques descriptives, résumés par ligne, corrélations de Pearson, de Spearman, de Kendall et corrélation partielle, distribution de fréquences, tests de normalité, observé vs attendu, lissage, dérivée et intégrale, aire sous la courbe (AUC), ACP, P multiples (FDR)."),
                ("Préparer les données", "Transformations et échelles de concentrations, normalisation, soustraction de ligne de base et calcul entre colonnes, éclaircissement, transposition, part du total, détection d'aberrants (ROUT/Grubbs), remise en forme, filtrage et calcul de variables."),
                ("Survie, groupements et simulation", "Courbes de Kaplan-Meier, tests du log-rank et Gehan-Breslow-Wilcoxon, rapports de risques, classification hiérarchique (dendrogrammes), k-moyennes, tables aléatoires et simulations de Monte Carlo."),
            ],
        },
        "direct_dl": {
            "title": "Télécharger Variance v{version}",
            "lead": "Paquets autonomes prêts à lancer, sans rien d'autre à installer. Aucun compte, aucune clé de licence et aucune connexion réseau automatique.",
            "more_link": "Vérification SHA-256, premier lancement macOS et compilation",
        },
        "extras_sec": {
            "prism_title": "Ouvrir des fichiers GraphPad Prism",
            "prism_text": (
                "Ouvrez ou glissez-déposez un fichier .prism, .prismt ou .pzfx pour importer vos "
                "tables de données (réplicats, titres de sous-colonnes, dates, durées, exclusions, "
                "niveaux catégoriels), feuilles d'informations et graphes liés au mieux. Un bilan "
                "récapitule tout ce qui a été repris ou ignoré."
            ),
            "prism_link": "Guide de transition Prism",
            "cli_title": "Traitement par lot avec variance-cli",
            "cli_text": (
                "Chaque archive inclut variance-cli pour recalculer des projets .var, convertir "
                "des fichiers .pzfx, exécuter des scripts .vrs et exporter des figures depuis le terminal."
            ),
            "cite_title": "Logiciel libre (GPL-3.0+) et citation",
            "cite_text": (
                "Variance est un logiciel libre sous licence GNU GPL v3.0 ou ultérieure, avec "
                "unsafe interdit sur tout le code Rust. Citez-le via le DOI conceptuel Zenodo "
                "({doi}) ou le fichier CITATION.cff."
            ),
            "copy_bibtex": "Copier le BibTeX",
            "copy": "Copier",
            "copied": "Copié",
        },
        "footer": {
            "tagline": "Biostatistiques, ajustement de courbes et graphiques scientifiques en Rust.",
            "trademark": "GraphPad Prism est une marque déposée de GraphPad Software, LLC. Variance est un projet open-source indépendant sans affiliation avec GraphPad Software.",
            "cols": [
                ("Téléchargement", [("Version en ligne", "app"), ("Toutes les plateformes", "download"), ("Guide Linux", "linux"), ("Import Prism", "prism"), ("Validation", "validation")]),
                ("Documentation", [("Accueil du guide", "guide"), ("Premiers pas", "guide/01-getting-started"), ("Ajustement de courbes", "guide/17-curve-fitting"), ("Choisir une analyse", "guide/11-choosing-a-test")]),
                ("Projet", [("GitHub", REPO_URL), ("Versions", LATEST_RELEASE_URL), ("Signaler un bug", ISSUES_URL), ("DOI Zenodo", "https://doi.org/10.5281/zenodo.24693963")]),
            ],
        },
        "download_page": {
            "title": "Télécharger Variance | Windows, macOS et Linux",
            "desc": "Téléchargements directs de Variance pour Windows (x64), macOS (Apple Silicon et Intel) et Linux (x64) avec empreintes SHA-256.",
            "h1": "Télécharger Variance v{version}",
            "lead": "Binaires autonomes prêts à l'emploi pour Windows, macOS et Linux. Chaque version inclut SHA256SUMS.txt et les licences tierces.",
            "detected_badge": "Cet appareil",
            "all_releases": "Toutes les versions sur GitHub",
            "nightly_note": "Des builds de développement issus de main sont disponibles 7 jours dans GitHub Actions › Release builds.",
            "checksums_title": "Vérifier les empreintes (SHA-256)",
            "source_title": "Compiler depuis les sources",
            "source_note": "Nécessite Rust stable 1.89+ (édition 2024). Sous Linux, installez les bibliothèques X11/Wayland de développement et xdg-desktop-portal.",
        },
        "validation_page": {
            "title": "Validation contre R, NIST StRD et Python | Variance",
            "desc": "Retrouvez les résultats des comparaisons avec R, les jeux certifiés du NIST et les scripts NumPy/SciPy exportés, analyse par analyse.",
            "h1": "Validation contre R, NIST StRD et Python",
            "lead": "Deux bancs indépendants contrôlent Variance en continu : une suite de validation différentielle contre R et les jeux certifiés NIST StRD, et l'exécution complète des scripts Python (NumPy/SciPy) exportés.",
            "tab_r": "R et NIST StRD ({n} entrées)",
            "tab_py": "Python NumPy/SciPy ({n} analyses)",
            "filter_placeholder": "Filtrer les analyses...",
            "tolerances_title": "Tolérances numériques",
            "tolerances": [
                ("1e-9 relatif", "Formules fermées (moyennes, sommes des carrés, statistiques F/t, probabilités exactes)."),
                ("1e-6 relatif", "Intégration numérique et solveurs itératifs (étendue studentisée, loi t multivariée, modèles mixtes REML)."),
                ("1e-5 relatif", "Paramètres de régression non linéaire, erreurs types et intervalles par profil de vraisemblance."),
                ("80 défauts corrigés", "Les tolérances ne sont jamais relâchées. Chaque écart détecté est consigné dans DISCREPANCIES.md avec un test de régression."),
            ],
            "raw_links_title": "Rapports complets dans le dépôt",
        },
        "prism_page": {
            "title": "Ouvrir des fichiers .pzfx et .prism | Variance",
            "desc": "Ouvrez vos fichiers .prism, .prismt et .pzfx nativement sous Windows, macOS et Linux dans Variance, reconstruisez vos analyses et vérifiez-les dans R ou Python.",
            "h1": "Venir de GraphPad Prism",
            "lead": "Ouvrez vos fichiers .prism, .prismt et .pzfx directement dans Variance pour reprendre tables de données, exclusions, feuilles d'informations et graphes liés au mieux, puis vérifiez chaque analyse dans R ou Python.",
            "transfer_title": "Ce qui est importé selon le format",
            "transfer_rows": [
                (".prism / .prismt", "Tables de données (réplicats, titres de sous-colonnes, dates, durées, exclusions, niveaux catégoriels), feuilles d'informations (notes et constantes) et import au mieux des graphes liés (type, titres, orientation, légende, axes).", "Les analyses, feuilles de résultats et mises en page Prism restent intactes dans le fichier source. Un bilan liste chaque feuille reprise ou ignorée."),
                (".pzfx (XML)", "Tables de données (valeurs, titres, sous-colonnes, dates/durées, exclusions, catégories) et feuilles d'informations (notes et constantes).", "Les analyses, résultats, graphes et mises en page restent dans le fichier source. Enregistrez ensuite en .var."),
                ("CSV / Excel / ODS", "Import simple ou multi-feuilles avec aperçu en direct, point ou virgule décimale, filtres, dépivotage et liens optionnels.", "Glissez-déposez sur la fenêtre de Variance ou passez par Fichier › Importer des données."),
            ],
            "commands_title": "Équivalences des commandes",
            "commands": [
                ("Table Column / Grouped", "Feuille › Nouvelle table -> Un facteur ou Deux facteurs"),
                ("Table XY avec réplicats", "Feuille › Nouvelle table -> XY (réplicats en sous-colonnes)"),
                ("Exclure / réinclure une valeur", "Édition › Exclure ou inclure des valeurs (Ctrl+Maj+D)"),
                ("Lancer une analyse", "Cliquer sur Analyser au-dessus de la table"),
                ("Modifier une analyse", "Feuille de résultats -> Paramètres (Ctrl+Maj+A)"),
                ("Planche multi-graphes", "Feuille › Nouvelle mise en page -> Disposer des graphes + 9 préréglages revues"),
                ("Vérifier un résultat", "Cliquer sur Vérifier dans R ou Vérifier dans Python sur la feuille de résultats"),
            ],
            "cta_guide": "Lire le chapitre 07 : Vous venez de GraphPad Prism ?",
        },
        "linux_page": {
            "title": "Variance sur Linux | Biostatistiques et ajustement de courbes",
            "desc": "Application libre native de biostatistiques, régression non linéaire et graphiques scientifiques pour Linux (X11 et Wayland), écrite en Rust.",
            "h1": "Variance sur Linux",
            "lead": "Binaire Rust natif compatible Wayland et X11, livré avec un lanceur bureau et l'outil en ligne de commande variance-cli.",
            "highlights": [
                ("Wayland et X11 natifs", "Ni Electron, ni JVM, ni Wine. Lancement instantané et dialogues système via xdg-desktop-portal."),
                ("Lanceur bureau inclus", "Décompressez l'archive et lancez ./install.sh pour installer variance, variance-cli, l'icône et variance.desktop dans ~/.local."),
                ("CLI headless variance-cli", "Recalculez des projets .var, exécutez des scripts .vrs, convertissez des .pzfx et exportez des figures PDF/SVG/TIFF depuis un terminal ou en SSH."),
                ("R et Python du système", "Vérifier dans R et Vérifier dans Python appellent directement votre Rscript ou Python (NumPy/SciPy)."),
            ],
            "install_title": "Installation rapide",
            "build_title": "Compiler depuis les sources",
        },
        "guide_ui": {
            "title": "Guide de Variance | Manuel utilisateur et tutoriel de statistiques",
            "desc": "Guide complet bilingue en 20 chapitres pour Variance : formules, hypothèses, exemples calculés et pièges à éviter.",
            "h1": "Guide de Variance",
            "lead": "Manuel utilisateur et tutoriel de statistiques : hypothèses de chaque analyse, formules exactes, degrés de liberté, exemples pas à pas et pièges à éviter.",
            "part1_name": "Guide de l'utilisateur",
            "part1_blurb": "Le logiciel tâche par tâche : tables, graphes, mises en page, import, export et transition depuis Prism.",
            "part2_name": "Tutoriel de statistiques",
            "part2_blurb": "Chaque analyse : quand l'utiliser, hypothèses, formules, exemples calculés et pièges.",
            "search_placeholder": "Rechercher dans le guide...",
            "search_hint": "Tapez au moins 2 caractères pour rechercher dans le guide.",
            "search_empty": "Aucun passage trouvé.",
            "search_results": "{n} passages trouvés",
            "chapter_label": "Chapitre",
            "min_read": "{m} min de lecture",
            "sections_count": "{n} sections",
            "on_this_page": "Dans ce chapitre",
            "prev": "Précédent",
            "next": "Suivant",
            "home_link": "Accueil du guide",
            "toc_toggle": "Chapitres",
            "chapters_count": "{n} chapitres",
            "hours_reading": "~{h} h de lecture",
            "bilingual_badge": "Français / English",
            "start_user_guide": "Lire le guide utilisateur",
            "start_stats": "Ouvrir le tutoriel de statistiques",
        },
    },
}
