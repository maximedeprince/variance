# The interface

This chapter tours the main window of Variance: the menu bar and the content of each menu, the ribbon and its groups, the navigator, the sheet area and the zoom, the Inspector, the status bar, sticky notes, the complete list of keyboard shortcuts and the Preferences dialog.

## Overview of the window

From top to bottom and from left to right:

- the **menu bar** (File, Edit, View, Sheet, Analysis, Format, Objects, Tools, Help), with four buttons at its right end: help (F1), light or dark theme, Inspector display and gallery;
- the **ribbon**, a toolbar in eight labeled groups (Project, Edit, Sheets, Analyses, Format, Annotate, Font, Output);
- the **navigator**, left panel, which lists the sheets of the project by section;
- the **sheet area**, in the center, which shows the active sheet (table, notes, results, graph or layout);
- the **Inspector**, right panel, hidden by default, which shows the properties of the active sheet and of the selection;
- the **status bar**, at the bottom, with the navigation between sheets, the position of the cursor, the messages and the zoom.

The navigator and the Inspector are resized by dragging their edge. **View › Ribbon**, **View › Navigator**, **View › Inspector** and **View › Status Bar** show or hide the ribbon, the two panels and the status bar. A check mark (✔) in front of these commands shows that they are displayed.

Every command goes through the same mechanism: a menu item, a ribbon button, a keyboard shortcut or a context-menu item bearing the same name do exactly the same thing. Commands that do not apply to the active sheet are grayed out.

Dialogs open in the middle of the main window; only one is open at a time (opening another replaces the previous one). Most close with **OK**, **Cancel**, **Close** or their close box; some, such as **Table Type and Format**, apply each change at once.

## The menu bar

The menus are always the same, except **Format**, whose content follows the type of the active sheet.

### File

| Command | Shortcut | Role |
|---|---|---|
| **New Project** | Ctrl+N | replaces the project by an empty one and opens the Start window |
| **New Table…** | | Start window: adds a table (and its graph) to the open project |
| **Open…** | Ctrl+O | opens a project (.var), a template (.vart), an XML exchange file (.xml, .pzfx), or supported tables, notes, and linked graphs from a Prism file (.prism, .prismt) |
| **Recent Files** | | the last ten files |
| **Add Sheets from a File…** | | adds the sheets of another project or exchange file to the open project |
| **Save** | Ctrl+S | saves the project |
| **Save As…** | Ctrl+Shift+S | saves under another name |
| **Save Other** | | **Copy of the Project…**, **As a Template…**, **As an Example…**, **Linked Sheets as a Project…**, **Linked Sheets as a Method…**, **Rename File…** |
| **Import Data…** | | imports a text file or a workbook |
| **Export › This Sheet…** | Ctrl+Shift+E | exports the sheet: graphs and layouts as PDF, SVG, EPS, EMF, WMF, PNG, TIFF, JPEG, BMP or PCX; tables and results as CSV, text, XML or HTML, through the **Export Table** window; notes as text, PDF or Word |
| **Export › All Graphs…**, **All Layouts…** | | exports every graph (or every layout) as PDF files, into a folder |
| **Export › To PowerPoint**, **To Word** | Ctrl+Shift+P, Ctrl+Shift+W | creates a .pptx presentation or a .docx document with the active sheet |
| **Email** | | **Project**, **Linked Sheets** or **Current Sheet**: prepares an e-mail message |
| **Print…** | Ctrl+P | **Print** dialog: what to print, printer or PDF file |
| **Print to PDF…** | | the same dialog, set to a PDF file |
| **Printer…** | | settings of the system printer |
| **Close** | Ctrl+W | closes the project (Ctrl+F4 too) |
| **Close All** | | closes the project (a single project is open at a time) |
| **Quit** | Ctrl+Q | quits Variance |

Saving, opening and templates are described in the "Getting started" chapter; import, export, printing and Office documents in the "Import, export, print" chapter.

### Edit

| Command | Shortcut | Role |
|---|---|---|
| **Undo** (followed by the name of the operation) | Ctrl+Z | undoes the last operation |
| **Redo** (followed by the name of the operation) | Ctrl+Y | redoes the operation undone |
| **Cut**, **Copy**, **Paste** | Ctrl+X, Ctrl+C, Ctrl+V | clipboard: cells of a table, objects of a graph or layout, text of notes; **Copy** also copies the tab shown of a results sheet |
| **Paste Transposed** | | pastes swapping rows and columns (tables, constants of notes) |
| **Paste Special…** | Ctrl+Shift+V | pastes into a table with options (separator, titles, rows to skip…) |
| **Select › All**, **Column**, **Row** | Ctrl+A, Ctrl+Space, Shift+Space | selection in a table (**All** also selects every object of a graph or layout) |
| **Find…** | Ctrl+F | finds a text or a value in the whole project |
| **Exclude or Include Values** | Ctrl+Shift+D | excludes or includes again the selected values (tables, output tables of results) |
| **Clear** | Del | clears the selection |
| **Rows and Columns** | | **Insert Rows or Columns…**, **Delete Rows or Columns…**, **Fill with a Series…** (arithmetic or geometric series), **Sort by X**, **Sort by Row Label**, **Reverse Rows**, **Column Names…** (titles of the X column, of the data sets and of the subcolumns), **Add a Subcolumn**, **Remove Data Set** |

The **Find** dialog searches the names of the sheets, the titles of data sets and rows, the values of cells, the notes, the texts of graphs and the results. Type the text, then **Find** or Enter; "N result(s)" gives the number of results, each a link. A click opens the sheet; for a cell of a table, the cursor goes to it.

### View

| Command | Shortcut | Role |
|---|---|---|
| **Theme › Light**, **Dark**, **Same as System** | | light theme, dark theme, or that of the system |
| **Language › System (auto)**, **English**, **Français** | | switches the interface language live without restarting |
| **Zoom › Zoom In**, **Zoom Out** | Ctrl+= (or Ctrl++), Ctrl+- | zoom by steps of 25% |
| **Zoom › Actual Size (100%)** | Ctrl+0 | zoom 100% |
| **Zoom › Fit Page** | | sets the zoom to see the whole page of the graph or layout |
| **Zoom › 10%** to **1000%** | | fixed zoom (10, 50, 75, 150, 200, 400, 600, 800 or 1000%) |
| **Single Sheet** / **Gallery** | | display of the sheet or gallery of thumbnails of the section |
| **Split View** | | **One Sheet**, **Two Sheets, One Above the Other**, **Two Sheets Side by Side** |
| **Ribbon**, **Navigator**, **Inspector**, **Status Bar** | | show or hide these parts of the window |
| **Rulers**, **Grid** | | rulers and alignment grid around graphs and layouts |
| **Row Labels** | | shows or hides the row labels column of tables |
| **Go To** | Alt+1 to Alt+5 | goes to the first sheet of **Tables**, **Notes**, **Results**, **Graphs** or **Layouts**; **Previous Sheet** (Ctrl+PgUp), **Next Sheet** (Ctrl+PgDn), then the list of every sheet |
| **Results Tab** | Ctrl+1 to Ctrl+3 for the first three | tabs of the active results sheet |
| **Show Hidden Warnings Again** | | shows again the alerts you chose not to see |

In split view, the first pane shows the active sheet; the second has its own "Choose a sheet" list (every sheet of the project) and a ✖ button ("Back to a single sheet"). Only the active sheet can be edited: the second pane is for viewing, for example the table while you work on its graph.

### Sheet

| Command | Shortcut | Role |
|---|---|---|
| **New Table…** | | Start window: new table and its graph |
| **New Table, No Graph…** | | the same window, with **Also draw its graph** unchecked |
| **New Notes** | | new notes sheet ("Project notes") |
| **New Analysis…** | | **Choose an Analysis** dialog |
| **New Graph…** | | **New Graph** dialog for the table shown (or that of the graph or results shown) |
| **New Layout…** | | **Arrange Graphs on a Layout** dialog |
| **Duplicate Sheet** | | copies the active sheet |
| **Rename…** | F2 | renames the active sheet |
| **Delete…** | | deletes the active sheet or the selected sheets, after confirmation |
| **Sort Sheets…** | | changes the order of the sheets of a section |
| **Lock Sheet** | | locks or unlocks the active sheet (no recalculation, no editing) |
| **Color Tag** | | color tag of the sheets selected in the navigator |
| **Links Between Sheets…** | | tables linked to a file: update, break the link, linked import |
| **Linked Sheets** | | the commands acting on the linked sheets of the active sheet (below) |

The **Sort Sheets…** dialog shows the sheets of a section (chosen with the tabs at the top) with three buttons per sheet: ⏶ (**Move up**), ⏷ (**Move down**) and ⏫ (**Move to top**).

Linked sheets are a table, its analyses, their graphs, the layouts showing them and the notes attached to the table. The **Sheet › Linked Sheets** submenu acts on those of the active sheet:

- **Gallery of Linked Sheets**: thumbnails of every linked sheet;
- **Duplicate Linked Sheets…** (copies named "Copy of …"), **Copy Linked Sheets with an Empty Table…** (the same analyses and graphs, ready for new data) and **Reuse the Analyses and Graphs of Another Table…** (the analyses and graphs of another table, rebuilt on the active table);
- **Color Tag for All**: one color tag for all the linked sheets;
- **Save as a Project…** (new .var project) and **Save as a Method…** (.vart template of these sheets);
- **Print** (**Print** dialog, set to the linked sheets) and **Email**;
- **Delete Linked Sheets…**: deletes them all after confirmation.

A layout showing graphs of several tables is linked to each of them, but does not link those tables together.

### Analysis

- **Choose an Analysis…**: the dialog for choosing the analysis and the data (see "Getting started").
- **Which Test?**: a few questions lead to the analysis, its settings and the type of table, even when the project has no table yet (see "Choosing an analysis").
- **Recent**: the analyses run recently (eight at most), grayed if they do not apply to the active table.
- One submenu per family, listing its analyses: **Prepare Data**, **Describe and Explore**, **Curves and Regression**, **Compare Groups**, **Agreement and Diagnostics**, **Survival**, **Clusters**, **Simulate**. Choosing an analysis opens its settings directly for the active table (the table shown, that of the graph shown, or the first output table of the results shown). Analyses that do not suit the type of the table are grayed out.
- **Analysis Settings…** (Ctrl+Shift+A): opens again the settings of the analysis shown, or of the analysis whose curve or results the graph shown displays.
- **Recalculate All** (F9): recalculates every analysis of the project.
- **Run Simulation Again** (Shift+F9): draws new random numbers for an analysis of the Simulate family.
- **Custom Equations…**: the equations you wrote for nonlinear regression.

The 61 analyses, family by family:

| Family | Analyses |
|---|---|
| Prepare Data | Transform; Rescale X (Concentrations); Normalize; Thin Out Rows; Baseline Subtraction and Column Arithmetic; Transpose Table; Share of Total; Outlier Detection; Reshape Table; Filter Rows and Compute Variables |
| Describe and Explore | Descriptive Statistics; Per-Row Summary; Correlation; Partial Correlation; Frequency Distribution; Normality Tests; Observed vs. Expected Frequencies; Curve Smoothing, Derivative and Integral; Area Under Curve; Principal Component Analysis (PCA); Multiple P Values (FDR) |
| Curves and Regression | Nonlinear Regression; Standard Curve Interpolation; Simple Linear Regression; Simple Logistic Regression; Smoothing Curve (Spline, LOWESS); Deming Regression; Passing-Bablok Regression; Multiple Linear Regression; Multiple Logistic Regression; Cox Proportional Hazards Regression; Function Curve |
| Compare Groups | Two-Group Comparisons; One-Sample Tests; Equivalence and Non-Inferiority Tests; One-Way ANOVA; Two-Way ANOVA; Three-Way ANOVA; Analysis of Covariance (ANCOVA); Row-by-Row t Tests; Nested t Test; Nested One-way ANOVA; Contingency Table Tests; McNemar's Test (Paired Proportions); Cochran's Q Test (Repeated Proportions); Stratified 2×2 Tables (Cochran-Mantel-Haenszel) |
| Agreement and Diagnostics | Cohen's Kappa (Two Raters); Fleiss' Kappa (Several Raters); Intraclass Correlation (ICC); Lin's Concordance Correlation; Bland-Altman Agreement; Cronbach's Alpha and McDonald's Omega; ROC Curve; Compare ROC Curves (DeLong) |
| Survival | Survival Curves (Kaplan-Meier) |
| Clusters | Hierarchical Clustering; K-means Clustering |
| Simulate | Random XY Data; Random Groups; Random 2×2 Table; Monte Carlo Simulation |

The "Data tables" chapter tells which analyses suit each type of table; the statistics tutorial describes each of them.

### Format

The Format menu gathers the formatting of the active sheet; its content depends on the type of sheet. Without an active sheet, it shows "Select a sheet".

On a **data table**:

- **Table Type and Format…**: table type, X and Y formats, replicates, rows, titles, data sets;
- **Number Format…**: number of decimals shown;
- **Column Width…**: width of the data columns;
- **Point Style…**: color, symbol and size of particular points (or bars) in every graph of these values;
- **Cell Color**: background color of the selected cells (Yellow, Red, Blue, Green, Purple, Orange, Tan, Gray, None);
- **Larger Text** (Ctrl+Shift+.) and **Smaller Text** (Ctrl+Shift+,): size of the text of tables.

On a **results sheet**: **Analysis Settings…** (Ctrl+Shift+A), **Analyzed Data…**, **Decimal Places…** (significant digits and P value format), **Point Style…** and **Cell Color** (color of the selected results cell).

On a **graph**: **Graph Type…** (**Graph Type** dialog) and the **Graph Type** submenu (one submenu per type of table, for example "For XY tables"); **Plotted Data Sets…** (which data sets are drawn, and in what order); **Data Set Style…** (**Format Graph**); **Axes** (**Frame and Crossing…**, **X Axis…**, **Y Axis…**, **Second Y Axis…**, **Axis Titles…**: tabs of **Format Axes**); **Palette** (**Next Palette**, **Previous Palette**, your palettes, then the built-in ones) and **Edit Palettes…**; **Background Color…**, **Plot Area Color…**; **Match Graphs to an Example…**; **Order and Orientation** (**Reverse Data Sets**, **Reverse Legend**, **Reverse Rows**, **Swap Rows and Columns**, **Horizontal / Vertical Bars**); **Value Labels on Bars**, **Y = X Line**; **Graph Size** (**Smaller**, **Larger**, **Exact Size…**); **Analysis Settings…** (Ctrl+Shift+A) and **Run Simulation Again** (Shift+F9).

On a **layout**: **Graph Grid…**, **Page Size…**, **Portrait / Landscape** and **Background Color…**.

On **notes**: **Attach to a Table…**, **Text Font…**, **Text Format…**, **Selected Text** (**Bold** Ctrl+B, **Italic** Ctrl+I, **Underline** Ctrl+U, **Superscript** Ctrl+Shift+=, **Subscript** Ctrl+=, **Fixed-Width Font**), **Larger Text**, **Smaller Text** and **Import Text…**.

The commands for graphs and layouts are detailed in the "Graphs" and "Layouts, results and notes" chapters.

### Objects

This menu places objects on a graph or layout and arranges them (texts, shapes, pictures, embedded tables, graphs placed on a layout):

- **Insert**: **Text**, **Text Box**, **Line**, **Arrow**, **Labeled Line**, **Rectangle**, **Ellipse**, **Arc**, **Equation (LaTeX text)**;
- **Picture…** (PNG, JPEG, GIF, BMP, TIFF, TGA, ICO, PCX), **Embedded Table…** (data or results table, kept up to date), **Value from Notes or Results…** (text linked to a constant of notes or to a result), **Add a Graph…** (on a layout);
- **Special Character**: **Greek Letters…**, **Math Symbols…**, **Accented Letters…**, **Pictograms…**, **Any Unicode Character…**;
- annotations from analyses: **Significance Brackets…**, **Compact Letter Display…**, **Number-at-Risk Table**;
- **Sticky Note** (yellow, red, blue, green, purple or orange) and **Attachments and Voice Memos…** (record a voice memo from the microphone, attach a file);
- **Align** (**Left**, **Center**, **Right**, **Top**, **Middle**, **Bottom**) and **Distribute** (**Horizontally**, **Vertically**);
- on a layout only: **Line Up X Axes**, **Line Up Y Axes** (lines up the axes of the graphs exactly), **Center on the Page**, **Same Size for All Graphs**;
- **Bring to Front**, **Send to Back**, **Group** (Ctrl+G), **Ungroup** (Ctrl+Shift+G), **Lock / Unlock**, **Duplicate** (Ctrl+D), **Delete** (Del), **Position and Size…**;
- **Move by One Step** (**Left**, **Right**, **Up**, **Down**): moves by one point; with the keyboard, the arrow keys move by one point and Shift+arrows by ten points.

### Tools

- **Command Palette…** (Ctrl+K / Cmd+K): fuzzy-search and run any sheet, command, or statistical analysis from the keyboard; everyday words find the analyses too ("compare 3 groups");
- **Calculators…**: quick calculations without a table (**P value from a statistic**, **Critical values**, **Descriptive statistics**, **CI of a mean**, **CI of a proportion**, **t test from mean, SD, n**, **2×2 table (Fisher, RR, OR)**, **Power and sample size** for t tests, two proportions, one-way ANOVA, correlation, and log-rank survival);
- **Scripts**: **Script Editor…** and **Run a Script File…** (see "Import, export, print");
- **Check the XML Export…**: lists what would be lost when exporting to the XML exchange format;
- **Associate .var Files**: associates .var and .vart files with Variance;
- **Preferences…**: preferences of Variance.

### Help

- **User Guide** (F1), **Statistics Tutorial**, **Fitting Curves**, **Tips**: the built-in guides;
- **Keyboard Shortcuts**: the keyboard shortcuts window;
- **Open the Demo Project**: replaces the project by the demonstration project;
- **Citing Variance**: the citation, with a **Copy the citation** button;
- **Check for Updates…**: opt-in check against GitHub Releases (Variance never connects on its own);
- **About Variance**: version, author, license, number of analyses and of equations in the library.

## The ribbon

The ribbon, below the menu bar, gathers the common commands in eight labeled groups. Its buttons are icons (only **Analyze** carries a text): hover over them to read their tooltip, which gives their role and, where there is one, their shortcut. A small chevron to the right of a button shows that it opens a menu. Buttons that do not apply to the active sheet are grayed out. If the window is too narrow, the ribbon scrolls horizontally. **View › Ribbon** hides it.

| Group | Buttons, from left to right |
|---|---|
| Project | new (menu: **New Project** Ctrl+N, **New Table…**, **Open the Demonstration Project**); open (menu: **Open…** Ctrl+O and the last eight files); save (Ctrl+S); save as (menu: **Save As…** Ctrl+Shift+S, **Save a Copy…**, **Save as Template…**); import data from a text file or a workbook |
| Edit | undo (Ctrl+Z) and redo (Ctrl+Y), whose tooltips name the operation; cut (Ctrl+X), copy (Ctrl+C), paste (Ctrl+V); paste options (menu: **Paste Transposed**, **Paste Special…** Ctrl+Shift+V) |
| Sheets | new sheet (menu: **New Table…**, **New Graph of These Data**, **New Layout…**, **New Notes Sheet**, **Sticky Note**); duplicate (menu: **Duplicate Sheet**, **Duplicate Linked Sheets…**, **Reuse the Analyses and Graphs of Another Table…**, **Copy Linked Sheets with an Empty Table…**); delete the selected sheet(s); color tag (menu of colors); lock ("Lock the sheet: no recalculation, no editing"; the button stays pressed while the sheet is locked); files and voice memos attached to the sheet |
| Analyses | first row: six direct analyses (nonlinear regression, simple linear regression, t test, one-way ANOVA, Kaplan-Meier survival, descriptive statistics); second row: **Analyze** (**Choose an Analysis** dialog), settings of the analysis shown (Ctrl+Shift+A), recalculation of every analysis, new simulation (Shift+F9) |
| Format | graph type (menu of the types suited to the table); graph formatting (**Format Graph**); palette (menu: **Previous Palette**, **Next Palette**, **Edit Palettes…**, list of palettes); matching graphs to an example; sorting rows (menu: **Sort by X**, **Sort by Row Label**, **Reverse Rows**); excluding values (Ctrl+Shift+D); decimals shown; **Point Style** |
| Annotate | text; text box; line (menu: **Line**, **Arrow**, **Labeled Line**); shape (menu: **Rectangle**, **Ellipse**, **Arc**); arrangement (menu: **Left**, **Center**, **Right**, **Top**, **Middle**, **Bottom**, **Distribute Horizontally**, **Distribute Vertically**, **Group**, **Ungroup**, **Lock / Unlock**, **Bring to Front**, **Send to Back**); picture; equation (text with LaTeX commands: x^{2}, CO_{2}); value of notes or of a result, kept up to date; embedded table, kept up to date; special characters (menu: **Greek Letters…**, **Math Symbols…**, **Accented Letters…**, **Pictograms…**, **Any Unicode Character…**); annotations from analyses (menu: **Significance Brackets…**, **Compact Letter Display…**, **Number-at-Risk Table**) |
| Font | font (**Arial** sans-serif, **Times New Roman** / **Georgia** serif, or **Courier New** monospace); size (6 to 48 points); text color (menu of eight colors); larger (Ctrl+Shift+.) and smaller (Ctrl+Shift+,); bold (Ctrl+B), italic (Ctrl+I), underline (Ctrl+U); superscript (Ctrl+Shift+=) and subscript (Ctrl+=), for notes; alignment of texts (menu: **Left**, **Center**, **Right**) |
| Output | export the sheet (Ctrl+Shift+E); print the sheet (Ctrl+P); printer and page setup; e-mail (menu: **Send the Sheet (PDF) by E-mail…**, **Send the Project by E-mail…**); export to PowerPoint (Ctrl+Shift+P); export to Word (Ctrl+Shift+W); copy the sheet to the clipboard (on Windows, graphs and layouts copy as both vector EMF and 300 dpi PNG; tables and results copy as tab-separated text) |

Remarks:

- the drawing tools (text, text box, line, shape) stay pressed while you draw the object with the mouse; a second click on the same button, a right-click or Esc leave the tool;
- the Font group acts on the selected text objects of a graph or layout, or on the text of notes; sans-serif, serif, and monospace families are available across screen and all exports;
- the special characters of the Annotate group are also available in notes.

At the right end of the menu bar, four buttons complete the ribbon: help (F1), the theme (a moon, "Switch to the dark theme", or a sun, "Switch to the light theme"), the Inspector ("Show or hide the Inspector (properties of the selection)") and the gallery ("Gallery of the sheets of this section").

## The navigator

The navigator, on the left, is the table of contents of the project. At the top, "Project" and the file name (once the project is saved); below, a search box; then the sheets, in five sections; finally, at the bottom, the pane of the sheets linked to the active sheet.

### Sections and sheets

The five sections are, in order: **Tables**, **Notes**, **Results**, **Graphs** and **Layouts**. The header of a section shows a triangle, an icon, the title, the number of sheets and, on the right, the » button that opens the gallery of the section. A click on the header folds or unfolds the section.

Each sheet takes one row: its icon (according to the type of sheet) and its name, shortened with "…" if too long. The active sheet is highlighted and marked with a colored bar on the left. On the right of the row, small marks show the color tag (a colored dot), the locked state (lock mark; the name is then in italics) and sticky notes (note icon). The name of a results sheet is shown in red if the analysis could not be computed or if its table was deleted. The tooltip of a row recalls the section and the name, the number of sticky notes and, if relevant, "The analysis could not be computed (see the results sheet)".

A click on a sheet shows it (and leaves the gallery if it was shown).

### Searching

Type a few letters in the **Search…** box: only the sheets whose name contains this text (ignoring case) remain visible, in every section. Enter opens the first sheet found. Clear the text to see everything again.

### The "Add…" entries

Each section ends with an entry in italics, preceded by a ⊕, which creates a sheet of that section: **Add a table…** (Start window), **Add notes…** (new notes sheet), **Add an analysis…** (**Choose an Analysis** dialog), **Add a graph…** (**New Graph** dialog) and **Add a layout…** (**Arrange Graphs on a Layout** dialog). They are hidden during a search.

### Galleries

The » button of a section header, **View › Gallery** or the gallery button at the right of the menu bar replace the sheet by a gallery: one thumbnail per sheet of the section (the actual rendering for graphs and layouts; for other sheets, an icon and a summary such as "One factor table, 12 rows", "3 tab(s)" or "6 constant(s)"). The title gives the section ("Gallery - Graphs"). A click on a thumbnail opens the sheet; **Back to sheet view** or **View › Single Sheet** return to the normal display. The gallery of the linked sheets ("Linked sheets gallery") opens with **Sheet › Linked Sheets › Gallery of Linked Sheets** or with the » button of the Linked sheets pane.

### The Linked sheets pane

When other sheets are linked to the active sheet, a **Linked sheets** pane appears below the sections, after a separating line: it lists, in project order, every linked sheet (the table, its analyses, their graphs, the layouts showing them, the attached notes). A click opens a sheet. This pane folds like a section and has its own gallery button.

### Selecting several sheets

- Ctrl+click adds a sheet to the selection, or removes it; the active sheet always belongs to it.
- Shift+click selects every sheet of the section between the active sheet and the sheet clicked.
- A plain click goes back to a single sheet.

The commands **Sheet › Delete…** (and the delete button of the ribbon), **Sheet › Color Tag** and **File › Print…** (choice "The N sheets selected in the navigator") then apply to every selected sheet, in a single undo step.

### Drag and drop

- Drag a sheet onto another sheet of the same section: a blue line shows where it will go (before or after the row under the pointer); release to move it. While dragging, the name of the sheet follows the pointer.
- Drag a graph from the navigator onto the page of a layout shown in the center: the page gets a blue frame, and the graph is placed where you release it (at most half the width and height of the page). Only graphs can be dropped on a layout.

**Sheet › Sort Sheets…** also reorders the sheets of a section.

### The context menu

A right-click on a sheet makes it active (if it was not part of the selection, the selection is replaced) and opens this menu:

- **Open Linked Sheet**: the linked sheets (its data, its analyses, its graphs, its layouts);
- **Rename Sheet (F2)**;
- **Color Tag**: Yellow, Red, Blue, Green, Purple, Orange, Gray, None;
- **Lock / Unlock Sheet**;
- **Export…**, **Print…**;
- **Delete Sheets…**, **Sort Sheets…**;
- **Duplicate Sheet**, **Duplicate Linked Sheets…**, **Reuse the Analyses and Graphs of Another Table…**, **Copy Linked Sheets with an Empty Table…**;
- for a table or results: **New Graph of These Data** and **New Analysis…**;
- **Sticky Note**, **Attachments and Voice Memos…**;
- **Expand All**, **Collapse All**: unfold or fold every section;
- **Group Results with Their Table**: see below.

### Renaming a sheet

Double-click the sheet in the navigator, or use F2 (outside tables, where F2 edits the cell), **Sheet › Rename…** or the context menu. In the **Rename Sheet** dialog, type the name, then **OK** or Enter. A name cannot be empty, and two sheets of the same section cannot share a name (Variance refuses with a message): names designate sheets in scripts, in texts linked to results and in the command-line tool.

### Color tags

A color tag (Yellow, Red, Blue, Green, Purple, Orange or Gray; None to remove it) marks a sheet with a colored dot in the navigator, for example to spot the sheets to check or those going into a paper. It is chosen in **Sheet › Color Tag**, the context menu or the color tag button of the Sheets group of the ribbon, for every selected sheet; **Sheet › Linked Sheets › Color Tag for All** tags all the linked sheets.

### Locking a sheet

A locked sheet can no longer be changed, and locked results are no longer recalculated: their values stay those of the moment they were locked, even if the data change. Lock a sheet with **Sheet › Lock Sheet**, **Lock / Unlock Sheet** of the context menu or the lock button of the ribbon; the same command unlocks it. A locked sheet has its name in italics and a lock mark in the navigator; the status bar shows "LOCKED" and a locked table shows "LOCKED · READ-ONLY" above its grid. Any attempt to change it is refused with a message ("this sheet is locked"; for results, "these results are locked: unlock them to change the analysis").

### Data and results in the same folder

**Group Results with Their Table** (context menu), or the **Show data tables together with their results in the navigator** preference, merges the first two sections into one, "Tables and Results": each table is followed, indented, by the results sheets analyzing it, and the **Results** section disappears. The command is checked (✔) when this mode is on; it toggles between the two modes.

## The sheet area and the zoom

The central area shows the active sheet. Tables, results and notes are shown on a white background; graphs and layouts lie on a gray desk: a graph appears on a sheet of paper, as it will be printed, and a layout is its own page.

A tool line sits above each sheet:

- table: the type of table ("XY table (3 replicate(s))"…), then **Format Table…**, **Analyze…** and **Graph**;
- results: the name of the analysis, then **Settings…**, **Run Simulation Again** (simulations only), **Copy**, **Copy Methods**, **Export…**, **Check in R…**, and **Check in Python…**;
- graph: **Format Graph…**, **Export…** and a reminder: "Click to select · drag to move · handles resize · double-click to edit · right-click for more" (or the instruction of the active drawing tool);
- layout: **Arrange Graphs…** and **Export…**;
- notes: "Notes", the **Documents:** list and **Import Text…**.

### The zoom

The zoom enlarges or reduces the display of graphs and layouts (it changes neither their actual size nor the exported files):

- **View › Zoom › Zoom In** (Ctrl+= or Ctrl++) and **Zoom Out** (Ctrl+-): by steps of 25%, between 10% and 1000%;
- **View › Zoom › Actual Size (100%)** (Ctrl+0) and the fixed values from 10% to 1000%;
- **View › Zoom › Fit Page**: the whole page fits in the central area;
- Ctrl + mouse wheel, with the pointer on the page: progressive zoom;
- the slider of the status bar (from 10% to 400%) and its two buttons; the percentage is shown on the right.

The zoom is shared by every graph and layout and is not saved with the project. It does not apply to tables: to enlarge the text of a table, use **Format › Larger Text** (Ctrl+Shift+.) or the table font size in the preferences.

**View › Rulers** adds graduated rulers around the page of a graph or layout, and **View › Grid** an alignment grid, in centimeters or inches according to **Preferences › View › Units**.

## The Inspector

The Inspector is a properties panel, on the right, which shows and changes the active sheet and the selected element. It is hidden by default: elements can also be changed by double-clicking them and through the formatting dialogs.

To show it: click the Inspector button at the right end of the menu bar (tooltip "Show or hide the Inspector (properties of the selection)"), or choose **View › Inspector**. To hide it: the ✕ cross at the top of the panel, or the same commands. Variance remembers your choice for the next sessions.

Its content depends on the active sheet (its type is recalled at the top, to the right of the "Inspector" title):

- **table**: the settings of **Table Type and Format** (table type, X and Y formats, replicates, number of rows, X title, list of data sets with their title, their variable type for Multivariable tables, a ✖ button to delete them and **+ Add data set**), then the **Analyze…** and **New Graph** buttons;
- **results**: the name and family of the analysis, the "Input table:" link to the table analyzed (a click opens it), the data sets analyzed ("all" or their letters), **⚙ Analysis settings… (Ctrl+Shift+A)**, the **Lock the results (no recalculation)** box, the list of output tables with a button to graph each of them ("Graph this table"), and the number of comparisons available to annotate graphs;
- **graph**: foldable sections, **Selected object** (if an object is selected), **Graph** (type, title, palette, size…), **X axis**, **Y axis**, **Second Y axis** (if used), a section named after the type for the graphs that have their own settings (**Heat map**, **Pie chart**, **Bubble plot**…), **Data sets**, **Format of individual points**, **Fitted curves** and **Annotations from analyses**; a click on an element of the graph opens the matching section;
- **layout**: **Selected object**, **Page** and **Graphs on the page**;
- **notes**: "Notes sheet" and the **Linked to:** list ("Whole project" or a table).

Without an active sheet, the Inspector shows "No sheet selected.". Every change applies at once and is undone with Ctrl+Z.

## The status bar

The status bar, at the bottom of the window (**View › Status Bar** shows or hides it), holds from left to right:

1. two arrows, **Previous sheet (Ctrl+PgUp)** and **Next sheet (Ctrl+PgDn)**: they go through every sheet in navigator order, section after section, and start again from the beginning after the last one;
2. five section buttons (tables, notes, results, graphs, layouts): a click goes to the first sheet of the section ("Go to the … section"); the button of the active section is highlighted, that of an empty section is dimmed;
3. the sheet chooser: a drop-down list of the sheets of the active section, to go directly from one to another;
4. linked sheets: a button that opens the list of the sheets linked to the active sheet ("Go to a linked sheet (its data, analyses, graphs, layouts)"); it is grayed out when there is none;
5. the icon and name of the active sheet, preceded by its section;
6. for a table, the position of the cursor and the number of rows used, for example "Row 3 · A2 · 11 rows used";
7. state badges: **LINKED** (table linked to a file), **LOCKED** (locked sheet), **ORPHANED** (results whose table was deleted), and a paper-clip icon if files are attached to the sheet (a click opens the attached files dialog);
8. the last message of Variance ("Ready", "Saved", "Backup saved: …", error messages…);
9. on the right, the zoom of graphs and layouts: zoom-out button (Ctrl+-), slider, zoom-in button (Ctrl+=) and percentage; they are grayed out on other sheets.

> **Tip:** with **Preferences › Services › Extended diagnostic log**, every message of the status bar is also written, with its time, to the variance.log file of the configuration folder (**Open the log folder** button of the preferences).

## Sticky notes

A sticky note is a reminder stuck on a sheet: what remains to be checked, a precaution, an idea. It is saved with the project but appears neither in prints nor in exports.

1. Show the sheet, then **Objects › Sticky Note** and a color (**Yellow**, **Red**, **Blue**, **Green**, **Purple**, **Orange**); **Sticky Note** in the context menu of the navigator and in the new-sheet button of the ribbon creates a yellow note.
2. The note appears above the sheet, with the "Type a note…" field: type the text.
3. Drag it by its "Note" header to move it (it stays within the central area).

The three buttons of the header: ● changes the color (Yellow, Red, Blue, Green, Purple, Orange, Gray); – shrinks the note to its first line, in italics ("(empty)" if it is empty), and ▢ opens it again; ✖ deletes it. In the navigator, a note icon marks the sheets that carry notes, and the tooltip gives their number. Changes to a note are undone like the others; keystrokes close together form a single step.

## Keyboard shortcuts

Here is the complete list of the shortcuts of Variance. **Help › Keyboard Shortcuts** shows the essentials in a window. Ctrl means the Ctrl key (Cmd on macOS).

Editing shortcuts (undo, cut, copy, paste, select all, exclude…) do not apply while you type in a text field (cell being edited, field of a dialog, note): there, Ctrl+Z, Ctrl+C, Ctrl+V, Ctrl+A act on the text.

### Files

| Shortcut | Action |
|---|---|
| Ctrl+N | new project (Start window) |
| Ctrl+O | open a project |
| Ctrl+S | save |
| Ctrl+Shift+S | save as |
| Ctrl+W or Ctrl+F4 | close the project |
| Ctrl+P | print |
| Ctrl+Shift+E | export the sheet |
| Ctrl+Shift+P | export to PowerPoint |
| Ctrl+Shift+W | export to Word |
| Ctrl+Q | quit Variance |

### Editing

| Shortcut | Action |
|---|---|
| Ctrl+Z or Alt+Backspace | undo |
| Ctrl+Y or Ctrl+Shift+Z | redo |
| Ctrl+X or Shift+Del | cut |
| Ctrl+C or Ctrl+Insert | copy |
| Ctrl+V or Shift+Insert | paste |
| Ctrl+Shift+V | paste special (tables) |
| Ctrl+A | select all |
| Ctrl+Shift+D | exclude or include again the selected values |
| Ctrl+F | find in the project |
| F2 | rename the sheet (outside tables, where F2 edits the cell) |

### Navigation and analyses

| Shortcut | Action |
|---|---|
| Ctrl+K | open the Command Palette (fuzzy search for sheets, commands, analyses, theme, and language) |
| Ctrl+PgUp / Ctrl+PgDn | previous / next sheet |
| Alt+1 | go to the Tables section |
| Alt+2 | go to the Notes section |
| Alt+3 | go to the Results section |
| Alt+4 | go to the Graphs section |
| Alt+5 | go to the Layouts section |
| Ctrl+1, Ctrl+2, Ctrl+3 | first, second, third tab of a results sheet |
| Ctrl+Tab / Ctrl+Shift+Tab | next / previous results tab |
| Ctrl+Shift+A | settings of the analysis |
| F9 | recalculate every analysis |
| Shift+F9 | run a simulation again (analyses of the Simulate family) |
| F1 | user guide |

### Data tables

| Shortcut | Action |
|---|---|
| typing a character | replaces the content of the active cell |
| Enter / Shift+Enter | validate and move down / up |
| Tab / Shift+Tab | validate and move right / left |
| arrow keys | move the cursor (and validate a typed value); with Shift, extend the selection |
| Ctrl+arrow keys | go to the first row, the last row used, the first or the last column |
| Home / End | start / end of the row |
| Ctrl+Home / Ctrl+End | first cell / last cell used |
| PgUp / PgDn | one screen up / down |
| F2 or double-click | edit the cell without erasing it |
| Esc | cancel the edit in progress; otherwise reduce the selection to the active cell |
| Del or Backspace | clear the selected cells |
| Ctrl+Space / Shift+Space | select the column / the row |
| Ctrl+Shift+. / Ctrl+Shift+, | larger / smaller table text |

### Graphs and layouts

| Shortcut | Action |
|---|---|
| click, Shift+click, drag | select, add to the selection, move |
| double-click | edit a text or a title in place; format an axis, a data set, the legend or an object |
| arrow keys / Shift+arrow keys | move the selection by one point / ten points |
| Del or Backspace | delete the selected objects (hide the selected title or legend) |
| Esc | leave the drawing tool, clear the selection |
| Ctrl+D | duplicate the selected objects |
| Ctrl+G / Ctrl+Shift+G | group / ungroup |
| Ctrl+B, Ctrl+I, Ctrl+U | bold, italic, underline of the selected texts |
| Ctrl+Shift+. / Ctrl+Shift+, | larger / smaller text (selected objects, selected element, or every text of the graph) |
| Ctrl+= or Ctrl++ / Ctrl+- | zoom in / out |
| Ctrl+0 | zoom to 100% |
| Ctrl+wheel | progressive zoom |

### Notes

| Shortcut | Action |
|---|---|
| Ctrl+B, Ctrl+I, Ctrl+U | bold, italic, underline of the selected text of the notes |
| Ctrl+Shift+= / Ctrl+= | superscript / subscript |
| Ctrl+Shift+. / Ctrl+Shift+, | larger / smaller notes |

In the text field of an object (Inspector or **Format Object** dialog), Ctrl+Shift+= turns the selection into a superscript and Ctrl+= into a subscript.

## Preferences

**Tools › Preferences…** opens the **Preferences** dialog. Its settings are arranged in foldable sections: **View** and **Saving and Printing** are open, the others unfold with a click. At the bottom: **OK** applies and saves the preferences, **Cancel** drops the changes, **Restore defaults** puts every default value back in the dialog (the list of recent files is kept; then click **OK** to apply them). Preferences belong to your user account: they are saved in the preferences.json file of the configuration folder (%APPDATA%\Variance on Windows), not in projects.

### View

| Setting | Effect | Default |
|---|---|---|
| **Language** | System (auto), English, or Français; also **View › Language** and the Command Palette | System (auto) |
| **Theme** | System (that of the system), Light or Dark; also **View › Theme** and the moon/sun button | Light |
| **Units** | Centimeters or Inches: rulers, grid, size of pages and graphs | Centimeters |
| **Read 1-2-2030 as** | **1 February** (day first) or **2 January** (month first): reading of ambiguous dates | 1 February |
| **Table font size** | size of the text of tables (8 to 24 points) | 13 |
| **Use a true minus sign (−) instead of a hyphen in graphs** | true minus sign in graphs | checked |
| **Show tooltips** | shows tooltips | checked |
| **Autocomplete titles** | completes the row labels of tables from those already typed | checked |
| **Show data tables together with their results in the navigator** | "Tables and Results" section | unchecked |

### File & Printer

| Setting | Effect | Default |
|---|---|---|
| **Automatic backup every (minutes, 0 = never)** | interval of the automatic backup (0 to 120) | 5 |
| **Also back up when going to another sheet** | also a backup at each change of sheet | unchecked |
| **Offer to recover unsaved work at startup** | **Recover Unsaved Work** dialog at startup | checked |
| **Decimal separator (copy and export)** | decimal point or comma in copied text (tables, results) and in exported CSV/text files (`System`, `Point (.)`, or `Comma (,)`) | System |

### Graph Defaults

| Setting | Effect | Default |
|---|---|---|
| **Default palette** | palette of new graphs | Standard |
| **Plot area (pt)** | width and height of the plot area of new graphs (40 to 1000 points) | 260 × 200 |
| **Font** | font of the graphs created by the "New Graph" commands | Arial |
| **Error bars** | error bars offered by the **New Graph** dialog: Sd, Sem, Ci95, Range, Iqr or None | Sd |
| **Scatter plots** | layout of scatter plots (Standard, Classic, Expanded) of the graphs created by the "New Graph" commands | Standard |
| **Symbol size**, **Line width** | size of symbols (1 to 30) and width of lines (0.25 to 10) of the graphs created by the "New Graph" commands | 6 and 1 |

The palette and the size of the plot area apply to every new graph, including the one created by the Start window; the font, the layout of scatter plots, the symbol size and the line width apply to the graphs created afterwards by **Sheet › New Graph…** and the other commands that create a graph.

### Analysis

| Setting | Effect | Default |
|---|---|---|
| **Significant digits** | significant digits of new analyses (1 to 15) | 4 |
| **P value format** | Standard, Detailed, Apa or Nejm: presentation of the P values of new analyses | Standard |

These two settings give the initial values of **Significant digits** and **P value format** in the parameters of each new analysis; an existing analysis is set with **Format › Decimal Places…**.

### Notes Sheet

- **Create a notes sheet with each new table**: each new table (created or imported) receives attached notes, named "Notes –" followed by the name of the table (unchecked by default).
- **Default constants:** the list of the constants of new notes, with their name and value; ✖ removes one, **+ Add constant** adds one. By default: Study, Date, Investigator, Method, Lab notebook.

### File Locations

Four folders offered by the file dialogs: **Projects** (open, save, import), **Exports** (exports and PDF files), **Scripts** and **Templates and examples** (examples folder of the Start window). Type a path or choose a folder with the … button; left empty ("(last used)"), the system chooses, usually the last folder used.

### Services

- **Extended diagnostic log**: writes every message of the status bar to the variance.log file;
- **Open the log folder**: opens the configuration folder of Variance;
- **Show hidden warnings again**: shows again the alerts that were hidden (like **View › Show Hidden Warnings Again**).

## Common mistakes and tips

- **"The Format menu does not have the command I am looking for."** Its content depends on the active sheet: first show the table, graph or layout concerned.
- **"A command is grayed out."** It does not apply to the active sheet (an analysis on a type of table it does not suit, an object command with no object selected). The tooltip of a grayed button can still be read.
- **"The Inspector has disappeared."** It is hidden by default; show it with the button at the right of the menu bar or **View › Inspector**.
- **"Ctrl+Z does not undo my last operation."** A text field has the keyboard: validate or leave it first.
- **"F2 does not rename the sheet."** In a table, F2 edits the cell; rename by double-clicking in the navigator or with **Sheet › Rename…**.
- **Finding a sheet or command in a large project**: press **Ctrl+K** (**Command Palette…**), use the **Search…** box of the navigator, **Edit › Find…** (Ctrl+F), the list of the status bar or the **Linked sheets** pane.
- **Comparing two sheets**: **View › Split View › Two Sheets Side by Side** or **Two Sheets, One Above the Other**.
