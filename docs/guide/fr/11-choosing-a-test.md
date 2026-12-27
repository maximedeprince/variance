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
   Variance, et donc les analyses proposées : le menu **Analyse** grise celles qui ne
   conviennent pas à la table active, et la fenêtre **Analyse › Choisir une analyse…** les
   présente par famille, avec leur description en info-bulle.

## L'aide « Quel test choisir ? »

La fenêtre **Quel test choisir ?** pose les principales de ces questions, quatre au plus, et
mène à l'analyse, à ses réglages et au type de table. Elle s'ouvre par **Analyse › Quel test
choisir ?**, même sans table, par le bouton du même nom des fenêtres **Démarrer** et
**Choisir une analyse**, ou par la palette de commandes (Ctrl+K).

1. Cliquez votre but, puis répondez aux questions qui suivent. Les réponses restent affichées
   en haut ; **Modifier** revient sur l'une d'elles, et garde les suivantes tant qu'elles ont
   un sens.
2. La dernière page donne l'analyse et la raison de ce choix, ses **Paramètres**, la **Table
   de données** à préparer, et les **Autres choix** : version non paramétrique, dispersions
   différentes, groupes ordonnés… Un réglage « à indiquer » dépend de vos données : par
   exemple, les deux colonnes à comparer.
3. Si la table active convient, **Ouvrir l’analyse** ouvre ses réglages déjà remplis ; rien
   n'est calculé avant **OK**. Sinon, la fenêtre dit pourquoi, propose les tables du projet
   qui conviennent, et **Créer cette table…** ouvre **Démarrer** sur le bon type de table. Une
   fois la table remplie, rouvrez l'aide : vos réponses y sont encore.

L'aide demande de quelle nature sont les valeurs, jamais si un test de normalité est
« significatif » : la section « Points de décision », plus bas, dit pourquoi. Pour aller plus
vite, les champs de recherche de **Choisir une analyse** et de la palette de commandes
comprennent aussi des mots courants : « comparer 3 groupes », « avant après », « khi deux ».

## Du but à l'analyse

| But | Type de table | Analyse Variance (menu **Analyse**) |
|---|---|---|
| Décrire un échantillon | Un facteur, XY, Deux facteurs, Imbriqué, Variables multiples | **Décrire et explorer › Statistiques descriptives** |
| Décrire une distribution | Un facteur, XY, Deux facteurs | **Décrire et explorer › Distribution de fréquences** |
| Vérifier la normalité | Un facteur | **Décrire et explorer › Tests de normalité** |
| Comparer une moyenne ou une médiane à une valeur | Un facteur | **Comparer des groupes › Tests sur un échantillon** |
| Comparer deux groupes | Un facteur | **Comparer des groupes › Comparaisons de deux groupes** |
| Montrer qu'un groupe est équivalent ou non inférieur à une référence | Un facteur | **Comparer des groupes › Tests d'équivalence et de non-infériorité** |
| Comparer trois groupes ou plus | Un facteur | **Comparer des groupes › ANOVA à un facteur** |
| Deux ou trois facteurs | Deux facteurs | **Comparer des groupes › ANOVA à deux facteurs**, **ANOVA à trois facteurs** |
| Comparer des groupes en tenant compte d'une covariable (valeur initiale, âge) | XY | **Comparer des groupes › Analyse de covariance (ANCOVA)** |
| Deux groupes, une variable par ligne (omique) | Deux facteurs | **Comparer des groupes › Tests t ligne par ligne** |
| Réplicats techniques emboîtés | Imbriqué | **Comparer des groupes › Test t emboîté**, **ANOVA emboîtée à un facteur** |
| Comparer des proportions | Contingence | **Comparer des groupes › Tests sur une table de contingence** |
| Comparer une répartition à une répartition attendue | Proportions, Un facteur | **Décrire et explorer › Fréquences observées et attendues** |
| Comparer des survies | Survie | **Survie › Courbes de survie (Kaplan-Meier)** |
| Relier deux variables | XY, Un facteur, Variables multiples | **Décrire et explorer › Corrélation** |
| Relier deux variables en ajustant sur des facteurs de confusion | Variables multiples | **Décrire et explorer › Corrélation partielle** |
| Prédire Y à partir de X | XY | **Courbes et régression › Régression linéaire simple**, **Régression logistique simple** |
| Prédire avec plusieurs variables | Variables multiples | **Courbes et régression › Régression linéaire multiple**, **Régression logistique multiple**, **Régression de Cox à risques proportionnels** |
| Ajuster une courbe, un modèle | XY | **Courbes et régression › Régression non linéaire**, **Interpolation sur une courbe d’étalonnage**, **Courbe de lissage (spline, LOWESS)** |
| Accord entre deux méthodes de mesure | Un facteur ; XY | **Accord et diagnostic › Concordance de Bland-Altman**, **Concordance de Lin** ; **Courbes et régression › Régression de Deming** |
| Accord entre évaluateurs (catégories) | Contingence ; Variables multiples | **Accord et diagnostic › Kappa de Cohen (deux évaluateurs)** ; **Kappa de Fleiss (plusieurs évaluateurs)** |
| Fiabilité de notes quantitatives | Un facteur | **Accord et diagnostic › Corrélation intraclasse (ICC)** |
| Cohérence interne d'un questionnaire ou d'une échelle | Variables multiples, Un facteur | **Accord et diagnostic › Alpha de Cronbach et oméga de McDonald** |
| Performance d'un test diagnostique | Un facteur ; Contingence | **Accord et diagnostic › Courbe ROC** ; Tests sur une table de contingence avec « Mesures diagnostiques (sensibilité, spécificité, valeurs prédictives) » |
| Comparer deux tests diagnostiques ou plus (courbes ROC) | Variables multiples | **Accord et diagnostic › Comparer des courbes ROC (DeLong)** (plusieurs marqueurs chez les mêmes sujets, ou un marqueur dans des groupes indépendants) |
| Réduire le nombre de variables | Variables multiples | **Décrire et explorer › Analyse en composantes principales (ACP)** |
| Regrouper des individus | Variables multiples | **Classification › Classification hiérarchique**, **Classification par k-moyennes** |
| Analyser une liste de P | Un facteur | **Décrire et explorer › Valeurs P multiples (FDR)** |
| Planifier (puissance) | aucune | **Outils › Calculateurs…** › « Puissance et taille d’échantillon » (test t, deux proportions, ANOVA à un facteur, corrélation, survie log-rank) ; pour les autres plans, **Simuler › Groupes aléatoires** puis **Simulation de Monte-Carlo** |

Les analyses de la famille **Préparer les données** (Transformation, Normalisation, Détection des valeurs aberrantes,
Soustraction d’une ligne de base et calculs entre colonnes…) préparent les données ; elles ne testent rien.

## Comparer des moyennes ou des médianes

### Tableau de décision

| Plan | Données normales (ou normales après logarithme) | Données non normales, ordinales, ou valeurs extrêmes |
|---|---|---|
| Un groupe contre une valeur théorique | test t à un échantillon (« Test t sur un échantillon » ; « Test t sur un échantillon, sur les logarithmes (rapport) ») | « Test des rangs signés de Wilcoxon » |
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

**Comparaisons de deux groupes**, onglet « Plan expérimental » :

- « Plan expérimental » : « Non apparié » ou « Apparié » ;
- « Distribution des données » : « Gaussienne : test paramétrique », « Log-normale : test sur les
  logarithmes (rapport) » ou « Non gaussienne : test non paramétrique » ;
- « Test paramétrique non apparié » : « Test t non apparié (ET égaux) » ou « Test t de Welch (ET inégaux) » ;
- « Test non paramétrique non apparié » : « Test de Mann-Whitney (rangs) » ou
  « Test de Kolmogorov-Smirnov (distributions) » ;
- « Première colonne (A) » et « Deuxième colonne (B) » : les deux colonnes comparées (la
  différence est B − A) ; onglet « Options » : « Valeur P » (bilatéral ou unilatéral).

**ANOVA à un facteur** : « Plan expérimental » (« Pas d’appariement (groupes indépendants) » ou « Apparié ou mesures répétées (un sujet par ligne) ») ; « Distribution des résidus » (« Gaussienne : ANOVA », « Log-normale : ANOVA sur les
logarithmes », « Non gaussienne : test non paramétrique (Kruskal-Wallis / Friedman) ») ; « ET supposés
égaux » (« ET égaux : ANOVA ordinaire » ou « ET inégaux : ANOVA de Brown-Forsythe et de Welch ») ; onglet « Plan à mesures répétées » pour les mesures répétées (« Mesures répétées : méthode
d’analyse », « Mesures répétées : supposer la sphéricité ? ») ; onglet « Comparaisons multiples »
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
| Une proportion comparée à une valeur théorique (deux catégories) | **Fréquences observées et attendues**, « Test binomial (deux catégories) » (test binomial exact) ; IC : **Outils › Calculateurs…** › « IC d’une proportion » |
| Répartition en k catégories comparée à une répartition attendue | **Fréquences observées et attendues**, « Khi-deux d’ajustement » |
| Deux groupes, issue binaire (table 2 × 2) | **Tests sur une table de contingence** : test exact de Fisher (choix automatique pour une 2 × 2), risque relatif, odds ratio, NNT |
| Plus de deux groupes ou issues (table r × c) | **Tests sur une table de contingence**, « Khi-deux » ou « Test exact de Fisher » (exact de Freeman–Halton / Monte-Carlo à graine fixe quand des effectifs attendus sont faibles) |
| Groupes ordonnés (doses croissantes) et issue binaire | « Test du khi-deux de tendance » (Cochran-Armitage) |
| Test diagnostique contre une référence | table 2 × 2, « Mesures diagnostiques (sensibilité, spécificité, valeurs prédictives) » |
| Issue binaire expliquée par une ou plusieurs variables | **Régression logistique simple**, **Régression logistique multiple** |
| Comptages d'événements | **Régression linéaire multiple** avec « Poisson (Y est un comptage) », ou « Binomiale négative (comptage surdispersé) » quand la variance des comptages dépasse leur moyenne ; régression non linéaire avec « Régression de Poisson » |
| Proportions appariées (mêmes sujets deux fois) | **Comparer des groupes › Test de McNemar (proportions appariées)** (table Contingence des paires) |
| Réponses binaires répétées (mêmes sujets, trois conditions ou plus) | **Comparer des groupes › Test Q de Cochran (proportions répétées)** (colonnes 0/1, avec comparaisons de McNemar par paires) |
| Tables 2 × 2 stratifiées (ajustées sur le centre, l'âge, le sexe) | **Comparer des groupes › Tables 2×2 stratifiées (Cochran-Mantel-Haenszel)** (rapport des cotes commun + test d'homogénéité de Breslow-Day, effectifs agrégés ou lignes individuelles) |

Le khi-deux est une approximation : Variance affiche un avertissement quand un effectif
attendu est inférieur à 5 ; le test exact de Fisher n'a pas cette limite (exact pour les tables
2 × 2 et les petites tables r × c, Monte-Carlo à graine fixe pour les très grandes tables
r × c). Les tables de contingence contiennent des **effectifs** (entiers), jamais des
pourcentages ni des moyennes.

Exemple 1 (table d'exemple **Contingence** « Traitement et issue (2×2) ») : 15 malades
sur 100 traités contre 32 sur 100 sous placebo. Test exact de Fisher bilatéral : P =
0,0072 ; risque relatif 0,469 (IC à 95 % 0,271 à 0,810) ; odds ratio 0,375 (0,188 à
0,749) ; différence de risques −0,17 (−0,282 à −0,053), soit un NNT de 5,9. Le khi-deux
avec correction de Yates donne χ² = 7,12 (1 ddl), P = 0,0076.

Exemple 2 (table d'exemple **Proportions** « Répartition de catégories », pois de
Mendel) : 315, 108, 101 et 32 graines comparées aux proportions 9:3:3:1. Dans **Fréquences observées et attendues**, entrez « Valeurs attendues » = 9, 3, 3, 1 (les valeurs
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
| Estimer la survie d'un ou plusieurs groupes, comparer les courbes | Survie (temps, code 1 = événement, 0 = censuré) | **Courbes de survie (Kaplan-Meier)** : log-rank (Mantel-Cox), Gehan-Breslow-Wilcoxon, test de tendance du log-rank (trois groupes ou plus), hazard ratio, médianes de survie |
| Comparer les courbes deux à deux | Survie | même analyse, « Comparer chaque paire de courbes » avec correction de multiplicité |
| Tenir compte de plusieurs variables (âge, traitement, stade) | Variables multiples | **Régression de Cox à risques proportionnels** |

Le log-rank donne le même poids à tous les temps ; le test de Gehan-Breslow-Wilcoxon donne
plus de poids aux événements précoces, quand il reste beaucoup de sujets à risque. Choisissez
l'un des deux à l'avance. Les deux supposent une censure non informative (la raison de la
censure ne dépend pas du pronostic) ; le hazard ratio et le modèle de Cox supposent des
risques proportionnels.

## Relier deux variables

| Question | Analyse |
|---|---|
| Deux variables mesurées, sans rôle explicatif, relation linéaire | **Corrélation**, « Pearson (distribution gaussienne supposée) » |
| Relation monotone, données ordinales ou valeurs extrêmes | **Corrélation**, « Spearman (non paramétrique) » ou « Tau-b de Kendall (non paramétrique) » (P exact sur petits échantillons sans ex aequo, adapté aux nombreux ex aequo) |
| Association entre deux variables en contrôlant une ou plusieurs covariables | **Corrélation partielle** (Pearson ou Spearman, sur une table Variables multiples) |
| Prédire Y à partir de X (X fixé ou mesuré sans erreur notable) | **Régression linéaire simple** (pente, ordonnée à l'origine, comparaison de droites) |
| X et Y mesurés avec erreur (comparaison de méthodes) | **Régression de Deming** (paramétrique, rapport d'erreurs connu) ou **Régression de Passing-Bablok** (non paramétrique, résistante aux valeurs aberrantes) |
| Relation non linéaire décrite par un modèle | **Régression non linéaire** |
| Courbe lisse sans modèle | **Courbe de lissage (spline, LOWESS)** |
| Y binaire (0/1) en fonction de X | **Régression logistique simple** |

La corrélation mesure la force d'une association ; la régression décrit comment Y varie
avec X et permet de prédire. Ni l'une ni l'autre ne démontre une causalité, et un r
significatif peut correspondre à une relation faible quand n est grand (r² donne la part de
variance partagée).

## Prédire et expliquer avec plusieurs variables

Les tables **Variables multiples** (une ligne par individu, une colonne par variable)
permettent :

- **Régression linéaire multiple** : Y continu (« Moindres carrés ») ou comptage (« Poisson (Y est
  un comptage) », « Binomiale négative (comptage surdispersé) ») en fonction de plusieurs prédicteurs, avec interactions possibles ;
- **Régression logistique multiple** : issue binaire 0/1 ; odds ratios, courbe ROC ;
- **Régression de Cox à risques proportionnels** : temps de survie et événement ; hazard ratios ;
- **Analyse en composantes principales (ACP)** avec « Variable dépendante (PCR) » : régression sur
  composantes principales quand les prédicteurs sont très corrélés.

Règle empirique courante : prévoyez au moins une dizaine d'observations par coefficient
estimé (pour les régressions logistique et de Cox, une dizaine d'événements de la catégorie
la moins fréquente) ; avec moins, le modèle « apprend » le bruit et se généralise mal.

## Ajuster une courbe

| Situation | Analyse |
|---|---|
| Modèle connu (dose-réponse, liaison, cinétique enzymatique, décroissance exponentielle…) | **Régression non linéaire** ; onglet « Comparer » pour comparer deux modèles (« Test F de la somme des carrés supplémentaire », AICc) ou les jeux de données |
| Doser des inconnues sur une courbe d'étalonnage | **Interpolation sur une courbe d’étalonnage** |
| Droite | **Régression linéaire simple** |
| Lisser sans modèle, dériver, intégrer | **Courbe de lissage (spline, LOWESS)** ; **Lissage, dérivée et intégrale d’une courbe** |
| Aire sous une courbe (pharmacocinétique, pics) | **Aire sous la courbe** |
| Tracer une équation | **Courbe d’une fonction** |

Voir le chapitre « Ajustement de courbes ».

## Accord, diagnostic, données multivariées

- **Accord entre deux méthodes de mesure** : **Concordance de Bland-Altman** (biais et
  limites d'agrément) et **Concordance de Lin** (concordance autour de la droite
  d'identité, séparant précision et exactitude ; chapitre 19) ; **Régression de Deming**
  (chapitre 16) et **Régression de Passing-Bablok** (non paramétrique, résistante aux valeurs
  aberrantes, avec test cusum de linéarité ; chapitre 19) estiment la relation linéaire entre
  méthodes. Un coefficient de corrélation de Pearson élevé ne prouve pas l'accord : deux
  méthodes peuvent être parfaitement corrélées et différer systématiquement (Bland et Altman,
  1986).
- **Accord entre deux évaluateurs** qui classent les mêmes sujets : **Kappa de Cohen
  (deux évaluateurs)** sur une table de contingence carrée (lignes = premier évaluateur, colonnes =
  second) ; kappa pondéré pour des catégories ordonnées (chapitre 22). Avec davantage
  d'évaluateurs : **Kappa de Fleiss (plusieurs évaluateurs)** sur une table Variables multiples, une colonne
  par évaluateur (chapitre 22).
- **Fiabilité de notes quantitatives** données par deux évaluateurs ou plus (ou mesures
  répétées) : **Corrélation intraclasse (ICC)** sur une table Un facteur, une colonne par
  évaluateur et une ligne par sujet (chapitre 22).
- **Test diagnostique quantitatif** : **Courbe ROC** (colonnes « Valeurs des témoins » et
  « Valeurs des patients ») ; aire sous la courbe, sensibilité et spécificité à chaque seuil.
- **Test diagnostique binaire** : table 2 × 2 (test en lignes, référence en colonnes)
  analysée avec « Mesures diagnostiques (sensibilité, spécificité, valeurs prédictives) ».
- **Réduire les dimensions** : **Analyse en composantes principales (ACP)** (variables
  standardisées par défaut ; choix du nombre de composantes par analyse parallèle).
- **Regrouper des individus** : **Classification hiérarchique** (dendrogramme, carte de
  chaleur) ou **Classification par k-moyennes** (nombre de groupes fixé ; critères du coude et de la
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

- *Poids de souris sauvages et knock-out (deux groupes d'animaux différents)* : **Comparaisons de deux groupes**, « Non apparié », test paramétrique, correction de Welch si les
  SD peuvent différer.
- *Pression artérielle de 10 patients avant et après traitement* : même analyse,
  « Apparié ».
- *Pression artérielle avant et après traitement dans trois bras d'un essai* : **Analyse de
  covariance (ANCOVA)** sur une table XY (pression initiale en X, un jeu de données par bras),
  table d'exemple « Pression artérielle avant et après trois traitements (ANCOVA) ».
- *Charge virale (très asymétrique) dans trois groupes* : **ANOVA à un facteur**, « Log-normale : ANOVA sur les logarithmes », comparaisons de Tukey ;
  les moyennes et leurs différences sont alors exprimées en log10 : 10^différence donne le
  rapport des moyennes géométriques.
- *Score de douleur de 0 à 10 dans deux groupes* : Mann-Whitney.
- *Réponse à trois doses chez des mâles et des femelles* : **ANOVA à deux facteurs** sur une table Deux facteurs (doses en lignes, sexes en colonnes), table d'exemple
  « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) ».
- *Quatre mesures par animal, trois animaux par traitement* : **Test t emboîté** (table
  Imbriqué), et non un test t sur 12 valeurs par groupe.
- *Expression de 5000 gènes dans deux conditions* : **Tests t ligne par ligne** avec FDR (BKY).
- *Proportion de répondeurs dans deux bras d'un essai* : **Tests sur une table de contingence** ; rapportez la différence de risques ou le risque relatif avec son IC.
- *Temps jusqu'à la rechute avec des patients perdus de vue* : **Courbes de survie (Kaplan-Meier)** ; jamais un test t sur les temps observés.
- *Concentration d'une hormone en fonction du temps, modèle exponentiel* : **Régression non linéaire**.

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
