# Choisir une analyse

Ce chapitre aide à passer d'une question scientifique à l'analyse de Variance qui y
répond. Il ne remplace pas la réflexion sur le plan d'expérience : le bon test se choisit
**avant** de recueillir les données, d'après la question et la structure de l'expérience,
et non d'après le résultat obtenu. Les définitions utilisées ici (apparié, paramétrique,
comparaisons multiples…) sont expliquées au chapitre « Principes de statistique ».

## Les questions à se poser

1. **Quel est le but ?** Décrire, comparer des groupes, relier deux variables, prédire,
   ajuster un modèle, mesurer un accord entre méthodes, évaluer un test diagnostique,
   résumer de nombreuses variables, regrouper des individus.
2. **Quelle est la variable étudiée ?** Quantitative continue, comptage, ordinale (score),
   binaire ou catégorielle, temps jusqu'à un événement (avec censure).
3. **Combien de groupes ou de conditions ?** Un groupe comparé à une valeur théorique, deux
   groupes, trois ou plus, un ou plusieurs facteurs.
4. **Les mesures sont-elles indépendantes ?** Ou appariées (même sujet, même expérience,
   paires assorties), répétées dans le temps, emboîtées (réplicats techniques dans une
   unité expérimentale) ?
5. **Quelle distribution ?** À peu près normale, lognormale (le logarithme est normal),
   franchement asymétrique ou ordinale ; avec quelle taille d'échantillon ?
6. **Quel type de table ?** La structure des données détermine le type de table
   Variance, et donc les analyses proposées : le menu **Analyser** grise celles qui ne
   conviennent pas à la table active, et la fenêtre **Analyse › Choisir une analyse…** (« Which
   analysis? ») les présente par famille, avec leur description en info-bulle.

## Du but à l'analyse

| But | Type de table | Analyse Variance (menu **Analyser**) |
|---|---|---|
| Décrire un échantillon | One factor, XY, Two factors, Nested, Multivariable | **Décrire et explorer › Statistiques descriptives** |
| Décrire une distribution | One factor, XY, Two factors | **Décrire et explorer › Distribution de fréquences** |
| Vérifier la normalité | One factor | **Décrire et explorer › Tests de normalité** |
| Comparer une moyenne ou une médiane à une valeur | One factor | **Comparer des groupes › Tests sur un échantillon** |
| Comparer deux groupes | One factor | **Comparer des groupes › Comparaisons de deux groupes** |
| Montrer qu'un groupe est équivalent ou non inférieur à une référence | One factor | **Comparer des groupes › Tests d'équivalence et de non-infériorité** |
| Comparer trois groupes ou plus | One factor | **Comparer des groupes › ANOVA à un facteur** |
| Deux ou trois facteurs | Two factors | **Comparer des groupes › ANOVA à deux facteurs**, **Three-Way ANOVA** |
| Comparer des groupes en tenant compte d'une covariable (valeur initiale, âge) | XY | **Comparer des groupes › Analyse de covariance (ANCOVA)** |
| Deux groupes, une variable par ligne (omique) | Two factors | **Comparer des groupes › Tests t ligne par ligne** |
| Réplicats techniques emboîtés | Nested | **Comparer des groupes › Test t emboîté**, **Nested One-way ANOVA** |
| Comparer des proportions | Contingency | **Comparer des groupes › Tests sur une table de contingence** |
| Comparer une répartition à une répartition attendue | Proportions, One factor | **Décrire et explorer › Fréquences observées et attendues** |
| Comparer des survies | Survival | **Survie › Courbes de survie (Kaplan-Meier)** |
| Relier deux variables | XY, One factor, Multivariable | **Décrire et explorer › Corrélation** |
| Relier deux variables en ajustant sur des facteurs de confusion | Multivariable | **Décrire et explorer › Corrélation partielle** |
| Prédire Y à partir de X | XY | **Courbes et régression › Régression linéaire simple**, **Simple Logistic Regression** |
| Prédire avec plusieurs variables | Multivariable | **Courbes et régression › Régression linéaire multiple**, **Multiple Logistic Regression**, **Cox Proportional Hazards Regression** |
| Ajuster une courbe, un modèle | XY | **Courbes et régression › Régression non linéaire**, **Standard Curve Interpolation**, **Smoothing Curve (Spline, LOWESS)** |
| Accord entre deux méthodes de mesure | One factor ; XY | **Comparer des groupes › Concordance de Bland-Altman**, **Concordance de Lin** ; **Courbes et régression › Régression de Deming** |
| Accord entre évaluateurs (catégories) | Contingency ; Multivariable | **Comparer des groupes › Kappa de Cohen (deux évaluateurs)** ; **Kappa de Fleiss (plusieurs évaluateurs)** |
| Fiabilité de notes quantitatives | One factor | **Comparer des groupes › Corrélation intraclasse (ICC)** |
| Cohérence interne d'un questionnaire ou d'une échelle | Multivariable, One factor | **Comparer des groupes › Alpha de Cronbach et oméga de McDonald** |
| Performance d'un test diagnostique | One factor ; Contingency | **Comparer des groupes › Courbe ROC** ; Contingency Table Tests avec « Diagnostic measures (sensitivity, specificity, predictive values) » |
| Comparer deux tests diagnostiques ou plus (courbes ROC) | Multivariable | **Comparer des groupes › Comparer des courbes ROC (DeLong)** (plusieurs marqueurs chez les mêmes sujets, ou un marqueur dans des groupes indépendants) |
| Réduire le nombre de variables | Multivariable | **Décrire et explorer › Analyse en composantes principales (ACP)** |
| Regrouper des individus | Multivariable | **Classification › Classification hiérarchique**, **K-means Clustering** |
| Analyser une liste de P | One factor | **Décrire et explorer › Valeurs P multiples (FDR)** |
| Planifier (puissance) | aucune | **Outils › Calculateurs…** › « Puissance et taille d’échantillon » (test t, deux proportions, ANOVA à un facteur, corrélation, survie log-rank) ; pour les autres plans, **Simuler › Groupes aléatoires** puis **Monte Carlo Simulation** |

Les analyses de la famille **Prepare Data** (Transform, Normalize, Outlier Detection,
Baseline Subtraction and Column Arithmetic…) préparent les données ; elles ne testent rien.

## Comparer des moyennes ou des médianes

### Tableau de décision

| Plan | Données normales (ou normales après logarithme) | Données non normales, ordinales, ou valeurs extrêmes |
|---|---|---|
| Un groupe contre une valeur théorique | test t à un échantillon (« One sample t test » ; « One sample t test on logarithms (ratio) ») | « Wilcoxon signed rank test » |
| Deux groupes indépendants | test t non apparié ; correction de Welch si les SD peuvent différer ; test t sur les logarithmes (rapport des moyennes géométriques) | Mann-Whitney ; Kolmogorov-Smirnov pour comparer des distributions entières |
| Deux mesures appariées | test t apparié ; test t apparié des rapports (« Lognormal ») | Wilcoxon apparié (matched-pairs signed rank) |
| Équivalence ou non-infériorité, à une marge près | tests d'équivalence et de non-infériorité (deux groupes, données appariées ou valeur de référence ; différence ou rapport) | pas d'équivalent |
| Trois groupes ou plus, indépendants | ANOVA à un facteur ; Brown-Forsythe et Welch si les SD diffèrent ; puis comparaisons multiples (ou tendance linéaire pour des groupes ordonnés) | Kruskal-Wallis, puis test de Dunn ; **Jonckheere-Terpstra** pour une tendance ordonnée entre colonnes (doses) |
| Trois conditions ou plus, appariées ou répétées | ANOVA à mesures répétées (correction de Geisser-Greenhouse) ; modèle mixte si des valeurs manquent | Friedman, puis test de Dunn |
| Deux facteurs croisés | ANOVA à deux facteurs (mesures répétées sur un ou deux facteurs, modèle mixte) | pas d'équivalent non paramétrique dans Variance |
| Trois facteurs | ANOVA à trois facteurs | pas d'équivalent |
| Groupes indépendants et une covariable quantitative | analyse de covariance (ANCOVA) | pas d'équivalent |
| Deux groupes, nombreuses variables (une par ligne) | t tests multiples (Welch ou SD commun), avec FDR | Mann-Whitney par ligne, avec FDR |
| Réplicats techniques dans des unités | t test emboîté, ANOVA emboîtée (modèle mixte) | pas d'équivalent |

### Les réglages correspondants

**Two-Group Comparisons**, onglet « Experimental Design » :

- « Experimental design » : « Unpaired » ou « Paired » ;
- « Distribution of the data » : « Gaussian: parametric test », « Lognormal: test on
  logarithms (ratio) » ou « Not Gaussian: nonparametric test » ;
- « Unpaired parametric test » : « Unpaired t test (equal SDs) » ou « Welch's t test (unequal SDs) » ;
- « Unpaired nonparametric test » : « Mann-Whitney test (ranks) » ou
  « Kolmogorov-Smirnov test (distributions) » ;
- « First column (A) » et « Second column (B) » : les deux colonnes comparées (la
  différence est B − A) ; onglet « Options » : « P value » (bilatéral ou unilatéral).

**One-Way ANOVA** : « Experimental design » (« No pairing (independent groups) » ou « Paired or repeated measures (one subject per row) ») ; « Distribution of the residuals » (« Gaussian: ANOVA », « Lognormal: ANOVA on
logarithms », « Not Gaussian: nonparametric test (Kruskal-Wallis / Friedman) ») ; « Equal SDs
assumed » (« Equal SDs: ordinary ANOVA » ou « Unequal SDs: Brown-Forsythe and Welch ANOVA ») ; onglet « RM Design » pour les mesures répétées (« Repeated measures: analysis
method », « Repeated measures: assume sphericity? ») ; onglet « Multiple Comparisons »
(quelles comparaisons et quel test).

### Points de décision

- **Apparié ou non** : la question porte sur le plan, pas sur les valeurs. Si chaque ligne
  de la table correspond à un même sujet, une même expérience ou une même paire, le plan
  est apparié.
- **Welch** : le test t de Welch reste valide que les SD soient égaux ou non ; il ne perd
  presque rien quand ils sont égaux. Il est le choix prudent quand les groupes ont des
  tailles différentes.
- **Lognormal** : des concentrations, titres, rapports ou durées sont souvent lognormaux ;
  comparer leurs logarithmes revient à comparer des moyennes géométriques, et l'effet se lit
  comme un rapport (par exemple « 2,1 fois plus élevé »).
- **Non paramétrique** : préférez-le pour des scores ordinaux, des données bornées ou des
  valeurs extrêmes attendues, pas parce qu'un test de normalité est « significatif » avec
  très peu de données. Avec 3 valeurs par groupe, Mann-Whitney ne peut pas donner P < 0,05.
- **Trois groupes ou plus** : ne faites pas une série de tests t ; utilisez l'ANOVA et ses
  comparaisons multiples (Tukey pour toutes les paires, Dunnett contre un témoin…), ou
  limitez-vous à quelques comparaisons planifiées corrigées.
- **Mesure avant et après traitement dans plusieurs groupes** : comparez les valeurs finales
  ajustées sur la valeur initiale par une **analyse de covariance**, plutôt que les valeurs
  finales seules ou les différences.
- **Données résumées** : le test t non apparié paramétrique accepte une table saisie en
  moyenne, SD et n ; les tests appariés et non paramétriques et l'ANOVA à un facteur exigent
  les valeurs individuelles.

## Comparer des proportions et des effectifs

| Situation | Analyse et réglage |
|---|---|
| Une proportion comparée à une valeur théorique (deux catégories) | **Observed vs. Expected Frequencies**, « Binomial test (two categories) » (test binomial exact) ; IC : **Outils › Calculateurs…** › « IC d’une proportion » |
| Répartition en k catégories comparée à une répartition attendue | **Observed vs. Expected Frequencies**, « Chi-square goodness of fit » |
| Deux groupes, issue binaire (table 2 × 2) | **Contingency Table Tests** : test exact de Fisher (choix automatique pour une 2 × 2), risque relatif, odds ratio, NNT |
| Plus de deux groupes ou issues (table r × c) | **Contingency Table Tests**, « Chi-square » ou « Fisher's exact test » (exact de Freeman–Halton / Monte-Carlo à graine fixe quand des effectifs attendus sont faibles) |
| Groupes ordonnés (doses croissantes) et issue binaire | « Chi-square test for trend » (Cochran-Armitage) |
| Test diagnostique contre une référence | table 2 × 2, « Diagnostic measures (sensitivity, specificity, predictive values) » |
| Issue binaire expliquée par une ou plusieurs variables | **Simple Logistic Regression**, **Multiple Logistic Regression** |
| Comptages d'événements | **Multiple Linear Regression** avec « Poisson (Y is a count) », ou « Negative binomial (overdispersed count) » quand la variance des comptages dépasse leur moyenne ; régression non linéaire avec « Poisson regression » |
| Proportions appariées (mêmes sujets deux fois) | **Comparer des groupes › Test de McNemar (proportions appariées)** (table Contingency des paires) |
| Réponses binaires répétées (mêmes sujets, trois conditions ou plus) | **Comparer des groupes › Test Q de Cochran (proportions répétées)** (colonnes 0/1, avec comparaisons de McNemar par paires) |
| Tables 2 × 2 stratifiées (ajustées sur le centre, l'âge, le sexe) | **Comparer des groupes › Tables 2×2 stratifiées (Cochran-Mantel-Haenszel)** (rapport des cotes commun + test d'homogénéité de Breslow-Day, effectifs agrégés ou lignes individuelles) |

Le khi-deux est une approximation : Variance affiche un avertissement quand un effectif
attendu est inférieur à 5 ; le test exact de Fisher n'a pas cette limite (exact pour les tables
2 × 2 et les petites tables r × c, Monte-Carlo à graine fixe pour les très grandes tables
r × c). Les tables de contingence contiennent des **effectifs** (entiers), jamais des
pourcentages ni des moyennes.

Exemple 1 (table d'exemple **Contingency** « Treatment and outcome (2×2) ») : 15 malades
sur 100 traités contre 32 sur 100 sous placebo. Test exact de Fisher bilatéral : P =
0,0072 ; risque relatif 0,469 (IC à 95 % 0,271 à 0,810) ; odds ratio 0,375 (0,188 à
0,749) ; différence de risques −0,17 (−0,282 à −0,053), soit un NNT de 5,9. Le khi-deux
avec correction de Yates donne χ² = 7,12 (1 ddl), P = 0,0076.

Exemple 2 (table d'exemple **Proportions** « Distribution of categories », pois de
Mendel) : 315, 108, 101 et 32 graines comparées aux proportions 9:3:3:1. Dans **Observed vs. Expected Frequencies**, entrez « Expected values » = 9, 3, 3, 1 (les valeurs
sont ramenées au total de 556) :

```
attendus : 312,75   104,25   104,25   34,75
χ² = 2,25²/312,75 + 3,75²/104,25 + 3,25²/104,25 + 2,75²/34,75
   = 0,0162 + 0,1349 + 0,1013 + 0,2176 = 0,470        ddl = 4 − 1 = 3
P = 0,925
```

Les observations sont compatibles avec la loi 9:3:3:1 ; cela ne prouve pas qu'elle soit
exacte (l'IC des proportions dirait quels écarts restent possibles).

## Comparer des survies

| Question | Table | Analyse |
|---|---|---|
| Estimer la survie d'un ou plusieurs groupes, comparer les courbes | Survival (temps, code 1 = événement, 0 = censuré) | **Survival Curves (Kaplan-Meier)** : log-rank (Mantel-Cox), Gehan-Breslow-Wilcoxon, test de tendance du log-rank (trois groupes ou plus), hazard ratio, médianes de survie |
| Comparer les courbes deux à deux | Survival | même analyse, « Compare each pair of curves » avec correction de multiplicité |
| Tenir compte de plusieurs variables (âge, traitement, stade) | Multivariable | **Cox Proportional Hazards Regression** |

Le log-rank donne le même poids à tous les temps ; le test de Gehan-Breslow-Wilcoxon donne
plus de poids aux événements précoces, quand il reste beaucoup de sujets à risque. Choisissez
l'un des deux à l'avance. Les deux supposent une censure non informative (la raison de la
censure ne dépend pas du pronostic) ; le hazard ratio et le modèle de Cox supposent des
risques proportionnels.

## Relier deux variables

| Question | Analyse |
|---|---|
| Deux variables mesurées, sans rôle explicatif, relation linéaire | **Correlation**, « Pearson (assume Gaussian distribution) » |
| Relation monotone, données ordinales ou valeurs extrêmes | **Correlation**, « Spearman (nonparametric) » ou « Kendall's tau-b (nonparametric) » (P exact sur petits échantillons sans ex aequo, adapté aux nombreux ex aequo) |
| Association entre deux variables en contrôlant une ou plusieurs covariables | **Partial Correlation** (Pearson ou Spearman, sur une table Multivariable) |
| Prédire Y à partir de X (X fixé ou mesuré sans erreur notable) | **Simple Linear Regression** (pente, ordonnée à l'origine, comparaison de droites) |
| X et Y mesurés avec erreur (comparaison de méthodes) | **Deming Regression** (paramétrique, rapport d'erreurs connu) ou **Passing-Bablok Regression** (non paramétrique, résistante aux valeurs aberrantes) |
| Relation non linéaire décrite par un modèle | **Nonlinear Regression** |
| Courbe lisse sans modèle | **Smoothing Curve (Spline, LOWESS)** |
| Y binaire (0/1) en fonction de X | **Simple Logistic Regression** |

La corrélation mesure la force d'une association ; la régression décrit comment Y varie
avec X et permet de prédire. Ni l'une ni l'autre ne démontre une causalité, et un r
significatif peut correspondre à une relation faible quand n est grand (r² donne la part de
variance partagée).

## Prédire et expliquer avec plusieurs variables

Les tables **Multivariable** (une ligne par individu, une colonne par variable)
permettent :

- **Multiple Linear Regression** : Y continu (« Least squares ») ou comptage (« Poisson (Y
  is a count) », « Negative binomial (overdispersed count) ») en fonction de plusieurs prédicteurs, avec interactions possibles ;
- **Multiple Logistic Regression** : issue binaire 0/1 ; odds ratios, courbe ROC ;
- **Cox Proportional Hazards Regression** : temps de survie et événement ; hazard ratios ;
- **Principal Component Analysis (PCA)** avec « Dependent variable (PCR) » : régression sur
  composantes principales quand les prédicteurs sont très corrélés.

Règle empirique courante : prévoyez au moins une dizaine d'observations par coefficient
estimé (pour les régressions logistique et de Cox, une dizaine d'événements de la catégorie
la moins fréquente) ; avec moins, le modèle « apprend » le bruit et se généralise mal.

## Ajuster une courbe

| Situation | Analyse |
|---|---|
| Modèle connu (dose-réponse, liaison, cinétique enzymatique, décroissance exponentielle…) | **Nonlinear Regression** ; onglet « Compare » pour comparer deux modèles (« Extra sum-of-squares F test », AICc) ou les jeux de données |
| Doser des inconnues sur une courbe d'étalonnage | **Standard Curve Interpolation** |
| Droite | **Simple Linear Regression** |
| Lisser sans modèle, dériver, intégrer | **Smoothing Curve (Spline, LOWESS)** ; **Curve Smoothing, Derivative and Integral** |
| Aire sous une courbe (pharmacocinétique, pics) | **Area Under Curve** |
| Tracer une équation | **Function Curve** |

Voir le chapitre « Ajustement de courbes ».

## Accord, diagnostic, données multivariées

- **Accord entre deux méthodes de mesure** : **Bland-Altman Agreement** (biais et
  limites d'agrément) et **Lin's Concordance Correlation** (concordance autour de la droite
  d'identité, séparant précision et exactitude ; chapitre 19) ; **Deming Regression**
  (chapitre 16) et **Passing-Bablok Regression** (non paramétrique, résistante aux valeurs
  aberrantes, avec test cusum de linéarité ; chapitre 19) estiment la relation linéaire entre
  méthodes. Un coefficient de corrélation de Pearson élevé ne prouve pas l'accord : deux
  méthodes peuvent être parfaitement corrélées et différer systématiquement (Bland et Altman,
  1986).
- **Accord entre deux évaluateurs** qui classent les mêmes sujets : **Cohen's Kappa (Two
  Raters)** sur une table de contingence carrée (lignes = premier évaluateur, colonnes =
  second) ; kappa pondéré pour des catégories ordonnées (chapitre 22). Avec davantage
  d'évaluateurs : **Fleiss' Kappa (Several Raters)** sur une table Multivariable, une colonne
  par évaluateur (chapitre 22).
- **Fiabilité de notes quantitatives** données par deux évaluateurs ou plus (ou mesures
  répétées) : **Intraclass Correlation (ICC)** sur une table One factor, une colonne par
  évaluateur et une ligne par sujet (chapitre 22).
- **Test diagnostique quantitatif** : **ROC Curve** (colonnes « Control values » et
  « Patient values ») ; aire sous la courbe, sensibilité et spécificité à chaque seuil.
- **Test diagnostique binaire** : table 2 × 2 (test en lignes, référence en colonnes)
  analysée avec « Diagnostic measures (sensitivity, specificity, predictive values) ».
- **Réduire les dimensions** : **Principal Component Analysis (PCA)** (variables
  standardisées par défaut ; choix du nombre de composantes par analyse parallèle).
- **Regrouper des individus** : **Hierarchical Clustering** (dendrogramme, carte de
  chaleur) ou **K-means Clustering** (nombre de groupes fixé ; critères du coude et de la
  silhouette). Ce sont des méthodes exploratoires : elles trouvent toujours des groupes,
  même dans des données sans structure.

## Selon la taille de l'échantillon

- **Très petits n (moins de 5 à 6 par groupe)** : aucun test ne peut vérifier les
  hypothèses ; les tests non paramétriques ne peuvent pas atteindre de petits P. Appuyez le
  choix sur les connaissances préalables (données du même type, échelle logarithmique
  attendue) et présentez les valeurs individuelles.
- **n modérés (une dizaine à quelques dizaines)** : les tests paramétriques sont robustes
  aux écarts modérés à la normalité si les groupes sont équilibrés ; les valeurs extrêmes et
  une forte asymétrie restent problématiques.
- **Grands n** : presque tout devient « significatif » ; la taille de l'effet et son IC
  deviennent l'essentiel, et les tests de normalité rejettent des écarts sans importance.

## Exemples de choix

- *Poids de souris sauvages et knock-out (deux groupes d'animaux différents)* : **Two-Group Comparisons**, « Unpaired », test paramétrique, correction de Welch si les
  SD peuvent différer.
- *Pression artérielle de 10 patients avant et après traitement* : même analyse,
  « Paired ».
- *Pression artérielle avant et après traitement dans trois bras d'un essai* : **Analysis of
  Covariance (ANCOVA)** sur une table XY (pression initiale en X, un jeu de données par bras),
  table d'exemple « Blood pressure before and after three treatments (ANCOVA) ».
- *Charge virale (très asymétrique) dans trois groupes* : **One-Way ANOVA**, « Lognormal: ANOVA on logarithms », comparaisons de Tukey ;
  les moyennes et leurs différences sont alors exprimées en log10 : 10^différence donne le
  rapport des moyennes géométriques.
- *Score de douleur de 0 à 10 dans deux groupes* : Mann-Whitney.
- *Réponse à trois doses chez des mâles et des femelles* : **Two-Way ANOVA** sur une table Two factors (doses en lignes, sexes en colonnes), table d'exemple
  « Two-way ANOVA (3 rows × 2 data sets, triplicates) ».
- *Quatre mesures par animal, trois animaux par traitement* : **Nested t Test** (table
  Nested), et non un test t sur 12 valeurs par groupe.
- *Expression de 5000 gènes dans deux conditions* : **Row-by-Row t Tests** avec FDR (BKY).
- *Proportion de répondeurs dans deux bras d'un essai* : **Contingency Table Tests** ; rapportez la différence de risques ou le risque relatif avec son IC.
- *Temps jusqu'à la rechute avec des patients perdus de vue* : **Survival Curves (Kaplan-Meier)** ; jamais un test t sur les temps observés.
- *Concentration d'une hormone en fonction du temps, modèle exponentiel* : **Nonlinear Regression**.

## Quand ne pas faire de test

- **Pour décrire une population entière** (toutes les unités d'un registre exhaustif) : il
  n'y a pas d'incertitude d'échantillonnage à évaluer ; décrivez.
- **Pour comparer les groupes à l'inclusion d'un essai randomisé** : les différences sont
  par construction dues au hasard ; un test n'a pas de sens (Altman, 1985). Décrivez les
  groupes et discutez les déséquilibres importants.
- **Pour « prouver » l'absence de différence** : un P > 0,05 ne le permet pas. Fixez une
  marge d'équivalence avant l'étude et lancez **Comparer des groupes › Tests d'équivalence et
  de non-infériorité** (deux tests unilatéraux, TOST, chapitre « Comparer des groupes »), ce qui
  revient à vérifier que l'IC à 90 % de l'effet est entièrement compris entre les marges.
- **Quand les observations ne sont pas indépendantes et que le plan n'est pas modélisé**
  (réplicats techniques traités comme des sujets, mesures répétées traitées comme des
  groupes indépendants) : corrigez d'abord la structure de l'analyse.
- **Pour une seule unité expérimentale par groupe** : avec n = 1, la variabilité
  biologique n'est pas estimable, quel que soit le nombre de mesures techniques.
- **Pour choisir après coup la comparaison la plus frappante** : un test planifié après
  avoir regardé les données n'a plus le taux d'erreur annoncé ; présentez-le comme
  exploratoire ou corrigez pour toutes les comparaisons possibles.
- **Quand la question est d'estimer** (quelle est la taille de l'effet ?) : l'IC répond
  mieux qu'un test.

## Pièges fréquents

- Choisir le test d'après les résultats (essayer t, puis Mann-Whitney, puis une
  transformation) : c'est du P-hacking.
- Faire des tests t multiples au lieu d'une ANOVA et de comparaisons multiples.
- Analyser des pourcentages ou des moyennes dans une table de contingence.
- Confondre corrélation et accord, ou corrélation et causalité.
- Traiter des réplicats techniques comme des unités indépendantes (pseudo-réplication).
- Ignorer l'appariement, ou apparier des données qui ne le sont pas.
- Analyser des temps de survie censurés comme des valeurs ordinaires.
- Conclure à l'absence d'effet à partir d'un P > 0,05.

## Références

- Altman DG. Comparability of randomised groups. *Journal of the Royal Statistical
  Society, Series D (The Statistician)* 1985;34:125-136.
- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Agresti A. *Categorical Data Analysis*, 3e éd. Wiley, 2013.
- Bland JM, Altman DG. Statistical methods for assessing agreement between two methods of
  clinical measurement. *Lancet* 1986;327(8476):307-310.
- Conover WJ. *Practical Nonparametric Statistics*, 3e éd. Wiley, 1999.
- Hosmer DW, Lemeshow S, Sturdivant RX. *Applied Logistic Regression*, 3e éd. Wiley, 2013.
- Jolliffe IT. *Principal Component Analysis*, 2e éd. Springer, 2002.
- Kaufman L, Rousseeuw PJ. *Finding Groups in Data: An Introduction to Cluster Analysis*.
  Wiley, 1990.
- Kleinbaum DG, Klein M. *Survival Analysis: A Self-Learning Text*, 3e éd. Springer, 2012.
- Lazic SE, Clarke-Williams CJ, Munafò MR. What exactly is 'N' in cell culture and animal
  experiments? *PLoS Biology* 2018;16:e2005282.
- Motulsky HJ. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Motulsky HJ, Christopoulos A. *Fitting Models to Biological Data Using Linear and
  Nonlinear Regression*. Oxford University Press, 2004.
- Sokal RR, Rohlf FJ. *Biometry*, 4e éd. W. H. Freeman, 2012.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.
