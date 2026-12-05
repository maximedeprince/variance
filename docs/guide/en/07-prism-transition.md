# Coming from GraphPad Prism?

Use this guide to move your data, find familiar commands, and check a rebuilt analysis in Variance.

## Find your usual commands

| What you want to do | Where to do it in Variance |
|---|---|
| Create a Column or Grouped table | Under **Sheet › New Table…**, choose **One factor** for one group per column or **Two factors** for conditions arranged in rows and columns. |
| Create an XY table | Choose **XY**, then select the X and Y formats. Use one row per X value and place replicate Y values in adjacent subcolumns of the same data set. |
| Enter counts or survival data | Choose **Contingency** for counts by group and outcome. Choose **Survival** for a time and event indicator per subject (1 = event, 0 = censored). |
| Exclude or restore a value | Select the numeric cells and choose **Edit › Exclude or Include Values** (Ctrl+Shift+D). An excluded number stays visible with an asterisk and is omitted from analyses and graphs. |
| Change a table’s type after import | Open the table and click **Format Table…** above the grid (or use the right-hand Inspector), then pick the new **Table type** (for example switching an **XY** table with an empty X column to **Two factors** without retyping). |
| Plot imported tables | Click **Create Graphs…** (or **New Graph…** for a single table) in the import summary, **Sheet › Graphs for Tables…**, or **Graph** above any table grid. Variance suggests a graph type for each table without generating unwanted graphs automatically. |
| Run an analysis | Open the source table and click **Analyze…** above the grid. Choose the analysis, check the selected data sets and settings, then click **OK**. |
| Change an analysis you already ran | Open its **Results** sheet and click **Settings…** (Ctrl+Shift+A). Use **Format › Analyzed Data…** to change the data sets included. |
| Format axes | Double-click an axis to open its tab in **Format Axes**. Turn off automatic range and tick spacing to enter your own limits or interval. |
| Assemble a multi-panel figure | Create the graphs first. Choose **Sheet › New Layout…**, select your graphs in **Arrange Graphs on a Layout**, then adjust their placement on the page. |

[Read more about data table formats](03-data-tables.md)

## Transfer your data

| Source | Steps | What to check |
|---|---|---|
| **.prism** / **.prismt** file | Use **File › Open…** (or drag and drop the file onto Variance) to open all supported data tables, info sheets, and best-effort linked graph sheets in an untitled project, or **File › Import Data…** / **File › Add Sheets from a File…** to pick only specific sheets to add to the open project. | Review the import summary (which reports any skipped table or unlinked/unsupported graph), verify values, titles, subcolumns, exclusions, and imported graph types/axes (type, titles, orientation, legend, axis titles/scales/ranges), then save as **.var**. Prism analyses, results, and layouts stay in the source file. |
| **.pzfx** exchange file | Use **File › Open…** (or drag and drop) to create a project from the imported tables and info sheets, or **File › Import Data…** / **File › Add Sheets from a File…** to pick specific sheets to add to the open project. | Review the import summary, check values, titles, subcolumn titles, dates/elapsed times, categorical levels, exclusions, notes and constants, then save as **.var**. Prism analyses, results, graphs and layouts stay in the source file. |
| **CSV** exported from Prism | Export a data table and import it via **File › Import Data…**, then check the preview under **View** and set the destination under **Placement**. | A CSV carries values and any labels included in the export. Check which row is the header and how the columns map to X, row labels and replicates. |
| **Excel** clipboard | Copy the cells in Excel. Click the first destination cell in Variance, then paste with Ctrl+V or use **Edit › Paste Special…** (Ctrl+Shift+V) to review titles, delimiter and missing values. | Include headers only if you intend to import them. Check that empty cells and replicate positions are preserved. |

If a specific `.prism` table uses a legacy or unrecognised column encoding (such as legacy categorical IDs), the import summary lists it; export that table from Prism as CSV or `.pzfx`. Before comparing results from the two projects, check the selected groups, missing values and exclusions, and match the test options.

[Read the import and export guide](06-import-export-print.md)

## Verify the analysis

- **Save a .var project.** Variance stores the editable project in a ZIP archive with JSON. Keep the source file alongside it if you need to refer back to the original project.
- **Check the statistical settings.** For Mann–Whitney, the results report whether the p-value is exact or approximate. With the normal approximation, **Mann-Whitney: apply continuity correction** controls the correction and is off by default. When comparing p-values, check the method, the number of tails and any ties.
- **Verify in R or Python.** Use **Check in R…** or **Check in Python…** (both cover all 49 analyses; Python uses NumPy/SciPy) on the results sheet to run an independent verification directly inside Variance or save the companion CSV and standalone script. The script reruns the analysis, compares every result against Variance, and records software and package versions (`sessionInfo()` in R; Python/NumPy/SciPy versions in Python).

## Avoid common import and export problems

- **Decimal commas.** Choose **Semicolon** if the file separates fields with semicolons. Within a field, Variance reads `12,5` as a number automatically, with no separate decimal setting for import. Check the preview in **View**.
- **Replicates.** Put repeated Y values for one condition in subcolumns of the same data set. Create a separate data set for a different condition. Use the mean and error format only if the input is already summarized.
- **Exporting figures.** With the graph or layout open, use **File › Export › This Sheet…** and select PDF or SVG when the destination accepts vector figures. Verify fonts and sizing in the exported file.

---

GraphPad Prism is a registered trademark of GraphPad Software. Variance is an independent open-source project with no affiliation with GraphPad Software.
