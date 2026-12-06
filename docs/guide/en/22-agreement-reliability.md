# Agreement between raters and reliability

When a diagnosis, a grade or a score depends on the judgment of a person, the same subject
can receive different ratings from different raters, or from the same rater on two
occasions. This chapter presents the analyses that measure how far raters agree beyond
what chance alone would give: **Cohen's Kappa (Two Raters)** for two raters who classify
subjects into categories. The agreement between two quantitative measurement methods
(Bland-Altman analysis) is covered in chapter 19; the comparison of two paired proportions
(McNemar's test), in chapter 15. General notions (confidence interval, P value) are covered
in chapter 10. The examples use the sample data of the Start window; the values quoted were
recomputed with Variance's code.

---

## Cohen's Kappa (Two Raters)

Two pathologists grade the same biopsies, two radiologists read the same images, a
clinician classifies the same patients twice a month apart. The proportion of subjects who
receive the same rating overestimates the agreement: two raters who answered at random
would still agree on some subjects, all the more often when one category is frequent.
**Cohen's kappa** removes this share of chance: it compares the observed agreement po with
the agreement pe expected from the frequencies of each category given by each rater.
κ = 1 for perfect agreement, κ = 0 for an agreement no better than chance, κ < 0 for an
agreement worse than chance.

When the categories are **ordered** (grades, stages, a severity scale), a disagreement of
one grade is less serious than a disagreement of three. The **weighted kappa** gives
partial credit to near disagreements: linear weights decrease in proportion to the distance
between categories, quadratic weights in proportion to its square.

### When to use it

- Two raters (two observers, two classification methods, or one rater on two occasions)
  assign each subject to **one of the same categories**, nominal (type of lesion) or
  ordinal (grade 1 to 4).
- Weighted kappa: ordered categories, when a near disagreement matters less than a distant
  one.
- Not for measurements on a continuous scale: use the intraclass correlation, or the
  Bland-Altman analysis for two methods (chapter 19).
- Not to compare the proportions of positives given by the two raters (do they declare as
  many subjects positive?): that is McNemar's test (chapter 15).
- Not for more than two raters: Cohen's kappa compares one pair of raters at a time.

### Assumptions and checks

- **Each subject is rated once by each rater**, the two ratings being made independently:
  a rater who sees the other's rating inflates the agreement.
- **Independent subjects**: one row of the experiment per subject, not several slides of
  the same patient counted as different subjects.
- **The same categories, in the same order**, in the rows and in the columns, mutually
  exclusive and covering every case. With a weighted kappa, the order of the rows defines
  the distance between categories.
- **Kappa depends on the frequencies of the categories** (Feinstein and Cicchetti, 1990):
  with a very frequent category, the agreement expected by chance is high and kappa can be
  low although the raters agree on most subjects; it also depends on the number of
  categories. Always report the table, the observed agreement and the agreement expected by
  chance next to kappa; the maximum kappa allowed by the margins shows how much of the
  disagreement comes from raters who use the categories with different frequencies.
- **Large-sample standard errors**: with few subjects (fewer than about 30) or many empty
  cells, the confidence interval and the test are only approximate.

### Step by step in Variance

1. Create a **Contingency** table with as many columns as rows: the rows are the categories
   given by the first rater, the columns the same categories, in the same order, given by
   the second rater. Each cell counts the subjects who received this pair of ratings, so
   that the diagonal holds the agreements.
2. Choose **Analysis › Compare Groups › Cohen's Kappa (Two Raters)**.
3. **Options** tab:
   - "Weights": "None: only identical ratings count as agreement" (default), "Linear: credit
     decreases with the distance between categories" or "Quadratic: credit decreases with
     the squared distance between categories";
   - "Confidence level (%)" (95 by default): level of the confidence interval of kappa;
   - "Significant digits" and "P value format".
4. **Data sets** tab, then **OK**. A row with a missing count is left out; if the table is not
   square after that, the analysis stops ("kappa needs a square table…"). If both raters
   used a single category, the agreement expected by chance is 1 and kappa is not defined:
   the analysis stops with a message.

### How it is calculated

For a table of k categories and n subjects (nij subjects rated i by the first rater and j by
the second), Variance uses the formulas of Fleiss, Cohen and Everitt (1969):

```
proportions      pij = nij / n ;   row margins pi. ;   column margins p.j
weights          wij = 1 if i = j, otherwise
                   0                          "None"
                   1 − |i − j| / (k − 1)      "Linear"
                   1 − (i − j)² / (k − 1)²    "Quadratic"
observed agreement            po = Σ wij pij
agreement expected by chance  pe = Σ wij pi. p.j
kappa                         κ = (po − pe) / (1 − pe)

mean weights     w̄i. = Σj p.j wij ;   w̄.j = Σi pi. wij
standard error   SE  = √{ [ Σ pij (wij − (w̄i. + w̄.j)(1 − κ))² − (κ − pe (1 − κ))² ] / [ n (1 − pe)² ] }
interval         κ ± z · SE      (z = 1.96 for 95%)
SE if κ = 0      SE0 = √{ [ Σ pi. p.j (wij − (w̄i. + w̄.j))² − pe² ] / [ n (1 − pe)² ] }
test             z = κ / SE0, two-tailed P from the normal distribution
maximum kappa    κmax = (Σ min(pi., p.i) − pe) / (1 − pe)      (without weights)
```

Without weights, these formulas give Cohen's kappa (1960); po is then the proportion of
subjects on the diagonal. The interval uses the standard error of κ, the test the standard
error under κ = 0: the two differ, so a test can be significant while the interval comes
close to 0, or the reverse. The quadratic weighted kappa is close to the intraclass
correlation coefficient of the same ratings coded 1 to k (Fleiss and Cohen, 1973).

The "Strength of agreement" row places kappa on the scale proposed by Landis and Koch
(1977): below 0 poor, 0 to 0.20 slight, 0.21 to 0.40 fair, 0.41 to 0.60 moderate, 0.61 to 0.80
substantial, 0.81 to 1 almost perfect. These limits are conventional: they are neither a
test nor a quality standard, and the agreement needed depends on the use of the ratings.

### Reading the results

- "Kappa" tab ("Value" column): "Input table"; "Weights" (None, Linear or Quadratic);
  - "Agreement": "Observed agreement" po, "Agreement expected by chance" pe, "Kappa",
    "Standard error", "95% CI of kappa" (the percentage follows the confidence level),
    "Maximum kappa allowed by the margins" (without weights only) and "Strength of agreement
    (Landis and Koch, 1977)";
  - "Test of kappa = 0": "Standard error if kappa = 0", "z", "P value (two-tailed)",
    "Significance code";
  - "Sample size": "Number of subjects" (sum of the table) and "Number of categories".
- "Narrative results" tab: the agreement observed and expected, kappa with its interval and
  the conclusion of the test, in sentences.

### Worked example

Sample "Two raters grading the same biopsies (kappa)" of the **Contingency** table: two
pathologists, A and B, graded the same 120 biopsies from grade 1 to grade 4.

```
             B: Grade 1   B: Grade 2   B: Grade 3   B: Grade 4   Total
A: Grade 1       21            4            1            0          26
A: Grade 2        5           24            6            1          36
A: Grade 3        1            5           19            4          29
A: Grade 4        0            1            3           25          29
Total            27           34           29           30         120
```

With the default options (no weights), Variance displays:

```
Kappa                                           Value
Weights                                         None
Observed agreement                              0.7417
Agreement expected by chance                    0.2526
Kappa                                           0.6544
Standard error                                  0.05366
95% CI of kappa                                 0.5492 to 0.7595
Maximum kappa allowed by the margins            0.9777
Strength of agreement (Landis and Koch, 1977)   Substantial
Standard error if kappa = 0                     0.05286
z                                               12.38
P value (two-tailed)                            <0.0001
Number of subjects                              120
Number of categories                            4
```

**By hand:**

```
po = (21 + 24 + 19 + 25) / 120 = 89 / 120 = 0.7417
pe = (26 × 27 + 36 × 34 + 29 × 29 + 29 × 30) / 120² = 3637 / 14 400 = 0.2526
κ  = (0.7417 − 0.2526) / (1 − 0.2526) = 0.4891 / 0.7474 = 0.6544
κmax: Σ min(pi., p.i) = (26 + 34 + 29 + 29) / 120 = 0.9833 → (0.9833 − 0.2526) / 0.7474 = 0.9777
```

With "Linear" weights, the observed agreement becomes 0.9028 and the agreement expected by
chance 0.5951: kappa = 0.7599 (95% CI 0.6785 to 0.8412). With "Quadratic" weights: 0.9602
and 0.7371, kappa = 0.8486 (95% CI 0.7833 to 0.9139).

**Interpretation.** The pathologists gave the same grade to 74% of the biopsies, where 25%
would be expected by chance: kappa = 0.65, a substantial agreement on the scale of Landis
and Koch, estimated between 0.55 and 0.76. The two pathologists use the four grades with
similar frequencies (maximum kappa 0.98): the disagreements do not come from different
habits but from biopsies graded differently. Most of them are one grade apart, hence the
higher weighted kappas.

### Reporting

"Two pathologists independently graded 120 biopsies on a four-grade scale. They gave the
same grade to 89 biopsies (74.2%, versus 25.3% expected by chance); Cohen's kappa was 0.65
(95% CI 0.55 to 0.76). With linear weights, the weighted kappa was 0.76 (95% CI 0.68 to
0.84)."

### Common pitfalls

- **Reporting only the percentage of agreement**, which counts the agreements due to chance,
  or **only kappa**, which depends on the frequencies of the categories: give the table, po,
  pe and kappa.
- **Comparing the kappas of studies** whose categories, number of categories or frequencies
  differ: kappa is not a property of the raters alone.
- **Weighting nominal categories**: the weights then depend on the arbitrary order of the
  rows.
- **Choosing the weights after seeing the results**: quadratic weights give larger values
  than linear weights; decide in the protocol.
- **Taking the labels of Landis and Koch for a test** or for a validated threshold.
- **Settling for the test of κ = 0**: showing that the raters agree more than by chance is a
  low bar; the confidence interval tells whether the agreement is good enough.
- **Entering one row per subject**: the table counts subjects by pair of ratings; ratings
  recorded subject by subject must be counted first.

## References

Books:

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Fleiss JL, Levin B, Paik MC. *Statistical Methods for Rates and Proportions*, 3rd ed.
  Wiley, 2003.

Articles:

- Cohen J. A coefficient of agreement for nominal scales. *Educational and Psychological
  Measurement* 1960;20:37-46.
- Cohen J. Weighted kappa: nominal scale agreement with provision for scaled disagreement or
  partial credit. *Psychological Bulletin* 1968;70:213-220.
- Fleiss JL, Cohen J, Everitt BS. Large sample standard errors of kappa and weighted kappa.
  *Psychological Bulletin* 1969;72:323-327.
- Fleiss JL, Cohen J. The equivalence of weighted kappa and the intraclass correlation
  coefficient as measures of reliability. *Educational and Psychological Measurement*
  1973;33:613-619.
- Cicchetti DV, Allison T. A new procedure for assessing reliability of scoring EEG sleep
  recordings. *American Journal of EEG Technology* 1971;11:101-110.
- Landis JR, Koch GG. The measurement of observer agreement for categorical data.
  *Biometrics* 1977;33:159-174.
- Feinstein AR, Cicchetti DV. High agreement but low kappa: I. The problems of two
  paradoxes. *Journal of Clinical Epidemiology* 1990;43:543-549.
- Sim J, Wright CC. The kappa statistic in reliability studies: use, interpretation, and
  sample size requirements. *Physical Therapy* 2005;85:257-268.
