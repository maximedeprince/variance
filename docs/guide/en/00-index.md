# Variance Guide

Welcome to the guide of Variance, biostatistics and scientific graphing software. The
guide has two parts:

- the **user guide** explains the program task by task: entering data, making graphs,
  laying them out, importing, exporting, printing;
- the **statistics tutorial** presents every analysis Variance offers: what it is for,
  when to use it, its assumptions, how to run it, the calculations performed, how to read
  and report the results, and the pitfalls to avoid.

The tutorial describes exactly what Variance computes: formulas, degrees of freedom, how
P values and confidence intervals are obtained, corrections applied. It relies on reference
books and papers, cited at the end of each chapter.

## How to use this guide

- The **home page** shows each chapter on a card (number, summary, reading time): click a
  card to open the chapter.
- The **table of contents** on the left lists the chapters; click a chapter to open it and
  one of its sections to go straight to it. While you read, the section shown is marked
  there.
- The **search** box (at the top) finds a word in the whole guide, ignoring case and
  accents: the passages found are grouped by chapter, and a click opens the section of the
  passage.
- The three buttons to the left of the search box go back to the guide home and to the
  previous or next page, as in a web browser.
- **FR / EN** switches the language of the guide; Variance remembers your choice.
- The cards at the bottom of each chapter lead to the previous and the next chapter; the
  blue line at the top of the page shows how far you have read.
- The guide opens from **Help › User Guide** (F1 key, or the help button at the
  right of the menu bar), from **Learn › Variance Guide** in the Start window, from
  **Help › Statistics Tutorial** (statistics tutorial) and from **Help › Fitting Curves**
  (curve fitting).

## Conventions

- Menus, buttons and windows of Variance are written in bold, exactly as on screen.
  **Analysis › Compare Groups › Two-Group Comparisons** means the Analyze
  menu, its Group Comparison submenu, then the command.
- Formulas are written in plain text, in fixed-width blocks:

```
SEM = SD / √n
```

- Green boxes give a tip; orange boxes point out a pitfall or a limit.

> **Tip:** the Start window offers sample data for every type of table ("an example"). The worked examples of the tutorial use them: you can
> redo every calculation and compare your results.

## Contents

### User guide

1. **Getting started**: the Start window, a first table, a first graph, a first
   analysis, saving a project.
2. **The interface**: menus, ribbon, navigator, Inspector, status bar, shortcuts,
   preferences.
3. **Data tables**: the eight types of tables, entry formats, spreadsheet-like editing,
   table format.
4. **Graphs**: creating a graph, changing its type, editing it with the mouse, Format Graph,
   Format Axes, legends, annotations, colors.
5. **Layouts, results and notes sheets**: page layouts, results sheets, notes sheets, linked sheets.
6. **Import, export, print**: importing files, exporting graphs and tables, copying, Word
   and PowerPoint, printing, scripts.
7. **Coming from GraphPad Prism?** Transfer data, find familiar commands and verify a rebuilt analysis.

### Statistics tutorial

1. **Principles of statistics**: describing data, distributions, confidence intervals,
   hypothesis tests and P values, multiple comparisons, assumptions of tests.
2. **Choosing an analysis**: which test for which question.
3. **Transforming and preparing data**: transformations, normalization, outliers.
4. **Describing and exploring**: descriptive statistics, normality tests, frequency
   distributions, area under the curve.
5. **Comparing groups**: t tests and nonparametric tests, equivalence and non-inferiority, one-,
   two- and three-way ANOVA, analysis of covariance (ANCOVA), multiple comparisons, nested data.
6. **Contingency tables**: chi-square, Fisher's exact test (2×2 and r × c), relative risk, odds ratio, McNemar's test, Cochran's Q, Cochran–Mantel–Haenszel and Breslow–Day.
7. **Correlation and regression**: correlation (Pearson, Spearman, Kendall's tau-b), partial
   correlation, simple linear, Deming, multiple and logistic regression.
8. **Curve fitting**: nonlinear regression, models, comparing models and data sets,
   standard curves.
9. **Survival**: Kaplan-Meier, comparing curves, Cox model.
10. **Method comparison and ROC curves**: Bland-Altman, Lin's concordance correlation, Passing-Bablok regression, ROC curves, comparing ROC curves (DeLong).
11. **Multivariate analyses**: principal component analysis, hierarchical clustering,
    k-means.
12. **Simulate**: simulating data, Monte Carlo, power.
13. **Agreement between raters and reliability**: Cohen's kappa, Fleiss' kappa, intraclass correlation (ICC), Cronbach's alpha and McDonald's omega.

## Citing Variance

Cite the version used (**Help › Citing Variance**) and, in the methods, the name of
the tests used, their options (two- or one-tailed, Welch's correction, multiple comparison
method…) and the significance level chosen.
