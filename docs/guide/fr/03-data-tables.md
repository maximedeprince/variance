# Les tables de données

Tout travail dans Variance commence par une table de données. Son type (XY, One factor, Two factors, Contingency, Survival, Proportions, Multivariable ou Nested) décrit l'organisation des données et détermine les analyses et les graphes proposés. Ce chapitre présente les huit types de tables, les formats de saisie des Y et des X, la saisie et la modification à la façon d'un tableur, la fenêtre **Type et format de table**, l'affichage des colonnes et les feuilles de notes liées aux tables.

## Anatomie d'une table

Une table s'affiche comme une grille de tableur :

- la première colonne, **Label**, reçoit les étiquettes de lignes (noms des sujets, des catégories, des niveaux d'un facteur) ; vide, elle reste étroite ; **Affichage › Libellés de lignes** la masque ou la réaffiche ;
- les tables XY et Survival ont ensuite une colonne **X** (et, pour des X avec erreur, une colonne **Err. X**) ;
- viennent ensuite les jeux de données, nommés par une lettre (A, B… Z, puis AA, AB…) ; chacun peut avoir plusieurs sous-colonnes (réplicats ou résumés) ;
- à gauche, les numéros de lignes ; un clic sur un numéro sélectionne la ligne.

L'en-tête de la grille a trois lignes compactes : la lettre de la colonne (« X », « A », « B »…), puis le titre de la colonne ou du jeu de données (en grisé, « Name of X » ou « Name » tant qu'il est vide), puis l'étiquette de la sous-colonne : la lettre du jeu (« A ») s'il n'a qu'une sous-colonne, « A1 », « A2 »… pour des réplicats, ou « Mean », « SD », « N »… pour des résumés. L'en-tête de la colonne du curseur est mis en valeur. Le coin supérieur gauche affiche le type de la table ; un clic dessus ouvre **Type et format de table**.

Au-dessus de la grille, une ligne rappelle le type et le format (par exemple « XY table (3 replicate(s)) », « One factor table (Mean, SD, N) », « Nested table (3 subcolumns) ») et offre les boutons **Formater la table…**, **Analyser…** et **Graphe**. Une table verrouillée affiche « LOCKED · READ-ONLY ».

Les jeux de données reçoivent un titre par défaut : « Series A », « Series B »… pour la plupart des types, « Outcome 1 », « Outcome 2 »… pour les tables Contingency et « Variable A », « Variable B »… pour les tables Multivariable.

La grille affiche toujours au moins 60 lignes, et 50 lignes vides au-delà de la dernière ligne utilisée : vous pouvez taper dans n'importe laquelle, la table s'agrandit d'elle-même. Un projet contient au plus 100 tables.

## Les huit types de tables

Le tableau suivant résume l'organisation de chaque type ; les sections qui suivent les détaillent.

| Type | Une ligne est… | Une colonne (jeu de données) est… | X | Sous-colonnes |
|---|---|---|---|---|
| XY | un point (une valeur de X) | une série de Y (une courbe) | oui | réplicats ou résumés |
| One factor | une valeur (ou un sujet, si les données sont appariées) | un groupe | non | une (ou des résumés) |
| Two factors | un niveau du premier facteur | un niveau du second facteur | non | réplicats ou résumés |
| Contingency | un groupe, un traitement ou une exposition | une issue (outcome) | non | non |
| Survival | un sujet | un groupe (code 1 ou 0) | oui (temps) | non |
| Proportions | une catégorie | (un seul jeu) les quantités | non | non |
| Multivariable | un individu ou une unité expérimentale | une variable | non | non |
| Nested | un réplicat technique | un groupe (traitement) | non | les réplicats expérimentaux |

### XY

Chaque ligne est un point défini par une valeur de X et, pour chaque jeu de données, une ou plusieurs valeurs de Y. Chaque jeu de données est une série (une courbe) : par exemple « Control » et « With antagonist » en fonction du log de la dose. Les Y peuvent être saisis en une seule valeur, en réplicats côte à côte (sous-colonnes A1, A2…) ou en résumés (moyenne, SD, N…) ; les X en nombres, en nombres avec erreur, en dates ou en durées (voir « Formats des X »).

Usages : relations dose-réponse, cinétiques, courbes d'étalonnage, régressions et corrélations entre deux variables continues, aire sous la courbe.

Analyses proposées : **Transform**, **Rescale X (Concentrations)**, **Normalize**, **Thin Out Rows**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table** ; **Descriptive Statistics**, **Per-Row Summary**, **Correlation**, **Frequency Distribution**, **Curve Smoothing, Derivative and Integral**, **Area Under Curve** ; **Nonlinear Regression**, **Standard Curve Interpolation**, **Simple Linear Regression**, **Simple Logistic Regression**, **Smoothing Curve (Spline, LOWESS)**, **Deming Regression**, **Passing-Bablok Regression**, **Function Curve**.

Graphes : **Points joined by a line** (par défaut), **Points only**, **Individual replicates**, **Repeated measures, each replicate connected**, **Individual replicates, means or medians connected**, **Line only**, **Spikes**, **XY bars**, **Area fill**, **Staircase**.

### One factor

Chaque colonne est un groupe (une seule variable de regroupement : traitement, génotype…) et chaque valeur d'un groupe occupe sa propre ligne : les valeurs sont « empilées » en colonnes. Les groupes peuvent avoir des effectifs différents ; l'ordre des lignes n'a pas de sens, sauf pour des données appariées. Pour des données appariées ou des mesures répétées, chaque ligne est un sujet (un animal, une expérience) et ses mesures sont sur la même ligne dans les différentes colonnes ; le libellé de ligne peut nommer le sujet. Les résumés (moyenne, SD, N…) se saisissent sur la première ligne de chaque colonne.

Usages : comparer deux groupes ou plus, mesures avant-après, comparer une moyenne à une valeur théorique, comparaison de deux méthodes de mesure, courbes ROC d'un test diagnostique, recherche de valeurs aberrantes, tests de normalité.

Analyses proposées : **Two-Group Comparisons**, **One-Sample Tests**, **One-Way ANOVA**, **Intraclass Correlation (ICC)**, **Lin's Concordance Correlation**, **Bland-Altman Agreement**, **ROC Curve** ; **Descriptive Statistics**, **Per-Row Summary**, **Correlation**, **Frequency Distribution**, **Normality Tests**, **Observed vs. Expected Frequencies**, **Multiple P Values (FDR)** ; **Transform**, **Normalize**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table**, **Share of Total**, **Outlier Detection**.

Graphes : **Dot plot** (par défaut), **Bar graph**, **Dot plot with bar**, **Box and whiskers**, **Violin plot**, **Box and violin**, **Before-after**, **Mean with error, connected**, **Range bars (min-max)**, **High-low**, **Estimation plot**.

### Two factors

Deux variables de regroupement : les lignes sont les niveaux de la première (leurs noms dans la colonne Title, par exemple « Placebo », « Low dose », « High dose ») et les jeux de données les niveaux de la seconde (« Male », « Female »). Chaque cellule (ligne × jeu) peut contenir des réplicats en sous-colonnes, ou un résumé.

Usages : plans factoriels à deux facteurs (traitement × sexe, dose × temps), mesures répétées sur un facteur, une série de comparaisons ligne par ligne (une par gène, par exemple).

Analyses proposées : **Two-Way ANOVA**, **Three-Way ANOVA**, **Row-by-Row t Tests** ; **Descriptive Statistics**, **Per-Row Summary**, **Frequency Distribution** ; **Transform**, **Normalize**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table**, **Share of Total**.

Graphes : **Side-by-side bars** (par défaut), **Stacked bars**, **Bars in separate blocks**, **Side-by-side points**, **Side-by-side points and bars**, **Overlaid points**, **Points in separate blocks**, **Points joined by lines**, **Side-by-side high-low**, **Area**, **Repeated measures, each replicate connected**, **Side-by-side box plots**, **Side-by-side violin plots**, **Heat map**, **Forest plot**.

### Contingency

Chaque ligne est un groupe, un traitement ou une exposition (nommé dans la colonne Title : « Treated », « Placebo ») ; chaque colonne est une issue (« Disease », « No disease ») ; chaque cellule contient un effectif : le nombre de sujets ou d'événements. Il n'y a ni X ni réplicats.

Usages : association entre deux variables qualitatives, comparaison de proportions, risque relatif, odds ratio, sensibilité et spécificité d'un test.

Analyses proposées : **Contingency Table Tests**, **McNemar's Test (Paired Proportions)**, **Cohen's Kappa (Two Raters)** ; **Share of Total**, **Transform**, **Normalize**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table**.

Graphes : **Side-by-side bars** (par défaut), **Stacked bars**, **Bars in separate blocks**, **Heat map** ; les graphes en parts d'un tout conviennent aussi.

> **Attention** : une table de contingence contient des effectifs entiers, jamais des pourcentages, des moyennes ou des valeurs normalisées : le test du khi-deux et le test exact de Fisher n'ont de sens que sur des comptages.

### Survival

Chaque ligne est un sujet. La colonne X contient son temps de suivi, en nombre (jours, semaines, mois ou années, selon l'unité choisie à la création : la colonne X s'appelle par exemple « Days elapsed »), ou bien ses **dates de début et de fin** : choisissez à la création « Enter the start and end dates of each subject (Variance computes the times) », ou dans l'Inspecteur « Times: Start and end dates ». La table a alors deux colonnes, « Start date » et « End date » (dates écrites comme dans une table XY de dates : 2024-03-01, 01/03/2024…), et le temps de chaque sujet est leur différence, comptée dans l'unité choisie (« Times in » : days, weeks, months ou years ; un mois vaut 30,4375 jours, une année 365,25 jours) ; chaque jeu de données est un groupe (« Group A », « Group B »…). Pour chaque sujet, tapez dans la colonne de son groupe **1** si l'événement (décès, rechute…) est survenu à ce temps, **0** si le sujet est censuré (vivant à la dernière nouvelle, perdu de vue, sorti de l'étude) ; laissez vides les colonnes des autres groupes.

Usages : courbes de survie de Kaplan-Meier et comparaison des groupes (test du log-rank…).

Analyses proposées : **Survival Curves (Kaplan-Meier)**. Le modèle de Cox (**Cox Proportional Hazards Regression**) utilise une table Multivariable, qui peut contenir des covariables.

Graphes : **Survival curve (staircase)** (par défaut), **Survival as points**, **Survival staircase with error bars** ; **Objets › Tableau des sujets à risque** ajoute sous les courbes la table des effectifs à risque.

> **Attention** : les codes doivent valoir exactement 1 ou 0. Toute autre valeur (2, « oui », 1,5) arrête l'analyse avec le message « survival codes must be 1 (event) or 0 (censored) ». Le temps se saisit en nombre : la saisie par dates de début et de fin n'existe pas ; calculez la durée avant de la saisir.

### Proportions

Une table Proportions a un seul jeu de données : chaque ligne est une catégorie (nommée dans la colonne Title) et la valeur est sa quantité (un effectif, une surface, un montant). Les catégories s'excluent mutuellement et forment ensemble un tout.

Usages : répartition d'une population entre des catégories, comparaison de cette répartition avec une répartition attendue (proportions mendéliennes, par exemple).

Analyses proposées : **Share of Total**, **Observed vs. Expected Frequencies** ; **Transform**, **Normalize**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table**.

Graphes : **Pie chart** (par défaut), **Donut chart**, **Stacked bar**, **Dot matrix (10×10)**.

### Multivariable

Chaque ligne est un individu ou une unité expérimentale, chaque colonne une variable : âge, poids, sexe, réponse, temps de suivi, événement… Contrairement aux autres types, les colonnes acceptent du texte : une variable qualitative peut s'écrire « M » et « F ». Chaque variable a un type :

- **Auto** (par défaut) : qualitative (Categorical) si la colonne contient du texte, quantitative (Continuous) sinon ;
- **Continuous** : variable numérique ;
- **Categorical** : variable qualitative ; ses modalités sont prises dans l'ordre où elles apparaissent, la première servant de référence dans les régressions ;
- **Label** : étiquette des lignes, non analysée.

Le type se choisit par un clic droit sur l'en-tête de la colonne (menu **Auto**, **Continuous**, **Categorical**, **Label**), ou dans **Type et format de table** et l'Inspecteur (liste à côté du titre de chaque variable).

Usages : régressions multiples, régression logistique, modèle de Cox, analyse en composantes principales, classification, matrices de corrélation.

Analyses proposées : **Multiple Linear Regression**, **Multiple Logistic Regression**, **Cox Proportional Hazards Regression** ; **Fleiss' Kappa (Several Raters)** ; **Principal Component Analysis (PCA)**, **Hierarchical Clustering**, **K-means Clustering** ; **Descriptive Statistics**, **Correlation** ; **Reshape Table**, **Filter Rows and Compute Variables**, **Transpose Table**.

Graphes : **Bubble plot** (par défaut), **Heat map of variables**, **Dendrogram**.

### Nested

Une table Nested décrit des données hiérarchiques : chaque jeu de données est un groupe (un traitement) ; chacune de ses sous-colonnes est un réplicat expérimental (un animal, une culture, un patient) ; chaque ligne de cette sous-colonne est un réplicat technique (une mesure répétée sur la même unité : plusieurs cellules d'un même animal, plusieurs puits d'une même culture). Le nombre de sous-colonnes se choisit à la création (**Units per group** dans la fenêtre Démarrer) et se change dans **Type et format de table** (**Subcolumns:**).

Usages : comparer des groupes quand chaque unité expérimentale a été mesurée plusieurs fois. Les réplicats techniques d'une même unité ne sont pas indépendants : les analyser comme des observations indépendantes (pseudo-réplication) surestime le nombre de degrés de liberté et donne des P faussement petits ; les analyses emboîtées tiennent compte de la hiérarchie.

Analyses proposées : **Nested t Test** (deux groupes), **Nested One-way ANOVA** (plusieurs groupes) ; **Descriptive Statistics** ; **Transform**, **Normalize**, **Baseline Subtraction and Column Arithmetic**, **Transpose Table**.

Graphes : ceux des tables One factor (**Dot plot** par défaut, **Bar graph**, **Box and whiskers**…).

### Analyses proposées à toutes les tables

**Function Curve**, **Transpose Table** et les simulations (**Random XY Data**, **Random Groups**, **Random 2×2 Table**, **Monte Carlo Simulation**) sont proposées quel que soit le type de la table active ; les simulations produisent leurs propres données.

> **Conseil** : n'importe quelle table peut aussi être représentée par un graphe d'une autre famille : dans les fenêtres **Nouveau graphe** et **Type de graphe**, la liste **Graphs for** propose les huit familles (les lignes servent alors d'X pour une table sans X, les colonnes de groupes, les valeurs de parts d'un tout…). Voir le chapitre « Les graphes ».

## Formats de saisie des Y

Les tables XY, One factor et Two factors acceptent deux familles de formats pour leurs valeurs : des valeurs individuelles (les réplicats) ou des résumés calculés ailleurs. Les tables Nested ont toujours des réplicats (leurs sous-colonnes) ; les tables Contingency, Survival, Proportions et Multivariable ont une seule valeur par cellule.

### Réplicats

Avec **Replicate values**, chaque jeu de données a de 1 à 100 sous-colonnes, étiquetées « A1 », « A2 »… (une seule sous-colonne est étiquetée par la lettre du jeu). Pour chaque ligne, Variance calcule à partir des réplicats présents la moyenne, l'écart type (SD, avec n − 1 au dénominateur) et l'effectif n ; une cellule vide ou exclue est simplement ignorée, de sorte que les lignes peuvent avoir des nombres de réplicats différents. Les graphes tracent la moyenne et la barre d'erreur choisie (SD, SEM, IC à 95 %…), ou chaque réplicat selon le type de graphe ; les analyses utilisent les valeurs individuelles ou les moyennes selon leur nature.

Le nombre de réplicats se choisit à la création (**Replicates per point** dans la fenêtre Démarrer), puis se change dans **Type et format de table** (**Replicates:**) ou par **Édition › Lignes et colonnes › Ajouter une sous-colonne**.

> **Attention** : des réplicats côte à côte doivent être des mesures répétées de la même condition (même X, même groupe). Les mettre dans des sous-colonnes ne dit rien de leur indépendance : des réplicats techniques d'un même échantillon ne remplacent pas des réplicats biologiques. Pour une hiérarchie (animaux, puis mesures par animal), utilisez une table Nested.

### Résumés : moyenne et erreur

Avec un format de résumé (**Center and error, computed elsewhere** dans la fenêtre Démarrer), vous saisissez pour chaque ligne une moyenne et une mesure d'erreur. Les formats et leur interprétation :

| Format | Sous-colonnes | Ce que Variance en déduit |
|---|---|---|
| **Mean, SD, N** | Mean, SD, N | SD tel quel ; n |
| **Mean, SEM, N** | Mean, SEM, N | SD = SEM × √n ; les barres d'erreur montrent le SEM saisi |
| **Mean, %CV, N** | Mean, %CV, N | SD = %CV / 100 × moyenne (en valeur absolue) |
| **Mean, SD** | Mean, SD | SD tel quel ; n inconnu |
| **Mean, SEM** | Mean, SEM | n inconnu, donc SD inconnu ; les barres montrent le SEM |
| **Mean, %CV** | Mean, %CV | SD = %CV / 100 × moyenne ; n inconnu |
| **Mean, +error, -error** | Mean, +Error, -Error | barres d'erreur asymétriques (vers le haut, vers le bas) ; SD et n inconnus |
| **Mean, upper limit, lower limit** | Mean, Upper, Lower | barres allant de la limite basse à la limite haute ; SD et n inconnus |

Ces relations sont les définitions usuelles :

```
SEM = SD / √n          donc   SD = SEM × √n
%CV = 100 × SD / |moyenne|     donc   SD = %CV × |moyenne| / 100
```

Les tests qui travaillent sur des résumés ont besoin de la moyenne, du SD et de n : choisissez un format avec N. Dans une table One factor, le test t non apparié paramétrique (**Two-Group Comparisons**) accepte des résumés : il lit la moyenne, le SD et n de chaque groupe sur la première ligne remplie de la colonne. Les tests appariés, les tests non paramétriques et l'ANOVA à un facteur doivent être faits sur les valeurs individuelles (l'ANOVA refuse les résumés avec le message « one-way ANOVA needs raw replicate values »).

> **Attention** : SD et SEM ne mesurent pas la même chose. Le SD décrit la dispersion des valeurs ; le SEM décrit la précision de l'estimation de la moyenne et diminue quand n augmente. Vérifiez lequel des deux donne la publication ou l'appareil dont viennent vos chiffres avant de choisir le format, et indiquez toujours dans une légende ce que montrent les barres d'erreur.

### Changer le format des Y

Le format se change dans **Type et format de table**, liste **Y values:** (tables XY, One factor et Two factors). Variance convertit alors les valeurs :

- des réplicats vers un résumé : chaque ligne reçoit la moyenne, le SD (ou le SEM, ou le %CV) et n calculés à partir des réplicats ;
- d'un résumé vers un autre : la conversion passe par le SD et n (un SEM sans n ne peut donc pas devenir un SD) ; vers **Mean, +error, -error** ou **Mean, upper limit, lower limit**, l'erreur affichée (SD, ou SEM pour les formats SEM) donne les deux bornes ;
- d'un résumé vers **Replicate values** : seule la moyenne est conservée, dans la première sous-colonne ; la barre d'état prévient « Only the means are kept as replicate values (Undo restores the errors) ».

Exemple : trois réplicats 2, 4 et 6 deviennent, en **Mean, SD, N**, la ligne 4 ; 2 ; 3, puis, en **Mean, SEM, N**, 4 ; 1,1547 ; 3 (2 / √3), et en **Mean, upper limit, lower limit**, 4 ; 5,1547 ; 2,8453 (moyenne ± SEM). Les couleurs de fond des cellules sont conservées. Ctrl+Z annule la conversion.

## Formats des X

Les tables XY ont quatre formats de X, choisis à la création ou dans **Type et format de table**, liste **X values:** :

- **Numbers** : des nombres (doses, concentrations, temps en nombre…) ;
- **Numbers with an error** (« Numbers with an error (horizontal error bars) » dans la fenêtre Démarrer) : une colonne **Err. X** suit la colonne X ; sa valeur trace une barre d'erreur horizontale autour du point ;
- **Dates** : des dates de calendrier ;
- **Elapsed times** : des durées en heures, minutes et secondes.

Les tables Survival ont une colonne X en nombres (le temps de suivi) ; les autres types n'ont pas de colonne X.

### Dates

Une cellule X au format **Dates** accepte :

- 2024-03-01 (année, mois, jour) ;
- 01/03/2024, 1-3-2024 ou 1.3.2024 : le jour vient d'abord par défaut ; **Préférences › Affichage › Lire 1-2-2030 comme** permet de lire le mois d'abord (**2 January**) ;
- une année à deux chiffres : de 00 à 69, années 2000 ; de 70 à 99, années 1900 (1/3/24 est le 1er mars 2024) ;
- une heure après la date : 2024-03-01 12:30 (hh:mm ou hh:mm:ss).

La date s'affiche sous la forme 2024-03-01 (avec l'heure si elle en a une). Une date impossible (31/04/2024) reste du texte, affiché en rouge. Pour les analyses et les graphes, chaque date devient un nombre de jours depuis la date la plus ancienne de la table, qui vaut 0 : avec 2024-03-08, 2024-03-01 et 15/03/2024, les X analysés valent 7, 0 et 14. Une heure compte comme une fraction de jour. Créée par la fenêtre Démarrer, la colonne X s'intitule « Days (from the first date) ».

### Durées

Une cellule X au format **Elapsed times** accepte h:mm (1:30), h:mm:ss (2:05:30) ou un nombre d'heures (1.5 équivaut à 1:30). Elle s'affiche en h:mm ou h:mm:ss ; les analyses utilisent des heures. Créée par la fenêtre Démarrer, la colonne X s'intitule « Hours ».

> **Attention** : un nombre seul est un nombre d'heures : « 90 » vaut 90 heures (90:00), pas 90 minutes. Tapez 1:30 pour une heure et demie.

## Saisir et modifier comme dans un tableur

La grille se manie comme un tableur : le curseur (la cellule active, encadrée) se déplace au clavier ou à la souris, la frappe remplace le contenu, Entrée et Tab valident. Les raccourcis ci-dessous valent quand aucun champ de texte n'a le clavier ; ils ne s'appliquent qu'à la feuille active (en affichage partagé, la seconde zone ne fait qu'afficher sa table).

### Se déplacer

- Flèches : une cellule dans la direction de la flèche ; Ctrl+flèche : première ligne, dernière ligne utilisée, première ou dernière colonne.
- Origine / Fin : début / fin de la ligne ; Ctrl+Origine / Ctrl+Fin : première cellule / dernière cellule utilisée.
- PgPréc / PgSuiv : un écran plus haut / plus bas.
- Tab / Maj+Tab : cellule de droite / de gauche ; Entrée / Maj+Entrée : cellule du dessous / du dessus.
- Clic : place le curseur sur la cellule.

L'affichage suit le curseur ; la barre d'état indique sa position, par exemple « Row 4 · B ».

### Sélectionner

- Maj+clic, ou Maj avec une touche de déplacement : étend la sélection de la cellule de départ jusqu'au curseur.
- Glisser la souris sur des cellules : sélectionne le rectangle parcouru.
- Clic sur l'étiquette d'une sous-colonne (troisième ligne de l'en-tête : « A », « A1 », « Mean »…) : sélectionne la colonne, de la première à la dernière ligne utilisée ; Maj+clic étend à plusieurs colonnes.
- Clic sur le haut de l'en-tête d'un jeu de données (sa lettre et son titre) : sélectionne toutes ses sous-colonnes.
- Clic sur un numéro de ligne : sélectionne la ligne ; Maj+clic étend à plusieurs lignes.
- Ctrl+A (**Édition › Sélectionner › Tout**) : toute la partie utilisée de la table ; Ctrl+Espace (**One factor**) : la colonne du curseur ; Maj+Espace (**Row**) : la ligne du curseur.
- Échap : réduit la sélection à la cellule active.

Les numéros de lignes et les étiquettes de colonnes de la sélection sont mis en valeur. Un clic droit dans la sélection la conserve ; un clic droit ailleurs sélectionne d'abord la cellule cliquée.

### Saisir et modifier une valeur

- Tapez sur une cellule sélectionnée : la frappe remplace son contenu ; Entrée, Tab ou une flèche valident et déplacent le curseur.
- F2 ou un double-clic ouvrent la cellule en modification sans l'effacer : les flèches gauche et droite se déplacent alors dans le texte ; Entrée, Tab et les flèches haut et bas valident.
- Échap annule la modification en cours et rend l'ancienne valeur ; un clic ailleurs valide la valeur et laisse le curseur sur sa cellule.
- Tapez sous la dernière ligne pour ajouter des lignes : la table s'agrandit d'elle-même.

Les caractères obtenus avec AltGr (@, #, €…) se tapent normalement. Une table verrouillée refuse toute saisie.

### Nombres, textes et cellules vides

Variance lit les nombres comme un tableur :

- le séparateur décimal peut être le point ou la virgule (« 2.5 » ou « 2,5 ») ;
- les espaces entre groupes de chiffres sont ignorées (« 1 234,5 ») ; quand un nombre contient à la fois des points et des virgules, le dernier séparateur est le séparateur décimal (« 1,234.5 » et « 1.234,5 » valent 1234,5) ;
- une virgule seule est toujours décimale : « 1,234 » vaut 1,234 ;
- la notation scientifique est acceptée (« 1e-3 », « 1.5E6 ») ; le signe moins typographique (−) aussi ;
- la valeur est conservée avec tous ses chiffres : ce que vous tapez ou collez est ce qui est enregistré, quel que soit l'affichage.

Une cellule vide est une valeur manquante : elle est ignorée par les analyses et les graphes. Il ne faut jamais remplacer une valeur manquante par 0. Un texte tapé dans une colonne de nombres est conservé tel quel mais affiché en rouge, avec l'info-bulle « Not a number: kept as text, ignored by analyses » ; la barre d'état le signale au moment de la saisie. Les tables Multivariable acceptent le texte dans toutes leurs colonnes (variables qualitatives) ; la colonne Title reçoit toujours du texte.

### Effacer

Suppr, Retour arrière ou **Édition › Effacer** effacent les cellules sélectionnées : leur valeur, leur marque d'exclusion et leur couleur de fond. Si la colonne Title fait partie de la sélection, les libellés de lignes correspondants sont effacés aussi. Pour retirer des lignes ou des colonnes entières (et non seulement leur contenu), voir « Insérer et supprimer des lignes et des jeux de données ».

### Copier, couper et coller

- Ctrl+C (**Édition › Copier**) copie la sélection sous forme de texte tabulé, prêt à coller dans un tableur ou un document : chaque nombre avec tous ses chiffres, les valeurs exclues suivies de leur astérisque, les dates et les durées telles qu'elles s'affichent. Par défaut, **Préférences › Enregistrement et impression › Séparateur décimal (copie et export)** suit le réglage régional du système (virgule ou point) et peut être forcé sur Point ou Comma.
- Ctrl+X (**Édition › Couper**) copie puis efface la sélection.
- Ctrl+V (**Édition › Coller**) colle à partir de la cellule en haut à gauche de la sélection.
- Ctrl+Maj+T (**Édition › Coller transposé**) colle en échangeant lignes et colonnes.

Règles du collage :

- le séparateur est reconnu d'après la première ligne : la tabulation (ce que copient les tableurs), sinon le point-virgule, sinon la virgule (si la première ligne n'a pas de chiffre, ou si elle contient plusieurs virgules) ;
- le bloc collé remplace tout le rectangle qu'il couvre : une cellule vide dans le texte (ligne vide, champ manquant en fin de ligne) efface la cellule correspondante ; les lignes vides à la fin du texte sont ignorées ;
- une valeur suivie d'un astérisque est collée comme valeur exclue ;
- si le bloc déborde à droite, Variance ajoute les jeux de données nécessaires ; s'il déborde en bas, des lignes ;
- une seule valeur collée sur une sélection de plusieurs cellules remplit toutes les cellules sélectionnées ;
- le collage dans une table où la colonne Title est masquée commence bien sous le curseur.

> **Attention** : un texte du type « 1,5,7 » (plusieurs virgules sur la première ligne) est découpé à chaque virgule : trois valeurs, 1, 5 et 7. Pour coller des nombres à virgule décimale séparés par des virgules, passez par **Collage spécial…** en choisissant le séparateur.

### Collage spécial (Paste Special)

**Édition › Collage spécial…** (Ctrl+Maj+V, ou **Collage spécial…** du menu contextuel) ouvre la fenêtre **Collage spécial**, qui colle le texte du presse-papiers à la position du curseur avec des options :

- **Text from the clipboard (you can edit it):** le texte à coller, modifiable avant le collage ;
- **Separator** : **Detect** (détection automatique), **Tab**, **Comma**, **Semicolon** ou **Space** ;
- **First row** : **Data** (la première ligne est collée), **Column titles** (la première ligne est une ligne de titres : elle n'est pas collée) ou **Detect** (Variance décide : une première ligne de textes au-dessus d'une ligne de nombres est prise pour des titres) ;
- **Skip first rows** : nombre de lignes à ignorer au début du texte ;
- **Keep one row out of** : ne garde qu'une ligne sur n (1 : toutes) ;
- **Missing values** : les mots qui désignent une valeur manquante, séparés par des virgules (par défaut « NA, N/A, ., NaN ») ; ils sont collés comme des cellules vides ;
- **Transpose (rows become columns)** : échange lignes et colonnes ;
- **Values followed by * are pasted as excluded** (cochée par défaut) : décochée, l'astérisque est retiré et la valeur collée normalement.

Une ligne résume ce qui sera fait (« N row(s) × M column(s) will be pasted at row … ») ; **OK** colle, **Cancel** abandonne. Les lignes entièrement vides du texte sont ignorées.

### Remplir une sélection et créer des séries

Pour donner la même valeur à plusieurs cellules, copiez cette valeur, sélectionnez les cellules et collez : toutes reçoivent la valeur.

Pour remplir une colonne d'une suite régulière (doses, concentrations, temps), placez le curseur sur la première cellule à remplir, puis **Édition › Lignes et colonnes › Remplir par une série…**. La fenêtre **Remplir par une série** (« Fills the column of the cursor, starting at the cursor row. ») propose :

- **First value** : la première valeur (1 par défaut) ;
- **Count** : le nombre de valeurs (10 par défaut, jusqu'à 100 000) ;
- **Each value is the one above it** suivi de **plus**, **times** ou **divided by (dilution)**, et du pas ou du facteur.

Avec **plus**, la k-ième valeur vaut « première valeur + k × pas » (calculée directement, sans cumul d'arrondis) ; avec **times**, chaque valeur est la précédente multipliée par le facteur ; avec **divided by (dilution)**, divisée par le facteur. Un facteur nul est refusé (« A factor of 0 makes no series »). La série remplace les valeurs existantes de la colonne sur sa longueur ; elle remplit une colonne X ou une sous-colonne Y, pas la colonne Title.

Exemple, une gamme de dilutions au demi à partir de 100 µM : **First value** 100, **Count** 8, **divided by (dilution)** 2 donnent 100 ; 50 ; 25 ; 12,5 ; 6,25 ; 3,125 ; 1,5625 ; 0,78125. Pour analyser une relation dose-réponse en fonction du logarithme de la concentration, transformez ensuite les X avec **Analyse › Préparer les données › Remise à l’échelle de X (concentrations)**.

### Libellés de lignes et autocomplétion

La colonne Title nomme les lignes : sujets d'un plan apparié, niveaux du premier facteur d'une table Two factors, groupes d'une table Contingency, catégories d'une table Proportions, individus d'une table Multivariable. Ces titres apparaissent dans les graphes (axe des catégories, légendes) et dans les résultats.

Quand **Préférences › Affichage › Complétion automatique des titres** est cochée (par défaut), Variance complète un libellé de ligne en cours de frappe avec le premier titre déjà saisi qui commence par les mêmes lettres (sans tenir compte des majuscules) : la partie proposée est sélectionnée ; continuez à taper pour l'affiner, ou validez par Entrée pour l'accepter. Taper « pla » sous « Placebo » donne ainsi « Placebo ».

### Exclure des valeurs

Exclure une valeur la retire des analyses et des graphes sans l'effacer : elle reste dans la table, en bleu, suivie d'un astérisque, et peut être réintégrée à tout moment. C'est la manière transparente d'écarter une valeur aberrante ou un essai raté, en gardant trace de ce qui a été fait.

- Sélectionnez les valeurs, puis Ctrl+Maj+D, **Édition › Exclure ou inclure des valeurs**, le bouton d'exclusion du ruban (groupe Format) ou **Exclure / inclure les valeurs** du menu contextuel. Si au moins une des valeurs sélectionnées est incluse, toutes sont exclues ; si toutes sont déjà exclues, elles sont réintégrées.
- Une valeur tapée ou collée avec un astérisque final (`12*`) est exclue dès la saisie.
- Seuls les nombres s'excluent (pas les textes).

> **Attention** : exclure une valeur parce qu'elle « gêne » le résultat est une manipulation des données. Décidez des critères d'exclusion à l'avance (erreur technique documentée, critère prédéfini), signalez les exclusions dans la publication, et pour repérer des valeurs aberrantes de façon objective, utilisez **Analyse › Préparer les données › Détection des valeurs aberrantes**.

### Couleurs des cellules

**Format › Couleur de cellule** colore le fond des cellules sélectionnées : Yellow, Red, Blue, Green, Purple, Orange, Tan, Gray, ou None pour retirer la couleur. La couleur sert à repérer des valeurs (à vérifier, d'une même série…) ; elle n'a aucun effet sur les analyses ni sur les graphes. Elle est conservée quand vous tapez une nouvelle valeur dans la cellule, mais **Clear** (Suppr) et **Cut** l'effacent avec la valeur.

### Insérer et supprimer des lignes et des jeux de données

Dans le menu contextuel d'une cellule :

- **Insérer des lignes** : insère autant de lignes vides que la sélection compte de lignes, au-dessus de la première ligne sélectionnée ;
- **Supprimer des lignes** : supprime les lignes sélectionnées (les lignes suivantes remontent) ;
- **Insérer un jeu de données** : insère un jeu de données vide avant celui du curseur (à la fin si le curseur n'est pas dans un jeu de données) ;
- **Supprimer le jeu de données** : supprime le jeu de données du curseur ;
- **Ajouter une sous-colonne** : ajoute une sous-colonne de réplicats à chaque jeu de données ;
- **Insérer…** et **Supprimer…** : ouvrent les fenêtres décrites ci-dessous.

Les fenêtres **Insérer** (**Édition › Lignes et colonnes › Insérer des lignes ou colonnes…**) et **Supprimer** (**Édition › Lignes et colonnes › Supprimer des lignes ou colonnes…**) proposent **Insert rows** ou **Insert data sets (columns)** (respectivement **Delete rows** ou **Delete data sets (columns)**), la première ligne (**First row (1 = top)**) ou le premier jeu de données (**First data set (1 = A)**), préremplis d'après le curseur, et le nombre (**How many**).

Ajouts possibles aussi : **+ Add data set** dans **Type et format de table** ou l'Inspecteur (à la fin de la table) ; le champ **Rows:** de **Type et format de table** pour fixer le nombre de lignes. Suppressions : **Édition › Lignes et colonnes › Supprimer le jeu de données** ou le bouton ✖ d'un jeu de données dans **Type et format de table**. Une table garde toujours au moins un jeu de données (« a data table keeps at least one data set »).

Les graphes, les analyses et les formats de points individuels suivent ces changements : un jeu inséré ou supprimé ne décale pas les jeux qu'ils utilisent, et un graphe qui montrait tous les jeux de la table montre aussi le nouveau.

### Trier et inverser

**Édition › Lignes et colonnes › Trier par X** (tables XY et Survival) range les lignes par X croissant, les lignes sans X à la fin ; **Édition › Lignes et colonnes › Trier par libellé de ligne** les range par titre, dans l'ordre alphabétique sans tenir compte des majuscules, les lignes sans titre à la fin ; **Édition › Lignes et colonnes › Inverser les lignes** inverse l'ordre des lignes utilisées. Les mêmes commandes se trouvent dans le menu du bouton de tri du ruban (groupe Format). Les lignes se déplacent entières (titre, X, toutes les valeurs, formats de points), et l'opération s'annule par Ctrl+Z.

### Rechercher une valeur

**Édition › Rechercher…** (Ctrl+F) cherche un texte dans tout le projet, y compris les valeurs des cellules et les titres. Chaque résultat dans une table indique la ligne et la colonne (« Table 1: row 3, Control: 12.5 ») ; un clic ouvre la table et place le curseur sur la cellule.

## Titres

Une table porte plusieurs sortes de titres, repris par les graphes (axes, légende) et les résultats :

- le **nom de la table**, dans le navigateur (« Table 1 ») : il se change comme celui de toute feuille (double-clic dans le navigateur, F2 hors de la grille, **Feuille › Renommer…**) ;
- le **titre de chaque jeu de données** : double-cliquez le haut de son en-tête (la lettre et le titre), tapez, puis Entrée (Échap annule) ; ou bien **Type et format de table**, l'Inspecteur, ou **Édition › Lignes et colonnes › Noms des colonnes…** ;
- le **titre de la colonne X** : même méthode (double-clic sur l'en-tête « X ») ; il devient le titre de l'axe X des nouveaux graphes ;
- les **titres des sous-colonnes** (« A1 », « Mean »…), dans **Édition › Lignes et colonnes › Noms des colonnes…** ;
- les **libellés de lignes**, dans la colonne Title.

La fenêtre **Titres des colonnes** (**Édition › Lignes et colonnes › Noms des colonnes…** ou **Noms des colonnes…** du menu contextuel) réunit sur une page le titre de X, le titre de chaque jeu de données et, pour les jeux qui ont plusieurs sous-colonnes, le titre de chacune (en grisé « Y1 », « Y2 »… quand il est vide). **OK** applique tous les changements en une seule étape d'annulation.

## La fenêtre Table Type and Format

La fenêtre **Type et format de table** réunit la structure de la table. Elle s'ouvre par **Format › Type et format de table…**, le bouton **Formater la table…** au-dessus de la grille ou un clic sur le coin « table type » de la grille ; l'Inspecteur, quand il est affiché, montre les mêmes réglages. Chaque modification s'applique aussitôt (et s'annule par Ctrl+Z) ; fermez la fenêtre par sa case de fermeture.

| Réglage | Tables concernées | Effet |
|---|---|---|
| **Table type:** | toutes | change le type de la table (voir plus bas) ; une phrase décrit le type choisi |
| **X values:** | XY | **Numbers**, **Numbers with an error**, **Dates**, **Elapsed times** |
| **Times:** | Survival | **Elapsed times (numbers)** ou **Start and end dates** (voir Survival) |
| **Times in:** | Survival en dates | unité des temps calculés : days, weeks, months ou years |
| **Y values:** | XY, One factor, Two factors | **Replicate values** ou l'un des huit formats de résumé (conversion décrite plus haut) |
| **Replicates:** | XY, One factor, Two factors en réplicats | nombre de sous-colonnes de réplicats (1 à 100) |
| **Subcolumns:** | Nested | nombre de réplicats expérimentaux (1 à 100) |
| **Rows:** | toutes | nombre de lignes de la table ; les lignes qui contiennent des valeurs ne sont jamais supprimées |
| **X title:** | XY, Survival | titre de la colonne X |
| **Data sets** | toutes | pour chaque jeu : sa lettre, son titre, le type de variable (Multivariable) et ✖ pour le supprimer ; **+ Add data set** en ajoute un à la fin |

**Save as Default** (tables XY, One factor, Two factors, Survival et Nested) fait du format de la table (X, Y, nombre de réplicats ou de sous-colonnes, dates de début et de fin avec leur unité) le format proposé pour les nouvelles tables de ce type : la fenêtre de création part de ces choix. Le bouton laisse alors place à « ✔ New XY tables use this format » (selon le type) ; **Restore the original format** revient au format que propose Variance. Ce choix est une préférence : il vaut pour tous les projets, et un changement ultérieur du format de la table ne le modifie pas.

En bas, **Analyser…** ouvre **Choisir une analyse** et **Nouveau graphe** la fenêtre du même nom.

### Changer le type d'une table

Choisissez le nouveau type dans **Table type:**. Les valeurs sont conservées, et les graphes et analyses de la table sont recalculés. Ce qui se passe dépend du type d'arrivée :

- vers **XY**, **One factor**, **Two factors** ou **Nested** : les réplicats sont gardés tels quels ; les formats de résumé sont gardés vers XY, One factor et Two factors, mais vers Nested seule la moyenne de chaque résumé est gardée ;
- vers **Contingency**, **Survival**, **Proportions** ou **Multivariable**, qui n'ont qu'une valeur par cellule : si la table avait plusieurs réplicats ou un format de résumé, chaque ligne de chaque jeu de données reçoit la moyenne de ses réplicats (ou la moyenne du résumé), et la barre d'état prévient « Table type changed: the replicates of each row became their mean (Undo restores them) » ; sinon elle indique « Table type changed to » suivi du type ;
- la colonne X est conservée, masquée, par les types qui n'en ont pas, et réapparaît avec ses valeurs si la table redevient XY ; le format des X redevient **Numbers** pour un type sans X.

Exemple : une table Two factors dont une cellule contient les réplicats 1, 2 et 6 devient, en table Contingency, une table où cette cellule vaut 3. Ctrl+Z rend les réplicats.

> **Attention** : changer le type ne change pas la nature des données. Des moyennes de réplicats ne sont pas des effectifs : une table Two factors convertie en Contingency ne se prête au test du khi-deux que si elle contenait déjà des comptages. Après un changement de type, vérifiez que les analyses de la table s'appliquent encore (une analyse qui ne convient plus est grisée dans **Choisir une analyse** et peut afficher une erreur sur sa feuille de résultats).

## Largeur des colonnes et affichage des nombres

### Largeur des colonnes

Les colonnes s'ajustent d'elles-mêmes à leur contenu (titre et valeurs) ; la colonne Title reste étroite tant qu'elle est vide. Elles se réajustent quand la structure change (jeu de données ajouté ou supprimé, taille du texte, premières valeurs d'une table vide), mais pas pendant la saisie.

- Pour élargir ou rétrécir une colonne, faites glisser le bord droit de son en-tête ; la largeur choisie est conservée pendant la saisie.
- **Format › Largeur des colonnes…** (ou **Largeur des colonnes…** du menu contextuel) ouvre la fenêtre **Largeur des colonnes** : **Width of data columns (pixels)**, de 30 à 400, donne la même largeur à toutes les colonnes de données (pas à la colonne Title) de toutes les tables. Ce réglage d'affichage n'est pas enregistré dans le projet et dure jusqu'à la fermeture de Variance.

### Décimales affichées

Par défaut, chaque colonne affiche ses nombres avec le nombre de décimales de sa valeur la plus précise (six au plus), de sorte que les décimales s'alignent : une colonne qui contient 12, 12,5 et 12,25 affiche 12.00, 12.50 et 12.25.

**Format › Format des nombres…** (ou **Décimales…** du menu contextuel, ou le bouton des décimales du ruban) ouvre la fenêtre **Décimales** :

- **Automatic (as entered)** : l'affichage par défaut décrit ci-dessus ;
- décochée, **Decimal places** fixe le nombre de décimales de tous les nombres de la table (de 0 à 12 ; 2 proposé).

Ce réglage est enregistré avec la table. Il ne change que l'affichage : les valeurs gardent tous leurs chiffres, dans les calculs comme au copier-coller et à l'export. Les dates et les durées gardent leur propre format.

Un nombre trop long pour sa colonne s'affiche avec moins de chiffres significatifs (sans jamais perdre sa partie entière) ; s'il ne tient même pas avec trois chiffres, la cellule affiche ### : élargissez la colonne.

### Taille du texte

**Format › Agrandir le texte** (Ctrl+Maj+.) et **Smaller Text** (Ctrl+Maj+,) agrandissent ou réduisent le texte de toutes les tables (de 8 à 28 points) ; **Préférences › Affichage › Taille de police des tables** règle la même valeur. **Affichage › Libellés de lignes** masque ou réaffiche la colonne des libellés de lignes.

## Point Style : des points mis en évidence

Pour qu'un point (ou une barre) se distingue dans tous les graphes des données (un sujet particulier, une valeur à commenter), sélectionnez sa valeur dans la table, puis **Format › Style des points…** (aussi dans le menu contextuel et le groupe Format du ruban). La fenêtre **Style des points** (« Points (or bars) given their own format in every graph of these values: ») propose :

- **Data sets from … to …** et **Rows from … to …** : les valeurs concernées, préremplies d'après la sélection ;
- **Give these points this format:** **Color** (rouge proposé), **Symbol** (Circle, Square, TriangleUp, TriangleDown, Diamond, Plus, Cross, Star, Hexagon, Dash) et **Size** (en points), chacun activé par sa case ;
- **Restore the data set format for these points** : retire le format propre.

**OK** applique (« N point(s) formatted »). Le format suit les valeurs quand les lignes sont triées, insérées ou supprimées. Voir aussi le chapitre « Les graphes ».

## Les feuilles de notes liées aux tables

Une feuille de notes (section **Notes** du navigateur) contient des constantes (un nom et une valeur : date de l'expérience, expérimentateur, protocole, numéro de lot…) et des notes libres mises en forme. Elle documente soit tout le projet, soit une table précise : c'est son lien.

### Lier une feuille de notes à une table

- En haut de la feuille de notes, la liste **Documents:** propose « The whole project » et chaque table du projet.
- **Format › Rattacher à une table…** ouvre la fenêtre **Rattacher à une table** : « This notes sheet documents: » **The whole project**, ou **Data table** suivi du nom de la table ; **OK** applique.
- L'Inspecteur d'une feuille de notes a la même liste, **Linked to:**.

Des notes rattachées à une table font partie de ses feuilles liées : elle apparaît dans le volet **Feuilles liées** du navigateur et dans **Ouvrir une feuille liée**, et elle suit la table dans **Dupliquer les feuilles liées…**, **Copier les feuilles liées avec une table vide…**, **Enregistrer en projet…**, **Enregistrer en méthode…** et **Supprimer les feuilles liées…**. Si la table est supprimée, la feuille de notes documente de nouveau tout le projet.

### Créer automatiquement une feuille par table

Cochez **Préférences › Feuille de notes › Créer une feuille de notes avec chaque nouvelle table** : chaque table créée par la fenêtre Démarrer ou importée reçoit alors une feuille de notes liée, nommée « Notes » suivi du nom de la table, avec les constantes par défaut de **Default constants:** (Experiment date, Experiment ID, Notebook reference, Project, Experimenter, Protocol, à compléter).

À l'import d'un fichier texte qui contient des sections `<Info>` et `<Notes>`, leurs constantes et leurs notes vont dans la feuille de notes de la table (créée au besoin) : elles ne sont jamais prises pour des données. **Importer du texte…** ajoute de même les sections d'un fichier à une feuille de notes existante.

> **Attention** : sur un graphe ou un layout, le texte {info:Nom} affiche la valeur de la constante « Nom » prise dans la première feuille de notes du projet (dans l'ordre du navigateur) qui en possède une, et non forcément dans la feuille liée à la table du graphe. Si plusieurs feuilles de notes ont des constantes de même nom, donnez-leur des noms distincts ou vérifiez la valeur affichée.

L'édition des constantes et des notes (mise en forme, liens, import et export) est décrite au chapitre « Layouts, résultats et feuilles de notes ».

## Erreurs fréquentes

- **Le mauvais type de table.** Des groupes à comparer vont dans une table One factor (un groupe par colonne), pas dans une table XY ; deux facteurs croisés dans une table Two factors ; des comptages croisés dans une table Contingency ; des sujets décrits par plusieurs variables dans une table Multivariable. Le type se change dans **Type et format de table**, mais réfléchissez d'abord à l'organisation des données.
- **Des réplicats saisis comme des jeux de données.** Dans une table XY ou Two factors, les réplicats d'une même condition sont des sous-colonnes du même jeu de données (A1, A2…), pas des jeux distincts : sinon chaque réplicat devient une courbe ou un groupe.
- **Des données appariées sur des lignes différentes.** Dans une table One factor, les deux mesures d'un même sujet doivent être sur la même ligne ; une valeur manquante d'un côté retire la paire des analyses appariées.
- **Des réplicats techniques traités comme indépendants.** Plusieurs mesures d'un même animal ou d'une même culture ne sont pas des observations indépendantes : utilisez une table Nested et une analyse emboîtée, ou analysez la moyenne de chaque unité expérimentale.
- **Un zéro pour une valeur manquante.** Laissez la cellule vide : un 0 est une mesure.
- **Du texte dans une colonne de nombres.** « <0,1 », « ND », « 12 mg » restent du texte (en rouge) et sont ignorés par les analyses ; décidez explicitement comment traiter ces valeurs.
- **Des pourcentages dans une table de contingence.** Saisissez les effectifs.
- **Des codes de survie autres que 0 et 1**, ou un temps saisi en dates : l'analyse de survie s'arrête avec un message.
- **SD et SEM confondus.** Choisissez le format de résumé qui correspond aux chiffres dont vous disposez, et précisez dans les légendes ce que montrent les barres d'erreur.
- **Des dates lues à l'envers.** 01/03/2024 est le 1er mars par défaut ; si vos dates sont écrites mois d'abord, réglez **Préférences › Affichage › Lire 1-2-2030 comme** sur **2 January** avant la saisie ou l'import.
- **Une durée en minutes tapée comme un nombre.** « 90 » vaut 90 heures ; tapez 1:30.
- **« 1,234 » pour mille deux cent trente-quatre.** La virgule seule est décimale : tapez 1234 ou 1 234.

## Références

- Motulsky H. *Intuitive Biostatistics: A Nonmathematical Guide to Statistical Thinking*, 4e éd. Oxford University Press, 2018.
- Cumming G, Fidler F, Vaux DL. Error bars in experimental biology. *Journal of Cell Biology*, 2007, 177(1):7-11.
- Lazic SE. The problem of pseudoreplication in neuroscientific studies: is it affecting your analysis? *BMC Neuroscience*, 2010, 11:5.
