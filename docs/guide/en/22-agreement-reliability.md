# Agreement between raters and reliability

When a diagnosis, a grade or a score depends on the judgment of a person, the same subject
can receive different ratings from different raters, or from the same rater on two
occasions. Similarly, when a questionnaire sums several items to score a symptom or trait,
those items should move together consistently. This chapter presents four reliability
analyses: **Cohen's Kappa (Two Raters)** for two raters who classify subjects into
categories, **Fleiss' Kappa (Several Raters)** when each subject is classified by more
raters, **Intraclass Correlation (ICC)** for quantitative ratings given by two or more
raters, and **Cronbach's Alpha and McDonald's Omega** for the internal consistency of a
multi-item scale or questionnaire. The agreement between two quantitative measurement methods
(Bland-Altman analysis, Lin's concordance correlation, and Passing-Bablok regression) is
covered in chapter 19; the comparison of two paired proportions (McNemar's test), in
chapter 15. General notions (confidence interval, P value) are covered in chapter 10. The
examples use the sample data of the Start window; the values quoted were recomputed with
Variance's code.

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
- Not for more than two raters: Cohen's kappa compares one pair of raters at a time; use
  **Fleiss' Kappa (Several Raters)**, below.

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
2. Choose **Analysis › Agreement and Diagnostics › Cohen's Kappa (Two Raters)**.
3. **Options** tab:
   - "Weights": "None: only identical ratings count as agreement" (default), "Linear: credit
     decreases with the distance between categories" or "Quadratic: credit decreases with
     the squared distance between categories";
   - "Confidence level (%)" (95 by default): level of the confidence interval of kappa;
   - "Significant digits" and "P value format".
4. **Data sets** tab, then **OK**. A row with a missing count is left out; if the table is not
   square after that, the analysis stops ("kappa needs a square table…"). If both raters
   assign the same category to every subject, chance agreement is 1 and kappa is undefined.
   If the margins fix κ at zero, for example when one rater uses a single category and the
   other uses several, Variance reports κ = 0 with confidence interval [0, 0]. The null
   standard error is zero, so the P value for the z test is left blank.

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

---

## Fleiss' Kappa (Several Raters)

Four radiologists read the same chest X-rays, six psychiatrists diagnose the same patients,
a panel of examiners classifies the same lesions. **Fleiss' kappa** extends the idea of
Cohen's kappa to any number of raters: for each subject, it counts the pairs of ratings that
agree, averages this proportion over the subjects (observed agreement P̄) and compares it
with the agreement P̄e expected by chance from the overall frequency of each category.
κ = 1 for perfect agreement, κ = 0 for an agreement no better than chance. The raters do not
need to be the same people for every subject: only the number of ratings in each category
matters, provided that every subject is rated the same number of times (Fleiss, 1971).

A **kappa for each category** (this category against all the others) shows on which
categories the raters agree and on which they hesitate.

### When to use it

- Two raters or more assign each subject to **one of the same categories**, which are
  nominal (diagnosis, type of lesion); each subject is rated by the same number of raters.
- Not when the order of the categories matters (grades, a severity scale): Fleiss' kappa
  counts a disagreement of one grade like a disagreement of three. With two raters, use the
  weighted Cohen's kappa; for scores, the intraclass correlation.
- Not for measurements on a continuous scale (chapter 19 for two methods).
- With two raters who rate every subject, Cohen's kappa is usually preferred: Fleiss' kappa
  of two raters is Scott's pi (Scott, 1955), which pools the frequencies of the two raters
  instead of using those of each.

### Assumptions and checks

- **Each subject is rated by the same number of raters**, independently: a rater who knows
  the others' ratings inflates the agreement.
- **Independent subjects**: one row per subject.
- **The same categories for all raters**, mutually exclusive and covering every case. The
  spelling counts: "Normal" and "normal" are two different categories.
- **Kappa depends on the frequencies of the categories**, as Cohen's kappa does: a very
  frequent category raises the agreement expected by chance and lowers kappa.
- **Large-sample standard errors**, computed under κ = 0 (Fleiss, Nee and Landis, 1979). They
  are right for the test of κ = 0; Variance also uses them for the confidence interval, which
  is therefore only approximate when kappa is far from 0.

### Step by step in Variance

1. Create a **Multivariable** table: one row per subject, one variable (column) per rater.
   Each cell holds the category given by this rater, as text (Normal, Pneumonia…) or as a
   number (a grade); each distinct value is a category. A column of subject identifiers must
   have the type Label (chapter 03): it is then ignored.
2. Choose **Analysis › Agreement and Diagnostics › Fleiss' Kappa (Several Raters)**.
3. **Options** tab: "Confidence level (%)" (95 by default), level of the confidence interval
   of kappa; "Significant digits" and "P value format".
4. **Data sets** tab: tick the variables of the raters (all by default), then **OK**. A subject
   with a missing rating is left out and counted in "Subjects left out (a rating is
   missing)". With fewer than two raters, or when every rating falls in the same category,
   the analysis stops with a message.

The categories are listed in the order of the levels of the variables (chapter 03), or in
numerical order when they are all numbers.

### How it is calculated

For N subjects, each rated m times, and k categories (nij raters put subject i in category
j), Variance uses the formulas of Fleiss (1971) and, for the standard errors, of Fleiss, Nee
and Landis (1979):

```
agreement of subject i          Pi = (Σj nij² − m) / [m (m − 1)]
observed agreement              P̄ = (1 / N) Σ Pi
proportion of category j        pj = Σi nij / (N m) ;   qj = 1 − pj
agreement expected by chance    P̄e = Σ pj²
kappa                           κ = (P̄ − P̄e) / (1 − P̄e)

SE if κ = 0      SE0 = √{ 2 [ (Σ pj qj)² − Σ pj qj (qj − pj) ] / [ (Σ pj qj)² N m (m − 1) ] }
test             z = κ / SE0, two-tailed P from the normal distribution
interval         κ ± z · SE0      (z = 1.96 for 95%)

kappa of category j      κj = 1 − Σi nij (m − nij) / [N m (m − 1) pj qj]
its SE if κj = 0         SEj = √{ 2 / [N m (m − 1)] } ;   zj = κj / SEj
```

Pi is the proportion of agreeing pairs among the m (m − 1) ordered pairs of ratings of
subject i. The kappa of a category is Fleiss' kappa of the ratings reduced to two
categories, this one and all the others. The "Strength of agreement" row uses the scale of
Landis and Koch (1977) described for Cohen's kappa.

### Reading the results

- "Kappa" tab ("Value" column): "Input table";
  - "Agreement": "Observed agreement" P̄, "Agreement expected by chance" P̄e, "Kappa", "95% CI
    of kappa" (the percentage follows the confidence level) and "Strength of agreement
    (Landis and Koch, 1977)";
  - "Test of kappa = 0": "Standard error if kappa = 0", "z", "P value (two-tailed)",
    "Significance code";
  - "Sample size": "Number of subjects" (rated by every rater), "Subjects left out (a rating
    is missing)", "Number of raters" and "Number of categories".
- "Each category" tab: one row per category, with "Proportion of ratings" pj, "Kappa" κj,
  "Standard error if kappa = 0", "z", "P value (two-tailed)" and "Significance code".
- "Narrative results" tab: the agreement observed and expected, kappa with its interval, the
  conclusion of the test, and the categories on which the raters agree best and least.

### Worked example

Sample "Four radiologists reading the same chest X-rays (Fleiss' kappa)" of the
**Multivariable** table: four radiologists classified the same 20 chest X-rays as Normal,
Pneumonia or Other finding. The table begins as follows:

```
           Radiologist 1   Radiologist 2   Radiologist 3   Radiologist 4
X-ray 1    Normal          Normal          Normal          Normal
X-ray 2    Normal          Normal          Normal          Normal
X-ray 3    Normal          Normal          Pneumonia       Normal
X-ray 4    Pneumonia       Pneumonia       Pneumonia       Pneumonia
X-ray 5    Pneumonia       Other finding   Pneumonia       Pneumonia
…
```

With the default options, Variance displays:

```
Kappa                                           Value
Observed agreement                              0.6583
Agreement expected by chance                    0.3478
Kappa                                           0.4761
95% CI of kappa                                 0.3478 to 0.6044
Strength of agreement (Landis and Koch, 1977)   Moderate
Standard error if kappa = 0                     0.06546
z                                               7.273
P value (two-tailed)                            <0.0001
Number of subjects                              20
Subjects left out (a rating is missing)         0
Number of raters                                4
Number of categories                            3

Each category    Proportion of ratings   Kappa    Standard error if kappa = 0   z       P value (two-tailed)
Normal           0.4                     0.5486   0.09129                       6.01    <0.0001
Pneumonia        0.3625                  0.4771   0.09129                       5.227   <0.0001
Other finding    0.2375                  0.3788   0.09129                       4.149   <0.0001
```

**By hand.** Number of radiologists who chose each category (N = Normal, P = Pneumonia,
O = Other finding), and agreement Pi = (Σ nij² − 4) / 12 of each X-ray:

```
X-ray   N  P  O   Pi         X-ray   N  P  O   Pi
  1     4  0  0   1            11    0  4  0   1
  2     4  0  0   1            12    1  1  2   0.1667
  3     3  1  0   0.5          13    3  0  1   0.5
  4     0  4  0   1            14    0  2  2   0.3333
  5     0  3  1   0.5          15    4  0  0   1
  6     1  3  0   0.5          16    0  4  0   1
  7     0  0  4   1            17    1  0  3   0.5
  8     0  1  3   0.5          18    3  1  0   0.5
  9     2  2  0   0.3333       19    0  3  1   0.5
 10     4  0  0   1            20    2  0  2   0.3333
Total: N 32, P 29, O 19 (80 ratings)
```

```
P̄  = (8 × 1 + 8 × 0.5 + 3 × 0.3333 + 0.1667) / 20 = 13.1667 / 20 = 0.6583
pj = 32 / 80 = 0.4 ;   29 / 80 = 0.3625 ;   19 / 80 = 0.2375
P̄e = 0.4² + 0.3625² + 0.2375² = 0.16 + 0.1314 + 0.0564 = 0.3478
κ  = (0.6583 − 0.3478) / (1 − 0.3478) = 0.3105 / 0.6522 = 0.4761
κ(Normal) = 1 − Σ nij (4 − nij) / (20 × 4 × 3 × 0.4 × 0.6) = 1 − 26 / 57.6 = 0.5486
```

**Interpretation.** Two readings of the same X-ray by two different radiologists agree 66%
of the time, where 35% would be expected by chance: kappa = 0.48, a moderate agreement,
estimated between 0.35 and 0.60. The radiologists agree best on normal X-rays (κ = 0.55)
and least on "Other finding" (κ = 0.38), a vaguer category: defining it more precisely would
be the first step to improve the agreement.

### Reporting

"Four radiologists independently classified 20 chest X-rays as normal, pneumonia or other
finding. Fleiss' kappa was 0.48 (95% CI 0.35 to 0.60; z = 7.27, P < 0.0001); the kappa of
each category ranged from 0.38 (other finding) to 0.55 (normal)."

### Common pitfalls

- **Taking Fleiss' kappa for Cohen's kappa with more raters**: it pools the frequencies of
  all the raters, so it does not show that one rater uses a category more often than the
  others; with two raters, it is Scott's pi, not Cohen's kappa.
- **Using it for ordered categories** when the size of the disagreements matters: every
  disagreement counts the same.
- **Leaving a column of identifiers among the raters**: give it the type Label, or untick it
  in the **Data sets** tab, otherwise it is counted as a rater.
- **Spelling the same category in several ways** ("Normal", "normal ", "N"): each spelling
  becomes a category of its own.
- **Ignoring the subjects left out**: if the missing ratings concern the difficult subjects,
  kappa is overestimated.
- **Reading the interval as exact when kappa is high**: its standard error is computed under
  κ = 0.

---

## Intraclass Correlation (ICC)

Three physical therapists measure the knee flexion angle of the same fifteen patients; four
judges score the same performances; two instruments take repeated measurements on the same
samples. Unlike Pearson's correlation r — which stays equal to 1 even if one rater always
adds five degrees — the **intraclass correlation coefficient (ICC)** compares the variation
between subjects with the total variation of the ratings (between subjects, between raters
and residual error). An ICC near 1 means that almost all the variability in the ratings
reflects real differences between subjects rather than disagreement between raters; an ICC
near 0 means that ratings of the same subject differ nearly as much as ratings of different
subjects.

There is not a single ICC, but a family of coefficients (Shrout and Fleiss, 1979; McGraw and
Wong, 1996) defined by three choices made from the study design:

- **Model**: *one-way random* when each subject is rated by a different set of raters;
  *two-way random* when the same raters rate every subject and stand for a wider population
  of possible raters; *two-way mixed* when the same raters are the only ones of interest
  (for example, the two machines in a laboratory). Two-way random and two-way mixed give the
  same numbers, but only the random model generalizes to other raters.
- **Type** (two-way models): *absolute agreement* counts a rater who systematically scores
  higher or lower than the others as a disagreement; *consistency* ignores constant shifts
  between raters and only asks whether they rank and space the subjects alike. The one-way
  model always measures absolute agreement.
- **Unit**: *single rater* gives the reliability of one rating, for a study where each new
  subject will be rated once; *mean of the raters* gives the reliability of the average of k
  ratings, for a study where every subject will always be rated by k raters and their scores
  averaged.

### When to use it

- Two or more raters, instruments or occasions measure the **same quantitative variable** on
  the same subjects (inter-rater reliability, intra-rater or test-retest reliability).
- Not for nominal categories: use **Cohen's Kappa (Two Raters)** or **Fleiss' Kappa (Several
  Raters)** above.
- To see the actual size of the discrepancies between two measurement methods in the units of
  the measurement (bias and limits of agreement), pair the ICC with a **Bland-Altman**
  analysis (chapter 19).

### Assumptions and checks

- **Independent subjects**, representative of the range of values encountered in practice:
  because the ICC is a ratio of between-subject variance to total variance, a more
  homogeneous sample gives a lower ICC even with the same measurement error.
- **Independent ratings** within each subject (raters blinded to one another's values, or
  repeated sessions spaced appropriately).
- **Normal, homoscedastic errors** (and, in two-way models, additive rater effects with no
  subject × rater interaction): the confidence intervals and F tests rely on the analysis of
  variance; check that the spread of the differences between raters does not grow with the
  level of the measurement and that no extreme outlier drives the mean squares.
- **Complete rows**: subjects with a missing rating are left out and counted. If missing
  ratings occur preferentially on hard-to-measure subjects, reliability is overestimated.

### Step by step in Variance

1. Create a **One factor** (Column) table: one data set (column) per rater, one row per
   subject. If a column has replicates, the row mean is used.
2. Choose **Analysis › Agreement and Diagnostics › Intraclass Correlation (ICC)**.
3. **Options** tab:
   - "Model": "One-way random: each subject has its own raters", "Two-way random: the same
     raters, drawn from many possible ones" (default) or "Two-way mixed: the same raters, the
     only ones of interest";
   - "Type" (disabled for the one-way model): "Absolute agreement: the raters give the same
     values" (default) or "Consistency: the raters move together, shifts allowed";
   - "Unit": "Single rater" (default) or "Mean of the raters";
   - "ICC under the null hypothesis" (r0, 0 by default, from 0 to 0.99): value tested by the
     one-tailed F test of ICC > r0;
   - "Confidence level (%)" (95 by default); "Significant digits" and "P value format".
4. **Data sets** tab: tick the columns of the raters (all by default), then **OK**. With
   fewer than two raters, fewer than two complete subjects, or identical ratings everywhere,
   the analysis stops with a message.

### How it is calculated

For n complete subjects and k raters (rating xij of subject i by rater j), Variance shifts
the ratings by the first value (exact for close values, preserving digits on offset data)
and computes the mean squares of the one-way and two-way analyses of variance:

```
MSR = k · Σi (x̄i. − x̄..)² / (n − 1)                         between subjects, df = n − 1
MSW = Σi Σj (xij − x̄i.)² / [n (k − 1)]                     within subjects,  df = n (k − 1)
MSC = n · Σj (x̄.j − x̄..)² / (k − 1)                         between raters,   df = k − 1
MSE = Σi Σj (xij − x̄i. − x̄.j + x̄..)² / [(n − 1)(k − 1)]    residual,         df = (n − 1)(k − 1)
```

A sum of squares at or below the double-precision rounding floor (64ε)² · Σ x² is set to 0,
so raters who agree identically give an ICC of exactly 1. From these mean squares, the six
forms of McGraw and Wong (1996) — with the corresponding Shrout and Fleiss (1979) notation
in parentheses — are:

```
One-way random (absolute agreement)
  ICC(1)   [ICC(1,1)]  = (MSR − MSW) / [MSR + (k − 1) MSW]
  ICC(k)   [ICC(1,k)]  = (MSR − MSW) / MSR

Two-way consistency
  ICC(C,1) [ICC(3,1)]  = (MSR − MSE) / [MSR + (k − 1) MSE]
  ICC(C,k) [ICC(3,k)]  = (MSR − MSE) / MSR

Two-way absolute agreement
  ICC(A,1) [ICC(2,1)]  = (MSR − MSE) / [MSR + (k − 1) MSE + k (MSC − MSE) / n]
  ICC(A,k) [ICC(2,k)]  = (MSR − MSE) / [MSR + (MSC − MSE) / n]
```

**F test of ICC = r0 (one-tailed, ICC > r0)** and **confidence intervals** follow McGraw and
Wong (1996):

- For the one-way model (with MS = MSW, df2 = n (k − 1)) and two-way consistency (MS = MSE,
  df2 = (n − 1)(k − 1)), the F distribution is exact:
  ```
  F  = (MSR / MS) · (1 − r0) / [1 + (k − 1) r0]    (single)
  F  = (MSR / MS) · (1 − r0)                       (mean of k)
  FL = (MSR / MS) / F(1 − α/2; n − 1, df2) ;   FU = (MSR / MS) · F(1 − α/2; df2, n − 1)
  CI = [(FL − 1)/(FL + k − 1), (FU − 1)/(FU + k − 1)]   (single)
       [1 − 1/FL, 1 − 1/FU]                             (mean of k)
  ```
- For two-way absolute agreement, let r1 = r0 for a single rater or r1 = r0 / [k − r0 (k − 1)]
  for the mean of k raters, a = k r1 / [n (1 − r1)] and b = 1 + k r1 (n − 1) / [n (1 − r1)].
  Then F = MSR / (a MSC + b MSE) on df1 = n − 1 and Satterthwaite denominator degrees of
  freedom v = (a MSC + b MSE)² / [(a MSC)² / (k − 1) + (b MSE)² / ((n − 1)(k − 1))]. The
  confidence interval of ICC(A,1) uses the same Satterthwaite degrees of freedom evaluated at
  the sample ICC(A,1), with C = k MSC + (k n − k − n) MSE:
  ```
  lower = n (MSR − FL MSE) / (FL C + n MSR) ;   FL = F(1 − α/2; n − 1, v)
  upper = n (FU MSR − MSE) / (C + n FU MSR) ;   FU = F(1 − α/2; v, n − 1)
  ```
  For ICC(A,k), the confidence interval is the Spearman-Brown transform k r / [1 + (k − 1) r]
  of the ICC(A,1) bounds (Shrout and Fleiss, 1979), matching `DescTools::ICC` and `psych::ICC`.

The "Reliability" row places the ICC on the guideline of Koo and Li (2016): below 0.50 poor,
0.50 to 0.75 moderate, 0.75 to 0.90 good, above 0.90 excellent. As with kappa, Koo and Li
recommend judging reliability from the **confidence interval** rather than the point estimate
alone.

### Reading the results

- "ICC" tab ("Value" column): "Input table", "Model", "Type", "Unit", "Form (McGraw and Wong,
  1996)" and "Form (Shrout and Fleiss, 1979)" (when the chosen combination matches one of the
  six Shrout-Fleiss forms);
  - "Intraclass correlation": "ICC", "95% CI of ICC" (the percentage follows the confidence
    level) and "Reliability (Koo and Li, 2016)";
  - "Test of ICC = r0": "r0", "F", "DFn", "DFd", "P value (one-tailed, ICC > r0)" and
    "Significance code";
  - "Analysis of variance": "Mean square between subjects" and either "Mean square within
    subjects" (one-way) or "Mean square between raters" and "Residual mean square" (two-way);
  - "Sample size": "Number of subjects", "Subjects left out (a value is missing)" and "Number
    of raters".
- "All forms" tab: all six Shrout and Fleiss (1979) forms side by side — ICC(1,1), ICC(2,1),
  ICC(3,1), ICC(1,k), ICC(2,k) and ICC(3,k) — each with its confidence interval and its F
  test of ICC = 0.
- "Narrative results" tab: the chosen ICC with its confidence interval on the Koo and Li
  scale and the conclusion of the test against r0, in plain language.

### Worked example

Sample "Three raters measuring the same knee angles (ICC)" of the **One factor** table: three
raters (A, B and C) measured the knee flexion angle (degrees) of the same 15 patients. Rater
B reads systematically about 4 to 5 degrees higher than raters A and C (column means: 121.5°,
125.9° and 120.2°). The table begins as follows:

```
             Rater A   Rater B   Rater C
Patient 1      125       134       125
Patient 2      119       122       113
Patient 3      118       122       119
Patient 4      104       108       100
Patient 5      129       132       127
…
```

With the default options (two-way random, absolute agreement, single rater, r0 = 0), Variance
displays:

```
ICC                                             Value
Model                                           Two-way random effects
Type                                            Absolute agreement
Unit                                            Single rater
Form (McGraw and Wong, 1996)                    ICC(A,1)
Form (Shrout and Fleiss, 1979)                  ICC(2,1)
ICC                                             0.9222
95% CI of ICC                                   0.5873 to 0.9785
Reliability (Koo and Li, 2016)                  Excellent
r0                                              0
F                                               105.2
DFn                                             14
DFd                                             28
P value (one-tailed, ICC > r0)                  <0.0001
Mean square between subjects                    477.7
Mean square between raters                      136.1
Residual mean square                            4.543
Number of subjects                              15
Subjects left out (a value is missing)          0
Number of raters                                3

All forms                                                        ICC      95% CI               F       DFn   DFd   P value
ICC(1,1): one-way random, single rater                           0.9208   0.8271 to 0.97       35.89   14    30    <0.0001
ICC(2,1): two-way random, absolute agreement, single rater       0.9222   0.5873 to 0.9785     105.2   14    28    <0.0001
ICC(3,1): two-way mixed, consistency, single rater               0.972    0.9352 to 0.9897     105.2   14    28    <0.0001
ICC(1,k): one-way random, mean of the raters                     0.9721   0.9349 to 0.9898     35.89   14    30    <0.0001
ICC(2,k): two-way random, absolute agreement, mean of the raters 0.9726   0.8102 to 0.9927     105.2   14    28    <0.0001
ICC(3,k): two-way mixed, consistency, mean of the raters         0.9905   0.9774 to 0.9965     105.2   14    28    <0.0001
```

**By hand:**

```
MSR = 477.70,   MSC = 136.07,   MSE = 4.543,   MSW = 13.31   (n = 15, k = 3)
ICC(A,1) = (477.70 − 4.543) / [477.70 + 2 × 4.543 + 3 × (136.07 − 4.543) / 15]
         = 473.16 / (477.70 + 9.086 + 26.305) = 473.16 / 513.10 = 0.9222
ICC(C,1) = (477.70 − 4.543) / (477.70 + 2 × 4.543) = 473.16 / 486.79 = 0.9720
ICC(A,3) = (477.70 − 4.543) / [477.70 + (136.07 − 4.543) / 15] = 473.16 / 486.47 = 0.9726
F        = 477.70 / 4.543 = 105.2   (df1 = 14, df2 = 28, P < 0.0001)
```

**Interpretation.** For a single rater, absolute agreement is ICC(A,1) = 0.92, which looks
excellent, yet its 95% confidence interval extends down to 0.59 (moderate to excellent). The
reason is visible in the ANOVA mean squares: MSC = 136.1 is thirty times larger than the
residual mean square MSE = 4.54, reflecting the systematic +4° shift of rater B. Under
consistency, which sets that shift aside, ICC(C,1) rises to 0.97 (95% CI 0.94 to 0.99): the
raters track differences between patients very precisely, and recalibrating rater B would
tighten absolute agreement markedly.

### Reporting

"Three raters independently measured knee flexion angles in 15 patients. For a single rater,
absolute agreement was ICC(A,1) = 0.92 (two-way random-effects model; 95% CI 0.59 to 0.98;
F(14, 28) = 105.2, P < 0.0001), whereas consistency was ICC(C,1) = 0.97 (95% CI 0.94 to
0.99), reflecting a systematic shift of about 4° for one rater."

### Common pitfalls

- **Reporting an ICC without saying which form was used**: always state the model (one-way,
  two-way random or mixed), the type (absolute agreement or consistency) and the unit (single
  or mean of k), or the McGraw-Wong notation such as ICC(A,1).
- **Picking the largest form from the "All forms" tab**: ICC(C,k) is almost always higher
  than ICC(A,1), because averaging k raters reduces noise and consistency ignores bias; choose
  the form from how the instrument will actually be used, before looking at the numbers.
- **Ignoring the confidence interval**: with few raters (k = 2 or 3) and systematic bias
  between raters, the lower bound of ICC(A,1) can be far below the point estimate.
- **Comparing ICCs across populations with different ranges**: a wide range of patient values
  inflates the ICC without making the measurement any more accurate.
- **Testing only against r0 = 0**: P < 0.0001 against 0 merely shows that reliability is not
  zero; set r0 to a meaningful minimum (for instance 0.50 or 0.75) or read the lower bound of
  the confidence interval.
- **Using Pearson's r instead of an ICC**: r ignores systematic shifts and scaling differences
  between raters and only handles two raters at a time.

---

## Cronbach's Alpha and McDonald's Omega

A clinical questionnaire sums eight Likert items to measure fatigue, anxiety or quality of
life. Before trusting that total score, you want to know whether the items actually measure
the same underlying construct cleanly, whether any item was reverse-worded and forgotten
during scoring, and whether dropping a noisy item would strengthen the scale.

**Cronbach's alpha** (Cronbach, 1951) compares the sum of the individual item variances with
the variance of the total score. When the items move together, their covariances inflate the
total variance well above the sum of item variances and alpha approaches 1; when they are
uncorrelated, alpha is 0. Variance also reports **standardized alpha** (computed on the
correlation matrix, i.e. after scaling every item to unit variance) and the exact **Feldt
(1965) confidence interval** for raw alpha.

Because Cronbach's alpha assumes that every item has the same true-score loading on a single
common factor (*essential tau-equivalence*), it underestimates reliability when items have
unequal loadings. **McDonald's omega total** (McDonald, 1999) relaxes that assumption by
fitting a one-factor maximum-likelihood factor model to the item correlation matrix and
computing the proportion of total-score variance explained by the common factor.

### When to use it

- You have **two or more quantitative or ordinal items** (such as Likert scores 1–5 or 0–10,
  or binary 0/1 test items) answered by the same respondents and combined into a total or
  average score.
- You want to check **internal consistency**, identify **reverse-worded items** that were not
  re-coded before summing, and inspect per-item diagnostics (item-rest correlation, alpha if
  dropped, one-factor loadings).
- Not for agreement between raters measuring the same quantitative variable on the same
  scale: use **Intraclass Correlation (ICC)** above.
- Not for nominal categories rated by observers: use **Cohen's Kappa** or **Fleiss' Kappa**.
- **McDonald's omega** requires at least three non-collinear items; with only two items,
  Variance reports Cronbach's alpha, the Feldt interval and item diagnostics, and notes that
  omega is unavailable.

### Assumptions and checks

- **Unidimensionality**: both alpha and omega total summarize a single common factor. A
  small goodness-of-fit P value (for four or more items) warns that the items may span more
  than one dimension; high alpha alone does **not** prove unidimensionality.
- **Independent respondents and uncorrelated item errors**: correlated residuals (for
  example, pairs of nearly rephrased questions) artificially inflate alpha and omega.
- **Same direction of scoring**: an item worded in the opposite direction (e.g. "I feel full
  of energy" inside a fatigue scale) correlates negatively with the other items and drags
  Cronbach's alpha down dramatically. Leave **Reverse-scored items** on *Keep items as
  entered* first to inspect which items are flagged, then confirm their wording before
  enabling automatic reversal.
- **Complete rows**: respondents with any missing item are left out and counted. Every item
  must have non-zero variance across complete respondents.
- **Heywood boundary**: when one item dominates the one-factor solution, maximum-likelihood
  uniqueness hits the lower bound (0.005). Variance warns when a Heywood case occurs so omega
  can be interpreted cautiously.

### Step by step in Variance

1. Create a **Multivariable** table (or a **One factor** table): one row per respondent, one
   numeric column per item. Label or categorical columns in a Multivariable table are ignored.
2. Choose **Analysis › Agreement and Diagnostics › Cronbach's Alpha and McDonald's Omega**.
3. **Options** tab:
   - "Items to include": leave empty to include every selected numeric item column, or pick a
     subset;
   - "Reverse-scored items": "Keep items as entered (flag negatively correlated items)"
     (default) or "Automatically reverse negatively correlated items" (replaces each flagged
     item x by min(x) + max(x) − x, matching `psych::alpha(check.keys = TRUE)`);
   - "Confidence level (%)" (95 by default); "Significant digits" and "P value format".
4. **Data sets** tab, then **OK**. Variance produces two result tables, a narrative summary,
   and an output table (*Item diagnostics*) ready to plot item-rest correlations and alpha if
   dropped side by side.

### How it is calculated

For n complete respondents and k items with sample covariance matrix S (divisor n − 1),
item standard deviations sj = √Sjj, and correlation matrix R:

```
raw alpha            α     = [k / (k − 1)] · (1 − Σ Sjj / Σij Sij)
mean inter-item r    r̄     = (Σi≠j Rij) / [k (k − 1)]
standardized alpha   αstd  = k r̄ / [1 + (k − 1) r̄]

Feldt (1965) CI      df1 = n − 1,   df2 = (n − 1)(k − 1)
                     lower = 1 − (1 − α) · F(1 − γ/2; df1, df2)
                     upper = 1 − (1 − α) · F(γ/2; df1, df2)
```

For each item j, the **item-total correlation** is the Pearson correlation between item j and
the total score; the **item-rest correlation** correlates item j with the sum of the other
k − 1 items (avoiding the part-whole inflation of including item j in its own sum); and
**alpha if dropped** recomputes raw and standardized alpha on the remaining k − 1 items.
Reversal flags follow the signs of the leading eigenvector of R (oriented so its sum is
positive), matching `psych::alpha(check.keys = TRUE)`.

For k ≥ 3 non-collinear items, **McDonald's omega total** fits the one-factor ML model
R ≈ λ λ' + diag(ψ) with uniquenesses ψ ∈ [0.005, 1] by minimizing the Jöreskog (1967)
concentrated discrepancy f(ψ) via multi-start L-BFGS (matching `stats::factanal(factors = 1)`):

```
standardized omega   ωstd = (Σ λj)² / [ (Σ λj)² + Σ ψj ]
raw omega            ωraw = (Σ sj λj)² / [ (Σ sj λj)² + Σ sj² ψj ]
goodness-of-fit      χ²   = [ (n − 1) − (2k + 5)/6 − 2/3 ] · f(ψ̂),   df = k(k − 3)/2   (k ≥ 4)
```

### Reading the results

- "Reliability" tab ("Value" column):
  - "Cronbach's alpha": "Cronbach's alpha (raw)", "Standardized alpha", "95% CI of alpha
    (Feldt)" and "Mean inter-item correlation";
  - "McDonald's omega (1-factor ML)": "McDonald's omega total (raw)", "McDonald's omega total
    (standardized)", "One-factor model status", and (for k ≥ 4) "Goodness-of-fit chi-square",
    "Goodness-of-fit df" and "Goodness-of-fit P value";
  - "Scale summary": "Number of items", "Complete respondents", "Respondents left out
    (missing values)", "Total score mean", "Total score SD", and "Items flagged for reversal"
    (or "Items reversed automatically").
- "Item diagnostics" tab: one row per item with "Mean", "SD", "Item-total r", "Item-rest r",
  "Alpha if dropped (raw)", "Alpha if dropped (std.)", "1-factor loading", "Uniqueness" and
  "Status" (`OK`, `Check reversal`, or `Reversed`).
- "Narrative results" tab: alpha with its Feldt interval, omega, any flagged or reversed
  items, and whether dropping a single item would raise alpha noticeably.

### Worked example

Sample "Eight-item fatigue questionnaire with one reversed item (Cronbach's alpha)" of the
**Multivariable** table: 50 respondents rated eight fatigue items (Q1 to Q8) on a 1–5 Likert
scale. Item Q5 ("I feel full of energy") is worded in the opposite direction to the other
seven items and was left unreversed in the raw sheet.

With the default options (*Keep items as entered*), Variance flags Q5 immediately:

```
Reliability                                Value
Cronbach's alpha (raw)                     0.7882
Standardized alpha                         0.8016
95% CI of alpha (Feldt)                    0.6863 to 0.8665
Mean inter-item correlation                0.3356
McDonald's omega total (raw)               0.9159
McDonald's omega total (standardized)      0.9153
One-factor model status                    Converged
Goodness-of-fit chi-square                 16.04
Goodness-of-fit df                         20
Goodness-of-fit P value                    0.7143
Number of items                            8
Complete respondents                       50
Total score mean                           23.76
Total score SD                             4.976
Items flagged for reversal                 Q5
```

In the "Item diagnostics" tab, Q1–Q4 and Q6–Q8 all have item-rest correlations between 0.684
and 0.880 and loadings between 0.752 and 0.906, whereas **Q5** has item-rest r = −0.8673,
1-factor loading = −0.8847, status `Check reversal`, and dropping Q5 alone would raise raw
alpha from 0.7882 to 0.9414.

Switching **Reverse-scored items** to *Automatically reverse negatively correlated items*
re-codes Q5 as 6 − Q5 (min 1 + max 5 − x) and gives:

```
Reliability                                Value
Cronbach's alpha (raw)                     0.9512
Standardized alpha                         0.9512
95% CI of alpha (Feldt)                    0.9278 to 0.9693
Mean inter-item correlation                0.7090
McDonald's omega total (raw)               0.9543
McDonald's omega total (standardized)      0.9520
Goodness-of-fit chi-square                 16.04   (df = 20, P = 0.7143)
Total score mean                           23.64
Total score SD                             6.770
Items reversed automatically               Q5
```

**Interpretation.** Leaving one reverse-worded item unreversed cut raw Cronbach's alpha from
0.95 to 0.79 and halved the mean inter-item correlation (from 0.71 to 0.34). Once Q5 is
properly reversed, all eight items show strong positive item-rest correlations (0.727 to
0.887), no item improves alpha if dropped, both alpha (0.951) and McDonald's omega (0.954)
agree closely, and the one-factor goodness-of-fit test (χ² = 16.04, df = 20, P = 0.71) is
consistent with a single fatigue dimension.

### Reporting

"Internal consistency of the 8-item fatigue scale was assessed in 50 respondents after
reverse-scoring the positively worded item Q5. Cronbach's alpha was 0.951 (95% Feldt CI
0.928 to 0.969; mean inter-item r = 0.709) and McDonald's omega total was 0.954 (one-factor
ML goodness-of-fit χ²(20) = 16.04, P = 0.71). Corrected item-rest correlations ranged from
0.73 to 0.89."

### Common pitfalls

- **Forgetting to reverse negatively worded items**: one unreversed item cancels covariances
  and can drag alpha down dramatically or even turn it negative.
- **Equating high alpha with unidimensionality**: adding many items inflates alpha even when
  the questionnaire actually measures two or three distinct constructs. Inspect the
  one-factor goodness-of-fit test and mean inter-item correlation alongside alpha.
- **Chasing alpha above 0.95**: very high alpha often signals redundant items that ask the
  same question in slightly different words rather than better clinical coverage.
- **Using alpha alone when loadings vary widely**: report McDonald's omega total alongside
  alpha so unequal factor loadings do not distort the reliability estimate.
- **Auto-reversing blindly without checking item wording**: a negative correlation can also
  signal a poorly written or off-construct item rather than intentional reverse wording.

## References

Books:

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Fleiss JL, Levin B, Paik MC. *Statistical Methods for Rates and Proportions*, 3rd ed.
  Wiley, 2003.
- McDonald RP. *Test Theory: A Unified Treatment*. Lawrence Erlbaum Associates, 1999.

Articles:

- Cronbach LJ. Coefficient alpha and the internal structure of tests. *Psychometrika*
  1951;16:297-334.
- Feldt LS. The approximate sampling distribution of Kuder-Richardson reliability coefficient
  twenty. *Psychometrika* 1965;30:357-370.
- Jöreskog KG. Some contributions to maximum likelihood factor analysis. *Psychometrika*
  1967;32:443-482.

- Cohen J. A coefficient of agreement for nominal scales. *Educational and Psychological
  Measurement* 1960;20:37-46.
- Cohen J. Weighted kappa: nominal scale agreement with provision for scaled disagreement or
  partial credit. *Psychological Bulletin* 1968;70:213-220.
- Fleiss JL, Cohen J, Everitt BS. Large sample standard errors of kappa and weighted kappa.
  *Psychological Bulletin* 1969;72:323-327.
- Fleiss JL, Cohen J. The equivalence of weighted kappa and the intraclass correlation
  coefficient as measures of reliability. *Educational and Psychological Measurement*
  1973;33:613-619.
- Fleiss JL. Measuring nominal scale agreement among many raters. *Psychological Bulletin*
  1971;76:378-382.
- Fleiss JL, Nee JCM, Landis JR. Large sample variance of kappa in the case of different sets
  of raters. *Psychological Bulletin* 1979;86:974-977.
- Scott WA. Reliability of content analysis: the case of nominal scale coding. *Public
  Opinion Quarterly* 1955;19:321-325.
- Cicchetti DV, Allison T. A new procedure for assessing reliability of scoring EEG sleep
  recordings. *American Journal of EEG Technology* 1971;11:101-110.
- Landis JR, Koch GG. The measurement of observer agreement for categorical data.
  *Biometrics* 1977;33:159-174.
- Feinstein AR, Cicchetti DV. High agreement but low kappa: I. The problems of two
  paradoxes. *Journal of Clinical Epidemiology* 1990;43:543-549.
- Sim J, Wright CC. The kappa statistic in reliability studies: use, interpretation, and
  sample size requirements. *Physical Therapy* 2005;85:257-268.
- Shrout PE, Fleiss JL. Intraclass correlations: uses in assessing rater reliability.
  *Psychological Bulletin* 1979;86:420-428.
- McGraw KO, Wong SP. Forming inferences about some intraclass correlation coefficients.
  *Psychological Methods* 1996;1:30-46 (correction: 1996;1:390).
- Koo TK, Li MY. A guideline of selecting and reporting intraclass correlation coefficients
  for reliability research. *Journal of Chiropractic Medicine* 2016;15:155-163.
