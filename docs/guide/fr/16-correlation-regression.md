# Corrélation et régression

Ce chapitre présente les analyses qui relient deux variables ou plus : la **corrélation** (Pearson, Spearman et tau-b de Kendall), la **corrélation partielle** (association entre deux variables après ajustement sur un ou plusieurs facteurs de confusion), la **régression linéaire simple** (décrire et prédire Y à partir de X par une droite), la **régression de Deming** (comparer deux méthodes de mesure, toutes deux entachées d'erreur), la **régression linéaire multiple** (plusieurs prédicteurs, ou des comptages avec la régression de Poisson ou binomiale négative) et la **régression logistique** simple et multiple (prédire une issue binaire). L'ajustement de courbes non linéaires fait l'objet du chapitre suivant.

Deux règles valent pour tout le chapitre. Une corrélation ou une pente non nulle n'établit jamais une relation de cause à effet : une troisième variable peut expliquer l'association, et seul un plan expérimental (randomisation) permet de conclure à la causalité. Et un P supérieur à 0,05 n'établit pas l'absence d'association : il signifie seulement que les données ne permettent pas de l'affirmer ; l'intervalle de confiance dit quelles valeurs restent compatibles avec les données.

## Corrélation

La corrélation mesure à quel point deux variables varient ensemble. Le coefficient de **Pearson** r mesure l'intensité d'une relation **linéaire** ; le coefficient de **Spearman** rs et le **tau-b de Kendall** mesurent l'intensité d'une relation **monotone** (qui monte ou descend toujours, sans être forcément une droite). Tous trois vont de −1 (association négative parfaite) à +1 (association positive parfaite) ; 0 signifie l'absence d'association linéaire (Pearson) ou monotone (Spearman, Kendall). Variance calcule le coefficient, son intervalle de confiance, r² (pour Pearson et Spearman) et le P du test de l'hypothèse nulle « corrélation nulle dans la population », pour une paire de variables ou pour toutes les paires d'une liste de variables (matrice de corrélation).

### Quand l'utiliser

- Vous avez mesuré deux variables sur chaque sujet (poids et taille, âge et pression artérielle…) et vous voulez quantifier leur association, sans désigner l'une comme cause de l'autre.
- Les deux variables sont aléatoires : aucune n'est fixée par l'expérimentateur. Si X est contrôlé (doses, temps, concentrations choisies), utilisez la régression : r dépend alors de l'étendue des X choisis et n'a pas d'interprétation propre.
- Choisissez Pearson quand la relation est à peu près linéaire et que les deux variables suivent à peu près une loi normale conjointe ; choisissez Spearman ou le tau-b de Kendall pour une relation monotone non linéaire, des données ordinales (scores), ou en présence de valeurs extrêmes. Le tau-b de Kendall convient particulièrement aux petits échantillons sans ex aequo (où Variance calcule un P exact) ou aux échelles ordinales comportant de nombreux ex aequo, et possède une interprétation probabiliste directe (écart entre proportions de paires concordantes et discordantes).
- La matrice de corrélation sert à explorer de nombreuses variables à la fois, par exemple avant une régression multiple.
- Pour savoir si deux méthodes de mesure **concordent**, la corrélation ne convient pas (deux méthodes très corrélées peuvent donner des valeurs très différentes) : utilisez l'analyse de Bland-Altman ou la régression de Deming.

### Hypothèses et vérifications

- **Échantillon aléatoire et indépendance** : chaque paire (X, Y) provient d'un sujet différent. Plusieurs mesures du même sujet, ou des sujets regroupés (familles, cages), violent cette hypothèse.
- **Pearson : relation linéaire et normalité bivariée.** Le test et l'intervalle de confiance supposent que (X, Y) suivent une loi normale à deux dimensions. Vérification : tracez le nuage de points (graphe XY, ou graphe des variables deux à deux) ; recherchez une courbure, des sous-groupes ou des points isolés. Les tests de normalité (**Analyse › Décrire et explorer › Tests de normalité**) appliqués à chaque variable donnent une indication partielle (la normalité de chaque variable ne garantit pas la normalité conjointe).
- **Spearman : relation monotone.** Aucune hypothèse de distribution pour r_s lui-même, mais le P et l'intervalle de confiance calculés par Variance sont des approximations (voir Calculs).
- **Pas de valeurs aberrantes influentes** pour Pearson : un seul point éloigné peut créer ou masquer une corrélation. Comparez Pearson et Spearman : un grand écart signale souvent un point influent ou une relation non linéaire.
- **Étendue représentative** : restreindre l'étendue d'une variable (par exemple n'étudier que des adultes de taille moyenne) diminue r ; combiner deux groupes très différents peut créer une corrélation artificielle.

### Pas à pas dans Variance

1. Saisissez les données dans l'un des trois types de tables acceptés :
  - une table **XY** : Variance calcule, pour chaque jeu de données, la corrélation entre la colonne X et la colonne Y. Si le jeu a des réplicats, leur moyenne est utilisée (une paire par ligne) ;
  - une table **Un facteur** : chaque colonne est une variable, et les valeurs d'une même ligne appartiennent au même sujet ; Variance calcule la matrice de toutes les paires de colonnes sélectionnées ;
  - une table **Variables multiples** : chaque variable numérique sélectionnée entre dans la matrice ; les variables catégorielles (texte) sont ignorées.
2. Choisissez **Analyse › Décrire et explorer › Corrélation** (ou le bouton **Analyser** du ruban, puis « Corrélation » dans la fenêtre « Choisir une analyse », où vous cochez les jeux de données ou variables à analyser).
3. La fenêtre « Corrélation - Paramètres » s'ouvre. Onglet **Options** :
  - « Coefficient de corrélation » : « Pearson (distribution gaussienne supposée) » (par défaut), « Spearman (non paramétrique) » ou « Tau-b de Kendall (non paramétrique) » ;
  - « Valeurs manquantes » (matrices seulement) : « Utiliser toutes les paires disponibles pour chaque corrélation » (par défaut : chaque coefficient utilise toutes les lignes où les deux variables sont présentes ; les n peuvent différer d'une paire à l'autre) ou « Supprimer toute la ligne si une valeur manque » (suppression de toute ligne incomplète : toutes les paires portent sur les mêmes sujets) ;
  - « Valeur P » : « Bilatéral » (par défaut), « Unilatéral (second groupe supérieur) » ou « Unilatéral (second groupe inférieur) ». Ces libellés sont partagés avec les tests t ; pour une corrélation, « second groupe supérieur » teste l'hypothèse alternative d'une corrélation **positive**, « second groupe inférieur » celle d'une corrélation **négative**. N'utilisez un P unilatéral que si le sens a été fixé avant de voir les données ;
  - « Niveau de confiance (%) » : niveau de l'intervalle de confiance de r (95 par défaut) ;
  - « Seuil de signification (alpha) » : seuil utilisé pour la ligne « Significant correlation » (0,05 par défaut) ;
  - « Chiffres significatifs » et « Format des valeurs p » : présentation des nombres et des P.
4. Onglet **Jeux de données** : cochez les jeux de données (ou variables) à analyser.
5. Cliquez sur **OK**. Une feuille de résultats est créée ; pour une matrice, Variance crée aussi un graphe « heat map » de la table de sortie « Correlation matrix ». Pour modifier les choix plus tard : **Format › Paramètres d’analyse…** (Ctrl+Maj+A).

### Calculs

Pour n paires (xi, yi) complètes (une paire dont un membre manque est écartée ; il faut au moins 3 paires) :

```
x̄ = Σxi / n            ȳ = Σyi / n
Sxx = Σ(xi − x̄)²       Syy = Σ(yi − ȳ)²       Sxy = Σ(xi − x̄)(yi − ȳ)

r = Sxy / √(Sxx · Syy)                 (coefficient de Pearson)
R squared = r²
```

**Test de ρ = 0.** Sous l'hypothèse nulle (corrélation nulle dans la population, données normales), la statistique suit une loi de Student à n − 2 degrés de liberté :

```
t = r · √( (n − 2) / (1 − r²) )        ddl = n − 2

P bilatéral          = 2 × min( P(T ≥ t), P(T ≤ t) )   (borné à 1)
P « second group greater » = P(T ≥ t)     (alternative : ρ > 0)
P « second group smaller » = P(T ≤ t)     (alternative : ρ < 0)
```

Si |r| = 1, t est infini et P vaut 0.

**Intervalle de confiance (transformation z de Fisher).** La distribution de r est asymétrique ; on transforme r en z, approximativement normal :

```
z  = atanh(r) = ½ · ln( (1 + r) / (1 − r) )
SE = 1 / √(n − 3)
z_bas = z − z* · SE        z_haut = z + z* · SE      z* = quantile normal (1 + C)/2
IC de r = [ tanh(z_bas) ; tanh(z_haut) ]             (C = niveau de confiance, 1,96 pour 95 %)
```

L'intervalle n'est calculé que si n ≥ 4 et |r| < 1 ; sinon la cellule affiche « (Very wide) ».

**Spearman.** Les valeurs de chaque variable sont remplacées par leurs rangs (rangs moyens en cas d'ex aequo), puis Variance applique exactement les formules ci-dessus aux rangs : rs est le coefficient de Pearson des rangs, le P vient de la même approximation par la loi de Student à n − 2 ddl (ce n'est pas le P exact de permutation, que la fonction cor.test de R calcule par défaut pour n < 1290 sans ex aequo), et l'intervalle de confiance de la même transformation de Fisher avec SE = 1/√(n − 3). Ces deux approximations sont raisonnables pour n ≥ 10 environ ; pour de très petits échantillons, interprétez le P et l'intervalle avec prudence. La ligne « R squared » vaut alors rs², qui n'est pas une part de variance des données brutes.

**Tau-b de Kendall.** Chaque paire d'observations (i, j) avec i < j est dite **concordante** si (xi − xj)(yi − yj) > 0, **discordante** si (xi − xj)(yi − yj) < 0, ou ex aequo selon X ou Y sinon. Avec C paires concordantes, D paires discordantes, les effectifs de groupes d'ex aequo t_g dans X et u_h dans Y, et dr = n² − Σ t_g², dc = n² − Σ u_h² :

```
tau-b = 2·(C − D) / √(dr · dc)
```

Pour les échantillons de taille inférieure à 50 sans ex aequo, Variance calcule le P **exact** à partir de la loi nulle du nombre d'inversions (identique à `cor.test(method = "kendall")` dans R). Sinon, il utilise l'approximation normale avec correction de variance pour ex aequo `z = (C − D) / √Var(S)` (sans correction de continuité, comme `cor.test`). L'erreur type asymptotique et l'intervalle de confiance suivent la formule symétrique de Brown et Benedetti (1977) par méthode delta multinomiale (bornée à `[−1 ; 1]`), ce qui garantit que `tau-b(X, Y)` et son intervalle sont identiques à `tau-b(Y, X)`.

**Matrices.** Chaque cellule est calculée indépendamment pour la paire de variables concernée, avec les lignes complètes de cette paire (option par défaut) ou les lignes complètes de toutes les variables (option « Supprimer toute la ligne… »). Aucune correction pour la multiplicité des tests n'est appliquée aux P de la matrice.

### Lire les résultats

Avec une table XY, l'onglet s'appelle « Pearson r », « Spearman r » ou « Kendall's tau-b » et contient une colonne par jeu de données :

- **r** (ou **tau-b**) : le coefficient. Son signe donne le sens de l'association, sa valeur absolue son intensité. Il n'a pas d'unité et ne change pas si l'on change l'unité de X ou de Y. À noter que le tau-b de Kendall est généralement plus petit en valeur absolue que r ou rs sur les mêmes données (pour une loi normale bivariée, τ ≈ (2/π)·arcsin(r)).
- **Std. Error** (tau-b de Kendall) : erreur type asymptotique symétrique de Brown-Benedetti.
- **95% CI** : les valeurs de la corrélation de la population compatibles avec les données. Un intervalle large (petit n) signifie que le coefficient est mal connu, même si le P est petit.
- **R squared** (Pearson et Spearman) : pour Pearson, la fraction de la variance de chaque variable « partagée » avec l'autre (r = 0,7 → 49 %). Omis pour le tau-b de Kendall car τ² n'est pas une part de variance.
- **P value** (et **P value method** pour le tau-b de Kendall : « Exact » ou « Normal approximation ») : probabilité d'observer une corrélation au moins aussi forte si la corrélation de la population était nulle. Un P petit dit que la corrélation est non nulle, pas que l'association est forte : avec n = 1000, r = 0,1 est très significatif mais r² = 1 %.
- **Significance code** : les étoiles du style de P choisi (style standard : ns si P ≥ 0,05 ; `*` si P < 0,05 ; `**` si P < 0,01 ; `***` si P < 0,001 ; `****` si P < 0,0001).
- **Significant correlation (alpha=0.05)?** : « Yes » si P < alpha.
- **Concordant pairs** et **Discordant pairs** (tau-b de Kendall) : nombres C et D de paires concordantes et discordantes.
- **Number of XY pairs** : nombre de paires réellement utilisées.

Avec une table Un facteur ou Variables multiples, trois onglets donnent les matrices : « Pearson r » (ou « Spearman r » ou « Kendall's tau-b ») avec 1 sur la diagonale, « Valeurs P » et « 95% CI of r » (ou « 95% CI of tau-b », diagonale vide). La table de sortie « Correlation matrix » (onglet ⊞) contient les coefficients ; elle est tracée en heat map, ce qui permet de repérer d'un coup d'œil les blocs de variables corrélées.

Pour une table XY, le dernier onglet, « Résumé des résultats », énonce en phrases, pour chaque jeu, le coefficient avec son intervalle de confiance, la part de variance partagée (R², pour Pearson), la valeur P, la probabilité d'une corrélation aussi forte si les deux variables n'étaient pas corrélées, et la conclusion.

### Exemple travaillé

Données : fenêtre Démarrer, type de table **Variables multiples**, « Exemple », exemple « Étude clinique (variables continues, catégorielles et issue) » : 40 sujets, avec l'âge (Age, années), le poids (Weight, kg), la taille (Height, m), le sexe (Sex, M/F), une réponse au traitement (Response, 0/1), un temps de suivi (Time) et un événement (Event, 0/1).

**Matrice.** Lancez **Corrélation** avec toutes les variables (Pearson, options par défaut). Sex, catégorielle, est ignorée ; la matrice porte sur 6 variables, soit 15 paires. Quelques valeurs :

| Paire | r | IC 95 % | P |
|---|---|---|---|
| Weight – Height | 0,8597 | 0,7488 à 0,9238 | < 0,0001 |
| Age – Time | −0,7389 | −0,8539 à −0,5552 | < 0,0001 |
| Age – Response | 0,5095 | 0,2354 à 0,7086 | 0,0008 |
| Age – Weight | −0,1101 | −0,4076 à 0,2086 | 0,4990 |

**Calcul à la main de Weight – Height.** Avec n = 40 : x̄ = 64,8525 kg, ȳ = 1,7070 m, Sxx = 1344,0198, Syy = 0,22184, Sxy = 14,8453.

```
r  = 14,8453 / √(1344,0198 × 0,22184) = 14,8453 / 17,2672 = 0,8597
r² = 0,7392
t  = 0,8597 × √(38 / (1 − 0,7392)) = 0,8597 × 12,070 = 10,377     ddl = 38
P  = 1,2 × 10⁻¹²   → affiché « <0.0001 »
z  = atanh(0,8597) = 1,2923        SE = 1/√37 = 0,16440
z ± 1,96 × 0,16440 = 0,9701 à 1,6146   → tanh → IC 95 % : 0,7488 à 0,9238
```

Ces valeurs sont celles de Variance. Avec Spearman, rs = 0,8697 (P < 0,0001) ; avec le tau-b de Kendall, tau-b = 0,7087 (IC 95 % 0,6197 à 0,7977, P < 0,0001) : les trois coefficients concordent, signe d'une relation linéaire sans point aberrant marquant.

**Un cas limite.** Avec l'exemple XY « Régression linéaire simple » (temps et deux échantillons), Pearson donne r = 0,9980 (IC 95 % 0,9913 à 0,9995) pour Sample A ; Spearman donne rs = 1 exactement, car Y croît à chaque pas de temps. L'intervalle de confiance de rs ne peut alors pas être calculé (atanh(1) est infini) et la cellule affiche « (Very wide) » : ce n'est pas une imprécision, mais la limite de la méthode. Rappelons aussi qu'ici le temps est fixé par l'expérimentateur : la régression linéaire est l'analyse appropriée.

### Rédiger les résultats

« Le poids et la taille étaient fortement corrélés (coefficient de Pearson r = 0,86 ; IC à 95 % 0,75 à 0,92 ; n = 40 ; P < 0,0001, test bilatéral). »

Pour une matrice : « Les corrélations de Pearson entre les six variables continues ont été calculées sur les paires disponibles ; les P n'ont pas été corrigés pour les 15 comparaisons et sont présentés à titre exploratoire. »

### Pièges fréquents

- **Corrélation n'est pas causalité** : l'âge et le temps de suivi sont corrélés (r = −0,74), mais l'un ne « cause » pas l'autre au sens biologique ; un facteur commun ou le plan d'étude peut produire l'association.
- **Ne regardez pas seulement r** : des nuages très différents (courbe, deux sous-groupes, un point isolé) peuvent donner le même r. Tracez toujours les données.
- **r n'est pas une pente** : r = 0,9 ne dit pas de combien Y augmente quand X augmente ; c'est le rôle de la régression.
- **Corrélation ≠ concordance** : deux méthodes peuvent être corrélées à r = 0,99 et différer systématiquement de 20 %.
- **X choisi par l'expérimentateur** : r dépend alors de l'étendue choisie ; utilisez la régression.
- **Données non indépendantes** : plusieurs points par sujet gonflent artificiellement n et rendent le P trop petit.
- **Multiplicité** : une matrice de 10 variables contient 45 tests ; quelques P < 0,05 sont attendus par hasard. Les P de la matrice ne sont pas corrigés ; utilisez au besoin **Analyse › Décrire et explorer › Valeurs P multiples (FDR)** sur les P qui vous intéressent.
- **Paires différentes selon les cellules** : avec l'option par défaut des valeurs manquantes, chaque coefficient peut porter sur un sous-ensemble différent de sujets.
- **Spearman avec beaucoup d'ex aequo** (scores à quelques niveaux) : le P approché par la loi de Student devient moins fiable ; le tau-b de Kendall corrige directement sa variance pour les ex aequo.

---

## Corrélation partielle

La corrélation partielle mesure l'intensité de l'association entre deux variables X et Y **après avoir retiré l'effet linéaire d'une ou plusieurs variables de contrôle Z** (facteurs de confusion tels que l'âge, la corpulence ou le lot). Deux variables qui évoluent toutes deux avec l'âge peuvent paraître fortement corrélées alors qu'elles n'ont aucun lien direct ; la corrélation partielle montre si l'association persiste chez des sujets de même âge. Variance calcule la corrélation partielle de Pearson ou de Spearman, affiche la corrélation simple (d'ordre zéro) sur les mêmes lignes complètes juste à côté pour comparer, et trace le nuage de points des résidus de Y en fonction des résidus de X avec sa droite d'ajustement.

### Quand l'utiliser

- Vous observez une corrélation entre deux variables continues X et Y, et vous soupçonnez qu'une ou plusieurs covariables mesurées Z (âge, IMC, ancienneté de la maladie…) expliquent tout ou partie du lien.
- Vous souhaitez une mesure symétrique et sans unité de l'association ajustée sur des covariables, sans désigner X comme prédicteur et Y comme réponse (sinon utilisez **Régression linéaire multiple**).
- Choisissez **Pearson** lorsque les relations avec les variables de contrôle sont approximativement linéaires ; choisissez **Spearman (sur les rangs)** pour ajuster des relations monotones ou limiter l'influence de distributions asymétriques et de valeurs extrêmes.

### Hypothèses et vérifications

- **Observations indépendantes** : une ligne par sujet ; les lignes incomplètes (X, Y ou une variable de contrôle manquante) sont écartées globalement afin que les corrélations partielle et simple portent exactement sur les mêmes sujets.
- **Ajustement linéaire** : la corrélation partielle retire l'effet *linéaire* de Z sur X et Y (ou sur leurs rangs pour Spearman). Une relation fortement non linéaire avec Z (par exemple un effet de l'âge en U) peut laisser une confusion résiduelle.
- **Taille d'échantillon** : au moins `q + 3` lignes complètes sont nécessaires pour `q` variables de contrôle linéairement indépendantes (`q + 4` pour un intervalle de confiance).
- **Variables de contrôle colinéaires ou constantes** : Variance repère et retire automatiquement les covariables redondantes ou constantes par détection de rang QR, et affiche combien de contrôles indépendants ont été conservés et combien ont été écartés. Si X ou Y est entièrement déterminée par les variables de contrôle, aucune variation résiduelle ne subsiste et Variance refuse proprement le calcul.

### Pas à pas dans Variance

1. Saisissez les données dans une table **Variables multiples** (une ligne par sujet, une colonne par variable).
2. Choisissez **Analyse › Décrire et explorer › Corrélation partielle**.
3. Dans l'onglet **Variables** :
   - **Première variable (X)** et **Seconde variable (Y)** : les deux variables numériques dont vous mesurez l'association ;
   - **Variables de contrôle (Z)** : choisissez une ou plusieurs variables numériques d'ajustement, ou laissez vide pour ajuster sur toutes les autres variables numériques de la table.
4. Dans l'onglet **Options** :
   - **Coefficient de corrélation** : « Pearson (linéaire) » (par défaut) ou « Spearman (sur les rangs) » ;
   - **Valeur P** : test bilatéral ou unilatéral ;
   - **Niveau de confiance (%)** et **Seuil de signification (alpha)**.
5. Cliquez sur **OK**. Variance crée un onglet « Corrélation partielle », un onglet « Résumé des résultats » et une table de sortie « Residuals plot » (tracée en nuage de points avec la droite de régression des résidus).

### Calculs

Sur les n lignes complètes (en remplaçant X, Y et chaque variable de contrôle par leurs rangs moyens pour Spearman), soient `x_c` et `y_c` les vecteurs X et Y centrés, et `Z_ind` la matrice `n × q` des `q` colonnes de contrôle centrées et linéairement indépendantes (détectées par décomposition QR à tolérance relative `10⁻⁹`). La régression linéaire de `x_c` et `y_c` sur `Z_ind` donne les résidus `e_x` et `e_y`. La corrélation partielle est la corrélation de Pearson de ces résidus :

```
r_XY·Z = cor(e_x, e_y)
ddl    = n − 2 − q
t      = r_XY·Z · √( ddl / (1 − r_XY·Z²) )
IC     = tanh( atanh(r_XY·Z) ± z* / √(n − 3 − q) )      (si n > q + 3 et |r| < 1)
```

Pour une seule variable de contrôle Z, cette formule est algébriquement équivalente à `(r_XY − r_XZ·r_YZ) / √((1 − r_XZ²)(1 − r_YZ²))`.

### Exemple travaillé

Données : fenêtre Démarrer, **Variables multiples**, exemple intégré **« Force de préhension, rigidité artérielle et âge (corrélation partielle) »** : 40 adultes avec la force de préhension (kg), la rigidité artérielle (vitesse de l'onde de pouls, m/s) et l'âge (années).

Lancez **Corrélation partielle** avec les réglages par défaut (`X = Grip strength (kg)`, `Y = Arterial stiffness (m/s)`, `Control = Age (years)`, Pearson) :

| Quantité | Partielle (ajustée sur l'âge) | Simple (ordre zéro) |
|---|---:|---:|
| r | 0,0489 | −0,8210 |
| IC 95 % | −0,2708 à 0,3589 | −0,9019 à −0,6846 |
| R² | 0,0024 | 0,6740 |
| t | 0,2981 | −8,864 |
| ddl | 37 | 38 |
| Valeur P | 0,7673 (ns) | < 0,0001 (`****`) |

Sans ajustement, la force de préhension et la rigidité artérielle semblent fortement corrélées négativement (`r = −0,8210`, `P < 0,0001`). Une fois l'âge pris en compte, la corrélation partielle s'effondre à `r = 0,0489` (IC 95 % `−0,2708 à 0,3589`, `P = 0,7673`) : le graphique des résidus forme un nuage plat autour de zéro, montrant que le lien brut tenait entièrement à l'âge. En passant à **Spearman (sur les rangs)**, la conclusion est la même (corrélation simple `rs = −0,8154`, `P < 0,0001` ; partielle `rs = 0,1366`, `P = 0,4070`).

### Rédiger les résultats

« Bien que la force de préhension et la rigidité artérielle aient présenté une forte corrélation négative brute (r de Pearson = −0,82 ; IC à 95 % −0,90 à −0,68 ; P < 0,0001 ; n = 40), aucune association ne persistait après ajustement sur l'âge (r partiel = 0,05 ; IC à 95 % −0,27 à 0,36 ; ddl = 37 ; P = 0,77). »

---

## Régression linéaire simple

La régression linéaire simple ajuste une droite Y = a + b·X à des données XY par la méthode des moindres carrés : elle retient la pente b et l'ordonnée à l'origine a qui rendent minimale la somme des carrés des écarts verticaux entre les points et la droite. Variance donne la pente et l'ordonnée à l'origine avec leur erreur type et leur intervalle de confiance, l'abscisse à l'origine, R², l'écart-type des résidus Sy.x et le test « la pente est-elle différente de zéro ? ». En option : le test des séquences (runs test) qui détecte un écart à la linéarité, la comparaison des pentes et des ordonnées à l'origine de plusieurs jeux de données, les bandes de confiance ou de prédiction, la table des résidus, l'interpolation d'inconnues sur une droite d'étalonnage et le passage forcé par un point.

### Quand l'utiliser

- Vous voulez décrire comment Y varie avec X, estimer une pente (vitesse d'une réaction, taux de croissance, sensibilité d'un dosage) ou prédire Y à partir de X.
- X est fixé par l'expérimentateur ou mesuré avec une erreur faible par rapport à l'étendue des X (temps, doses, concentrations des étalons) : c'est Y qui porte la variabilité. Si X et Y sont tous deux entachés d'erreurs comparables (deux méthodes de mesure), utilisez la régression de Deming.
- La relation est linéaire dans le domaine étudié. Une courbe (saturation, décroissance exponentielle, sigmoïde) relève de la régression non linéaire (chapitre « Ajustement de courbes ») ; évitez les linéarisations (Scatchard, Lineweaver-Burk), qui déforment la distribution des erreurs.
- Vous voulez comparer les pentes, ou les ordonnées à l'origine, de plusieurs groupes : placez chaque groupe dans un jeu de données de la même table XY.
- Une droite d'étalonnage sert à doser des échantillons inconnus : option d'interpolation.
- Plusieurs prédicteurs : régression linéaire multiple. Y binaire (0/1) : régression logistique.

### Hypothèses et vérifications

- **Linéarité** : la moyenne de Y est une fonction linéaire de X. Vérification : le graphe des données avec la droite ; la table des résidus tracée en fonction de X (les résidus doivent se répartir au hasard autour de 0, sans courbure) ; le test des séquences.
- **Indépendance** : chaque point apporte une information indépendante. Des mesures répétées dans le temps sur un même sujet, ou des réplicats techniques d'un même échantillon, ne sont pas indépendants (voir l'option « Réplicats »).
- **Distribution normale des résidus** : les écarts à la droite suivent une loi normale ; les intervalles de confiance et le P en dépendent. Vérification : copiez la colonne des résidus dans une table Un facteur et lancez **Analyse › Décrire et explorer › Tests de normalité**. Avec beaucoup de points, des écarts modérés à la normalité sont sans conséquence.
- **Variance constante** : la dispersion des points autour de la droite est la même sur toute l'étendue de X. Un graphe des résidus en entonnoir (dispersion qui croît avec X ou avec Y) signale une variance non constante. Cette analyse n'est pas pondérée : utilisez alors **Régression non linéaire** avec l'équation « Droite » et une option « Pondération » (par exemple « Poids 1/Y² »), ou transformez Y.
- **X connu sans erreur importante** : une erreur de mesure sur X biaise la pente vers 0 (atténuation, ou dilution de la régression).
- **Pas de point influent aberrant** : un point isolé à une extrémité de l'étendue des X peut déterminer à lui seul la pente. Examinez le graphe et les résidus, et vérifiez la donnée avant toute exclusion.

### Pas à pas dans Variance

1. Créez une table **XY** : les valeurs de X dans la colonne X, chaque groupe dans un jeu de données. Les réplicats de Y (sous-colonnes) sont acceptés, ainsi que les formats de données résumées (moyenne avec SD, SEM, %CV ou limites) : seules les moyennes sont alors utilisées, sans pondération. Pour suivre l'exemple : fenêtre Démarrer, type XY, « Exemple », exemple « Régression linéaire simple ».
2. Choisissez **Analyse › Courbes et régression › Régression linéaire simple**, le bouton de régression linéaire du groupe Analyses du ruban (info-bulle « Régression linéaire simple »), ou **Analyser** puis « Régression linéaire simple » dans la fenêtre « Choisir une analyse ».
3. La fenêtre « Régression linéaire simple - Paramètres » s'ouvre sur l'onglet **Options** :
  - « Interpoler les inconnues sur la courbe d’étalonnage » (décochée) : pour chaque ligne qui a une valeur Y mais pas de X, calcule le X correspondant sur la droite et son intervalle de confiance ;
  - « Comparer les pentes et les ordonnées à l’origine » (cochée) : compare les droites des jeux de données analysés ; il faut au moins deux jeux, d'au moins 3 points chacun, et aucune contrainte ;
  - « Contraintes » : « Aucune contrainte » (par défaut) ou « La droite doit passer par le point (X0, Y0) », avec les champs « X0 » et « Y0 » (0 et 0 par défaut, soit une droite passant par l'origine) ;
  - « Réplicats » : « Chaque réplicat comme un point distinct » (par défaut) ou « Seulement la moyenne des réplicats » ;
  - « Test des séquences pour la non-linéarité » (décochée) ;
  - « Graphe » : « Pas de bandes » (par défaut), « Bandes de confiance » ou « Bandes de prédiction » ;
  - « Table des résidus » (décochée) ;
  - « Niveau de confiance (%) » (95 par défaut), « Chiffres significatifs » et « Format des valeurs p » ;
  - « Seuil de signification (alpha) » (0,05 par défaut) : seuil de la ligne « Slope different from zero » et de la décision de comparer les ordonnées à l'origine.
4. Onglet **Jeux de données** : cochez les jeux de données à ajuster (une droite par jeu).
5. Cliquez sur **OK**. La feuille de résultats est créée, et la droite (avec ses bandes si vous les avez demandées) est ajoutée à chaque graphe de la table ; un graphe est créé s'il n'en existe pas. La droite est tracée de la plus petite à la plus grande valeur de X du jeu.

Il faut au moins 3 points par jeu (2 avec une contrainte) ; un jeu qui n'en a pas assez n'est pas analysé et n'apparaît pas dans les résultats (si aucun jeu n'en a assez, un message l'indique).

### Calculs

Notations : n points (xi, yi), chaque réplicat comptant pour un point avec l'option par défaut ; C le niveau de confiance (0,95 par défaut).

```
x̄ = Σxi / n          ȳ = Σyi / n
Sxx = Σ(xi − x̄)²      Syy = Σ(yi − ȳ)²      Sxy = Σ(xi − x̄)(yi − ȳ)

Slope          b = Sxy / Sxx
Y-intercept    a = ȳ − b·x̄
X-intercept    −a / b                 1/slope = 1 / b

SSres = Σ(yi − a − b·xi)²             ddl = n − 2
Sy.x  = √( SSres / (n − 2) )          écart-type des résidus
SE(b) = Sy.x / √Sxx
SE(a) = Sy.x · √( 1/n + x̄²/Sxx )
IC    : b ± t*·SE(b)   et   a ± t*·SE(a)
        t* = quantile (1 + C)/2 de la loi t de Student à n − 2 ddl

R²    = 1 − SSres / Syy
F     = (Syy − SSres) / Sy.x²         DFn = 1, DFd = n − 2
P     = Prob( F(1 ; n − 2) ≥ F )
```

Le test F équivaut au test t de la pente : F = t² avec t = b / SE(b), et le P est bilatéral (pente différente de 0 dans un sens ou dans l'autre). Sans contrainte, R² est le carré du coefficient de corrélation de Pearson entre X et Y.

**Bandes.** La droite prédit Ŷ(x) = a + b·x. Variance calcule les bandes en 101 points répartis entre le plus petit et le plus grand X du jeu :

```
bande de confiance    Ŷ(x) ± t*·Sy.x·√( 1/n + (x − x̄)²/Sxx )
bande de prédiction   Ŷ(x) ± t*·Sy.x·√( 1 + 1/n + (x − x̄)²/Sxx )
```

La bande de confiance est formée des intervalles de confiance, point par point, de la moyenne de Y en chaque x (ce n'est pas une bande simultanée de type Working-Hotelling) ; elle est la plus étroite en x = x̄ et s'évase aux extrémités. La bande de prédiction doit contenir, en chaque x, une nouvelle observation avec la probabilité C : elle ajoute la dispersion des points (le terme 1 sous la racine) et reste donc beaucoup plus large.

**Interpolation.** Pour une inconnue (ligne sans X ; s'il y a des réplicats, leur moyenne), X = (Y − a) / b. L'intervalle de confiance de X est obtenu en coupant la droite horizontale d'ordonnée Y par les deux branches de la bande de confiance (résolution numérique) ; si la droite horizontale ne coupe pas une branche, la cellule reste vide. Cet intervalle ne tient compte que de l'incertitude de la droite, pas de l'erreur de mesure de l'inconnue elle-même.

**Droite passant par un point (X0, Y0).** Un seul paramètre est alors estimé :

```
S0xx = Σ(xi − X0)²        S0xy = Σ(xi − X0)(yi − Y0)
b = S0xy / S0xx           a = Y0 − b·X0
ddl = n − 1               Sy.x = √( SSres / (n − 1) )
SE(b) = Sy.x / √S0xx      SE(a) = |X0| · SE(b)        (0 pour une droite passant par l'origine)
F = ( b / SE(b) )²        DFn = 1, DFd = n − 1
R² = 1 − SSres / Syy      (peut être négatif)
bandes : Ŷ(x) ± t*·Sy.x·√( (x − X0)²/S0xx )   et   Ŷ(x) ± t*·Sy.x·√( 1 + (x − X0)²/S0xx )
```

R² compare toujours la droite à une droite horizontale passant par ȳ ; une droite contrainte peut être moins bonne que cette droite horizontale, d'où un R² négatif. La comparaison des droites n'est pas faite quand une contrainte est appliquée.

**Test des séquences (runs test).** Les résidus sont rangés par X croissant ; les résidus nuls sont ignorés. Avec n1 résidus positifs, n2 négatifs et R séquences (suites de résidus de même signe), Variance calcule la probabilité exacte d'observer R séquences ou moins si les signes étaient disposés au hasard :

```
N = n1 + n2          C(m, j) = nombre de combinaisons de j parmi m
P(R = 2k)     = 2 · C(n1 − 1, k − 1) · C(n2 − 1, k − 1) / C(N, n1)
P(R = 2k + 1) = [ C(n1 − 1, k) · C(n2 − 1, k − 1) + C(n1 − 1, k − 1) · C(n2 − 1, k) ] / C(N, n1)
P value (runs) = somme des P(R = r) pour r = 2 … R          (unilatéral)
```

Trop peu de séquences (P petit) signifie que les points restent du même côté de la droite sur des plages de X : la relation est courbe. Le test exige au moins un résidu de chaque signe.

**Comparaison des droites (analyse de covariance).** Pour k jeux de données totalisant N points, Variance compare trois modèles emboîtés (Sxx,j, Syy,j et Sxy,j sont les sommes du jeu j, calculées autour de ses propres moyennes) :

```
droites séparées      SSsep = Σj SSres,j                                   ddl = N − 2k
droites parallèles    pente commune bc = Σj Sxy,j / Σj Sxx,j
                      SScom = Σj Syy,j − (Σj Sxy,j)² / Σj Sxx,j            ddl = N − k − 1
droite unique         SSuni = SSres d'une droite ajustée à tous les points   ddl = N − 2

Pentes égales ?       F = [ (SScom − SSsep) / (k − 1) ] / [ SSsep / (N − 2k) ]
                      DFn = k − 1, DFd = N − 2k
Ordonnées égales ?    F = [ (SSuni − SScom) / (k − 1) ] / [ SScom / (N − k − 1) ]
                      DFn = k − 1, DFd = N − k − 1
```

Le second test est calculé sauf si le premier est significatif (P < α) : comparer les ordonnées à l'origine de droites non parallèles n'a pas de sens, puisque leur écart dépend de X. Les sommes de carrés qui ne dépassent pas le bruit d'arrondi, (64ε)²·Σ(y − y₁)², sont comptées nulles, comme en ANOVA : avec des droites qui passent exactement par leurs points, F est infini, ou indéfini (cellule vide) si la différence testée est nulle elle aussi ; un test des pentes indéfini (pentes identiques) n'empêche pas la comparaison des ordonnées à l'origine. Il teste alors si les droites parallèles sont confondues (même « élévation »). Avec trois jeux ou plus, ces tests sont globaux : ils ne disent pas quelles droites diffèrent.

### Lire les résultats

Onglet « Main results », une colonne par jeu de données :

- « Fitted parameters » : « Slope » (en unités de Y par unité de X), « Y-intercept » (Y prédit pour X = 0, parfois hors du domaine étudié et sans signification biologique), « X-intercept » (valeur de X où la droite coupe Y = 0) et « 1/slope ».
- « Std. Error » : erreurs types de la pente et de l'ordonnée à l'origine.
- « 95% CI » (le libellé suit le niveau choisi) : intervalles de confiance de la pente et de l'ordonnée à l'origine. Si l'IC de la pente ne contient pas 0, la pente est significativement non nulle au seuil correspondant.
- « Goodness of Fit » : « R squared », la fraction de la variance de Y expliquée par la droite (entre 0 et 1 sans contrainte), et « Sy.x », l'écart-type des résidus, dans l'unité de Y.
- « Slope different from zero » : « F », « DFn », « DFd », « P value » et « Slope different from zero » (« Significant » si P < α, sinon « Not significant »). Le P est la probabilité d'obtenir une pente au moins aussi éloignée de 0 si la vraie pente était nulle.
- « Runs test » (si demandé) : « P value (runs) ». Un P petit signale un écart à la linéarité ; un P grand ne prouve pas la linéarité (le test est peu puissant avec peu de points).
- « Data » : « Number of X values » (nombre de valeurs de X distinctes), « Count of values » (nombre de points utilisés, réplicats compris avec l'option par défaut) et « Equation » (par exemple `Y = 1.746*X + 5.615`, avec « - » à la place de « + » si l'ordonnée à l'origine est négative ; quatre chiffres significatifs).

Onglet « Comparison of the lines » (colonne « Value », au moins deux jeux) : sous « Equality of the slopes », « F », « DFn », « DFd » et « P value ». Si les pentes ne diffèrent pas significativement viennent ensuite « Pooled slope » (la pente commune bc) puis, sous « Equality of the intercepts », « F », « DFn », « DFd » et « P value » ; sinon, une ligne « Conclusion » indique « The slopes are significantly different; intercepts are not compared ».

Onglet « Interpolated X values » (option d'interpolation) : colonnes « Y », « X » et « 95% CI », une section par jeu de données et une ligne par inconnue (libellé de la ligne, ou « Row n »).

Table de sortie « Residuals » (option « Table des résidus ») : une table XY dont la colonne X reprend les X des points et dont chaque jeu de données, nommé d'après le jeu analysé (« Sample A residuals », par exemple), contient les résidus yi − Ŷ(xi) ; les jeux sont placés les uns sous les autres. Tracez-la (**Tracer ces résultats**) pour obtenir le graphe des résidus.

Le dernier onglet, « Résumé des résultats », énonce en phrases, pour chaque jeu, la pente avec son intervalle de confiance, la part de la variation de Y expliquée par la droite (R²) et le test d'une pente nulle, puis la comparaison des pentes et, si elles ne diffèrent pas, celle des ordonnées à l'origine (avec la pente commune).

### Exemple travaillé

Données d'exemple « Régression linéaire simple » (table XY, temps en minutes) :

```
Time (min)   0      2      4      6      8      10     12     14     16     18
Sample A     5.96   8.419  13.49  15.82  19.49  23.37  26.21  29.56  32.75  38.24
Sample B     12.26  13.29  17.41  18.69  18.88  23.44  26.6   27.09  31.55  33.26
```

Calcul à la main pour Sample A (n = 10) :

```
x̄ = 9          ȳ = 21,3309
Sxx = 330      Syy = 1010,2155      Sxy = 576,2370
b = 576,2370 / 330 = 1,746173
a = 21,3309 − 1,746173 × 9 = 5,615345
SSres = 4,006179          Sy.x = √(4,006179 / 8) = 0,707653
SE(b) = 0,707653 / √330 = 0,038955
SE(a) = 0,707653 × √(1/10 + 81/330) = 0,415926
t*(0,975 ; 8) = 2,3060
IC 95 % de b = 1,746173 ± 2,3060 × 0,038955 = [1,6563 ; 1,8360]
IC 95 % de a = 5,615345 ± 2,3060 × 0,415926 = [4,656 ; 6,574]
R² = 1 − 4,006179 / 1010,2155 = 0,99603
F = (1010,2155 − 4,0062) / 0,500772 = 2009,3      DFn = 1, DFd = 8      P = 6,8 × 10⁻¹¹
```

Variance affiche (réglages par défaut) :

```
                                   Sample A               Sample B
Fitted parameters
Slope                              1.746                  1.192
Y-intercept                        5.615                  11.51
X-intercept                        -3.216                 -9.656
1/slope                            0.5727                 0.8386
Std. Error
Slope                              0.03896                0.06083
Y-intercept                        0.4159                 0.6495
95% CI
Slope                              1.656 to 1.836         1.052 to 1.333
Y-intercept                        4.656 to 6.574         10.02 to 13.01
Goodness of Fit
R squared                          0.996                  0.9796
Sy.x                               0.7077                 1.105
Slope different from zero
F                                  2009                   384.3
DFn                                1                      1
DFd                                8                      8
P value                            <0.0001                <0.0001
Slope different from zero          Significant            Significant
Data
Number of X values                 10                     10
Count of values             10                     10
Equation                           Y = 1.746*X + 5.615    Y = 1.192*X + 11.51
```

**Comparaison des pentes.** Onglet « Comparison of the lines » : SSsep = 4,0062 + 9,7692 = 13,7754 (ddl 16) ; pente commune bc = (576,237 + 393,510) / (330 + 330) = 1,4693 et SScom = 64,3650 (ddl 17) ; F = (64,3650 − 13,7754) / (13,7754 / 16) = 58,76, DFn = 1, DFd = 16, P = 9,6 × 10⁻⁷. Les pentes diffèrent : Variance n'affiche pas la pente commune et conclut « The slopes are significantly different; intercepts are not compared ». Avec deux jeux, ce F est le carré du t de la différence des pentes : (1,7462 − 1,1925) / √(0,86096 × (1/330 + 1/330)) = 7,666, et 7,666² = 58,76.

**Test des séquences.** Avec « Test des séquences pour la non-linéarité », les résidus de Sample A rangés par X sont 0,345 ; −0,689 ; 0,890 ; −0,272 ; −0,095 ; 0,293 ; −0,359 ; −0,502 ; −0,804 ; 1,194 : n1 = 4 positifs, n2 = 6 négatifs et R = 7 séquences. Sur les C(10, 4) = 210 dispositions possibles des signes, 185 ont 7 séquences ou moins : « P value (runs) » = 185/210 = 0,8810. Rien n'indique un écart à la linéarité. Pour Sample B (7 résidus positifs, 3 négatifs, 7 séquences, le maximum possible), P = 1.

**Bandes.** En X = 9 (= x̄), Ŷ = 21,331 ; la bande de confiance à 95 % va de 20,815 à 21,847 (demi-largeur 2,3060 × 0,7077 × √0,1 = 0,516) et la bande de prédiction de 19,619 à 23,042 (demi-largeur 2,3060 × 0,7077 × √1,1 = 1,712). En X = 0, la bande de confiance coïncide avec l'IC de l'ordonnée à l'origine (4,656 à 6,574).

**Interpolation.** Ajoutez une onzième ligne avec Y = 20 dans Sample A et sans X, puis cochez « Interpoler les inconnues sur la courbe d’étalonnage » : l'onglet « Interpolated X values » donne, à la ligne « Row 11 », X = (20 − 5,6153) / 1,7462 = 8,238 et un IC à 95 % de 7,937 à 8,534.

**Droite forcée par l'origine.** Avec « La droite doit passer par le point (X0, Y0) » et X0 = Y0 = 0, Sample B donne une pente de 2,102 (IC 95 % 1,658 à 2,545, DFd = 9), Sy.x = 6,613 au lieu de 1,105 et R² = 0,1783 au lieu de 0,9796 : la droite contrainte décrit mal des données dont l'ordonnée à l'origine est nettement positive (11,51 ; IC 95 % 10,02 à 13,01).

### Rédiger les résultats

« Le signal augmentait linéairement avec le temps (régression linéaire, 10 points par échantillon) : pente 1,75 unité/min (IC 95 % 1,66 à 1,84) pour l'échantillon A et 1,19 unité/min (IC 95 % 1,05 à 1,33) pour l'échantillon B (R² = 0,996 et 0,980) ; les pentes différaient significativement (F(1, 16) = 58,8 ; P < 0,0001). »

Précisez l'unité de la pente, le nombre de points (et si des réplicats ont été traités comme des points indépendants) et l'intervalle de confiance, pas seulement le P.

### Pièges fréquents

- **Extrapoler** au-delà des X étudiés : rien ne garantit que la relation reste linéaire, et les bandes s'élargissent rapidement.
- **Juger la linéarité sur R²** : une courbe régulière peut donner R² = 0,99. Regardez les résidus et le test des séquences.
- **Confondre pente significative et relation forte** : avec beaucoup de points, une pente minime est significative ; inversement, P > 0,05 ne prouve pas l'absence de relation (regardez l'IC de la pente).
- **Inverser X et Y** : la régression de Y sur X n'est pas celle de X sur Y (la pente de X en fonction de Y n'est pas 1/b, sauf si r = ±1). Mettez en X la variable contrôlée, ou celle qui sert à prédire ; pour comparer deux méthodes de mesure, utilisez la régression de Deming.
- **Forcer la droite par l'origine** parce que « Y doit valoir 0 quand X = 0 » : la relation peut ne pas être linéaire près de 0, ou la méthode avoir un blanc. Ne contraignez que si la théorie l'impose et que les données le confirment (l'IC de l'ordonnée à l'origine contient 0) ; le R² d'une droite contrainte peut être négatif.
- **Réplicats non indépendants traités comme des points** : avec « Chaque réplicat comme un point distinct », des réplicats techniques d'un même échantillon gonflent n et rendent les IC trop étroits ; choisissez alors « Seulement la moyenne des réplicats ». Les moyennes ont toutes le même poids, quel que soit leur nombre de réplicats.
- **Erreur de mesure sur X** : elle biaise la pente vers 0. La régression ordinaire reste valable pour prédire Y à partir d'un X mesuré de la même façon, mais pas pour estimer la vraie pente.
- **IC d'une valeur interpolée** : il n'inclut pas l'erreur de mesure de l'inconnue et sous-estime donc l'incertitude d'un dosage isolé.
- **Ordonnées à l'origine de droites non parallèles** : Variance ne les compare pas. Si l'écart entre groupes à une valeur donnée de X vous intéresse, utilisez une régression linéaire multiple avec une variable de groupe catégorielle, X recentré sur cette valeur et l'option « Inclure les interactions d’ordre deux ».

---

## Régression de Deming

La régression de Deming ajuste une droite quand X et Y sont tous deux mesurés avec erreur, typiquement pour comparer deux méthodes de mesure appliquées aux mêmes échantillons. La régression ordinaire suppose X exact : si X est entaché d'erreur, sa pente est biaisée vers 0. La régression de Deming tient compte des deux erreurs, à condition de connaître le rapport de leurs variances ; quand les deux erreurs ont le même écart-type, elle se confond avec la régression orthogonale, qui minimise les distances perpendiculaires des points à la droite. Variance donne la pente, l'ordonnée et l'abscisse à l'origine, les erreurs types de la pente et de l'ordonnée à l'origine estimées par jackknife, et leurs intervalles de confiance.

### Quand l'utiliser

- Comparer deux méthodes (deux appareils, deux laboratoires) qui mesurent la même grandeur sur les mêmes échantillons : une pente différente de 1 signale un biais proportionnel, une ordonnée à l'origine différente de 0 un biais constant.
- Plus généralement, décrire la relation entre deux variables mesurées avec des erreurs du même ordre (régression dite « de modèle II »).
- Pas pour prédire Y à partir de X : pour une prédiction, la régression ordinaire de Y sur X reste la bonne méthode, même si X est imprécis, pourvu que les futurs X soient mesurés de la même façon.
- En complément de l'analyse de Bland-Altman (chapitre « Comparaison de méthodes et courbes ROC »), qui décrit l'accord entre les méthodes. La corrélation, elle, ne mesure pas l'accord.

### Hypothèses et vérifications

- **Relation linéaire** entre les vraies valeurs mesurées par les deux méthodes. Vérification : le graphe XY avec la droite.
- **Erreurs de mesure** indépendantes, de loi normale, de moyenne nulle et d'écart-type constant sur tout le domaine (erreur absolue constante). Si l'erreur est proportionnelle à la valeur (CV constant) et que le domaine est large, la régression de Deming non pondérée est mal adaptée ; Variance ne propose ni la régression de Deming pondérée ni la méthode de Passing-Bablok.
- **Rapport des variances des erreurs connu** : égal à 1 (même écart-type d'erreur pour les deux méthodes, option par défaut), ou estimé à partir de mesures répétées. Avec des doublets, l'écart-type d'erreur d'une méthode s'estime par √(Σdi² / 2m), où di est l'écart entre les deux mesures du i-ème échantillon et m le nombre d'échantillons mesurés en double.
- **Échantillons indépendants** couvrant toute l'étendue utile : un domaine étroit par rapport aux erreurs de mesure donne une pente très imprécise.

### Pas à pas dans Variance

1. Créez une table **XY** : en X la méthode de référence (ou la première méthode), en Y l'autre méthode, une ligne par échantillon. Chaque jeu de données est une comparaison distincte. Si Y a des réplicats, chacun compte comme un point associé au même X ; pour utiliser des moyennes, saisissez-les directement.
2. Choisissez **Analyse › Courbes et régression › Régression de Deming**.
3. Onglet **Options** :
  - « Erreurs » : « X et Y ont le même ET d’erreur » (par défaut) ou « Saisir l’ET des erreurs en X et en Y » ;
  - « ET des erreurs en X » et « ET des erreurs en Y » (1 par défaut), utilisés seulement avec la seconde option, chacun dans l'unité de sa variable ; seul leur rapport compte (deux valeurs égales équivalent à la première option) ;
  - « Niveau de confiance (%) », « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**. La droite de Deming est tracée sur le graphe de la table, de la plus petite à la plus grande valeur de X. Il faut au moins 3 paires par jeu.

### Calculs

```
λ = ( ET des erreurs en Y / ET des erreurs en X )²     (λ = 1 avec « X et Y ont le même ET d’erreur »)
sxx = Σ(xi − x̄)² / (n − 1)    syy = Σ(yi − ȳ)² / (n − 1)    sxy = Σ(xi − x̄)(yi − ȳ) / (n − 1)
d   = syy − λ·sxx

Slope         b = [ d + √( d² + 4·λ·sxy² ) ] / (2·sxy)
Y-intercept   a = ȳ − b·x̄
X-intercept   −a / b
```

C'est l'estimation du maximum de vraisemblance de la pente dans le modèle à erreurs sur les deux variables, quand le rapport λ des variances d'erreur (Y sur X) est connu. La pente de Deming est toujours comprise entre la pente de la régression ordinaire de Y sur X (sxy/sxx) et l'inverse de la pente de la régression de X sur Y (syy/sxy) ; elle tend vers la première quand λ devient très grand (X presque exact) et vers la seconde quand λ tend vers 0 (Y presque exact).

**Erreurs types par jackknife.** Variance refait le calcul n fois en retirant chaque fois un point :

```
b(−i), a(−i)  = pente et ordonnée à l'origine calculées sans le point i     (i = 1 … n)
b̄(·)          = moyenne des n valeurs b(−i)
SE(b) = √[ (n − 1)/n · Σ ( b(−i) − b̄(·) )² ]        (de même pour SE(a))
IC    : b ± t*·SE(b)   et   a ± t*·SE(a),    t* = quantile (1 + C)/2 de la loi t à n − 2 ddl
```

Les estimations affichées sont celles de l'échantillon complet (pas la version corrigée du biais par jackknife). L'analyse ne calcule ni P ni R² : pour juger un biais, regardez si l'IC de la pente contient 1 et si celui de l'ordonnée à l'origine contient 0.

### Lire les résultats

Onglet « Main results », une colonne par jeu de données :

- « Fitted parameters » : « Slope », « Y-intercept » et « X-intercept ».
- « Std. Error (jackknife) » : « Slope » et « Y-intercept ».
- « 95% CI » : « Slope » et « Y-intercept ». Un IC de la pente qui exclut 1 indique un biais proportionnel significatif ; un IC de l'ordonnée à l'origine qui exclut 0, un biais constant significatif.
- « Number of XY pairs ».

### Exemple travaillé

Glycémie (mmol/L) de 12 échantillons mesurée par deux méthodes, saisie dans une table XY :

```
Méthode A (X)   4.5   4.4   5.3   5.2   6.4   6.1   6.1   7.4   7.3   8.2   7.9   9.0
Méthode B (Y)   4.41  5.54  5.16  6.38  6.30  7.32  6.83  7.65  8.37  8.00  9.12  9.14
```

Calcul à la main avec les options par défaut (λ = 1) :

```
x̄ = 6,48333    ȳ = 7,01833
sxx = 2,219697    syy = 2,327306    sxy = 2,088424
d = 2,327306 − 2,219697 = 0,107609
b = [ 0,107609 + √(0,107609² + 4 × 2,088424²) ] / (2 × 2,088424)
  = (0,107609 + 4,178234) / 4,176848 = 1,02610
a = 7,01833 − 1,02610 × 6,48333 = 0,36582
SE(b) jackknife = 0,16023      t*(0,975 ; 10) = 2,2281
IC 95 % de b = 1,02610 ± 2,2281 × 0,16023 = [0,6691 ; 1,3831]
```

Variance affiche :

```
Fitted parameters
Slope                    1.026
Y-intercept              0.3658
X-intercept              -0.3565
Std. Error (jackknife)
Slope                    0.1602
Y-intercept              1.07
95% CI
Slope                    0.6691 to 1.383
Y-intercept              -2.018 to 2.75
Number of XY pairs       12
```

Sur les mêmes données, la régression linéaire simple donne une pente de 0,9409 (IC 95 % 0,656 à 1,226) et l'inverse de la pente de X sur Y vaut 2,327306 / 2,088424 = 1,1144 : la pente de Deming (1,026) se situe entre les deux, et la pente ordinaire est atténuée par l'erreur sur X. Avec « Saisir l’ET des erreurs en X et en Y », « ET des erreurs en X » = 0,2 et « ET des erreurs en Y » = 0,3 (λ = 2,25), la pente devient 0,9917 (IC 95 % 0,650 à 1,334) et l'ordonnée à l'origine 0,5886 (IC 95 % −1,717 à 2,894).

Interprétation : l'IC de la pente contient 1 et celui de l'ordonnée à l'origine contient 0, aucun biais n'est donc mis en évidence. Mais ces intervalles sont larges : un biais proportionnel de −33 % à +38 % reste compatible avec les données. Douze échantillons ne suffisent pas pour conclure que les méthodes sont équivalentes.

### Rédiger les résultats

« La méthode B a été comparée à la méthode A sur 12 échantillons par une régression de Deming (rapport des variances d'erreur supposé égal à 1) : pente 1,03 (IC 95 % 0,67 à 1,38, erreur type par jackknife), ordonnée à l'origine 0,37 mmol/L (IC 95 % −2,02 à 2,75). Aucun biais constant ou proportionnel n'a été mis en évidence, mais l'étude ne permet pas d'exclure un biais proportionnel de l'ordre de ±35 %. »

Indiquez toujours le rapport des variances d'erreur utilisé et, si possible, complétez par un graphe de Bland-Altman.

### Pièges fréquents

- **Régression ordinaire pour comparer des méthodes** : sa pente est biaisée vers 0 dès que X est imprécis ; l'écart est d'autant plus grand que le domaine est étroit par rapport aux erreurs.
- **Mauvais rapport des variances d'erreur** : supposer des écarts-types égaux quand une méthode est bien plus précise que l'autre biaise la pente. Si le rapport est mal connu, refaites l'analyse avec plusieurs valeurs plausibles et vérifiez que la conclusion ne change pas.
- **Corrélation élevée ≠ accord** : r = 0,99 n'exclut ni un biais constant ni un biais proportionnel.
- **IC contenant 1 ≠ équivalence** : cela signifie seulement qu'aucun biais n'a été détecté ; jugez la largeur de l'IC au regard du biais cliniquement acceptable.
- **Échanger X et Y** : avec « X et Y ont le même ET d’erreur », la pente obtenue devient exactement 1/b (la droite est la même) ; avec des écarts-types saisis, échangez-les aussi.
- **Points aberrants** : un échantillon aberrant influence fortement la pente et son erreur type jackknife ; examinez le graphe et le graphe de Bland-Altman.
- **Erreur proportionnelle sur un large domaine** : la régression non pondérée donne trop de poids aux fortes valeurs.
- **Utiliser la droite de Deming pour prédire Y** à partir de X : utilisez la régression ordinaire.

---

## Régression linéaire multiple

La régression linéaire multiple explique une variable continue Y par plusieurs variables explicatives, continues ou catégorielles : Y = β0 + β1·X1 + … + βk·Xk + ε. Les coefficients sont estimés par les moindres carrés ; chacun mesure l'effet de sa variable quand les autres variables du modèle restent constantes (effet « ajusté »). Variance donne les coefficients avec leur erreur type, leur intervalle de confiance, leur test t et leur facteur d'inflation de la variance (VIF), puis R², R² ajusté, Sy.x, AICc et le test F global. Une option ajoute les interactions entre paires de variables ; une autre remplace les moindres carrés par une régression de Poisson, adaptée aux comptages.

### Quand l'utiliser

- Plusieurs facteurs influencent Y et vous voulez l'effet de chacun ajusté sur les autres (prise en compte de facteurs de confusion mesurés), ou une équation de prédiction.
- Vous mélangez variables continues et catégorielles, par exemple pour comparer des groupes en ajustant sur une covariable (analyse de covariance).
- Vous voulez savoir si l'effet d'une variable dépend d'une autre (interaction).
- Y est un comptage (nombre de cellules, de colonies, d'événements) : option « Poisson (Y est un comptage) » ou, si les comptages sont surdispersés (variance supérieure à la moyenne), « Binomiale négative (comptage surdispersé) ».
- Y binaire : régression logistique multiple ; temps de survie avec censure : modèle de Cox ; un seul X continu : régression linéaire simple (mêmes résultats).

### Hypothèses et vérifications

- **Linéarité et additivité** : la moyenne de Y varie linéairement avec chaque variable continue, les autres étant fixées, et les effets s'additionnent (sauf interactions incluses dans le modèle).
- **Indépendance** des observations : une ligne de la table correspond à un sujet indépendant.
- **Résidus de loi normale et de variance constante** (moindres carrés). Vérification : le graphe créé automatiquement à partir de la table « Actual vs predicted » montre les valeurs observées et les résidus en fonction des valeurs prédites ; les résidus doivent former une bande horizontale sans courbure ni entonnoir.
- **Colinéarité limitée** entre variables explicatives : regardez la colonne « VIF ».
- **Effectif suffisant** : on recommande souvent au moins 10 à 20 observations par coefficient estimé.
- **Variables explicatives mesurées sans erreur importante.**
- **Régression de Poisson** : comptages indépendants, logarithme de la moyenne linéaire dans les variables explicatives, variance égale à la moyenne (pas de surdispersion).
- **Régression binomiale négative** : mêmes hypothèses, sauf que la variance peut dépasser la moyenne et croît avec elle (μ + μ²/θ) ; les comptages doivent être des nombres entiers.

### Pas à pas dans Variance

1. Créez une table **Variables multiples** : une ligne par sujet, une colonne par variable. Une variable contenant du texte (M/F) est catégorielle ; une variable codée par des nombres est traitée comme continue, sauf si vous lui donnez le type **Catégorielle** (clic droit sur l'en-tête de la colonne : **Auto**, **Continue**, **Catégorielle**, **Étiquette**). Le niveau de référence d'une variable catégorielle est son premier niveau, c'est-à-dire en pratique le premier rencontré en parcourant la table de haut en bas. Pour suivre l'exemple : type Variables multiples, données d'exemple « Étude clinique (variables continues, catégorielles et issue) ».
2. Choisissez **Analyse › Courbes et régression › Régression linéaire multiple**.
3. Onglet **Modèle** :
  - « Variable dépendante (Y) » : la variable à expliquer (liste) ;
  - « Variables indépendantes » : les variables explicatives (cases à cocher). Si aucune n'est cochée, Variance prend toutes les autres variables cochées dans l'onglet « Jeux de données », sauf celles de type Étiquette ;
  - « Inclure les interactions d’ordre deux » (décochée) : ajoute le produit de chaque paire de variables ;
  - « Inclure une ordonnée à l’origine » (cochée) : terme constant β0 ;
  - « Type de régression » : « Moindres carrés » (par défaut), « Poisson (Y est un comptage) » ou « Binomiale négative (comptage surdispersé) » ;
  - « Termes du modèle » (vide par défaut) : les termes du modèle, un par ligne ou séparés par des virgules : une variable (`Age`), une interaction (`Age*Sex`, `Age*Sex*Dose`) ou une puissance (`Age^2`, `Age^3`) ; les noms s'écrivent comme dans la table, sans tenir compte des majuscules, une espace pouvant s'écrire `_`. Vide : les variables cochées ci-dessus (et leurs interactions deux à deux si la case est cochée) ; avec des termes, ces cases sont ignorées .
4. Onglet **Comparer** : « Comparer au même modèle sans » (vide par défaut) : les termes à retirer pour obtenir un modèle plus simple, emboîté dans le premier, séparés par des virgules (par exemple `Age*Sex, Age^2`). Les deux modèles sont ajustés sur les mêmes lignes et comparés (voir Calculs).
5. Onglet **Options** : « Niveau de confiance (%) », « Chiffres significatifs » et « Format des valeurs p ».
6. Onglet **Jeux de données**, puis **OK**. Seules les lignes complètes (aucune valeur manquante pour Y ni pour les variables du modèle) sont utilisées ; il en faut au moins une de plus que de coefficients, sinon Variance affiche « not enough complete rows for this model ». Un graphe de la table « Actual vs predicted » est créé.

### Calculs

**Matrice du modèle.** Variance construit une colonne de 1 (si « Inclure une ordonnée à l’origine » est cochée), une colonne par variable continue, L − 1 colonnes indicatrices par variable catégorielle à L niveaux (nommées « Variable[niveau] », valant 1 pour les sujets de ce niveau et 0 sinon ; le niveau de référence, premier niveau présent dans les lignes analysées, n'a pas de colonne, et un niveau sans aucun sujet est ignoré) et, avec les interactions, le produit de chaque paire de colonnes appartenant à deux variables différentes (nommé « A:B »).

```
y = Xβ + ε                 X : matrice n × p (p colonnes, constante comprise)
                           X' : transposée de X
β̂ = (X'X)⁻¹ X'y            (calculé par une décomposition QR de Householder)
ŷ = Xβ̂     ei = yi − ŷi     SSres = Σ ei²
ddl = n − p                s² = SSres / (n − p)       Sy.x = s
SE(β̂j) = s · √[ (X'X)⁻¹ ]jj
t = β̂j / SE(β̂j)            P bilatéral, loi t à n − p ddl
IC : β̂j ± t*·SE(β̂j)        t* = quantile (1 + C)/2 de la loi t à n − p ddl

SStot = Σ(yi − ȳ)²          (Σyi² sans constante)
SSreg = Σ(ŷi − ȳ)²          (Σŷi² sans constante) ; SSreg = SStot − SSres
R² = SSreg / SStot = 1 − SSres / SStot      Multiple R = √R²
R² ajusté = 1 − (1 − R²)·(n − 1)/(n − p)          (n au lieu de n − 1 sans constante)
F = [ SSreg / (p − 1) ] / s²     DFn = p − 1, DFd = n − p      (DFn = p sans constante)
RMSE = √( SSres / n )
AICc = n·ln(SSres / n) + 2K + 2K(K + 1) / (n − K − 1)       K = p + 1
VIFj = 1 / (1 − R²j)        R²j : R² de la régression de la colonne j sur les autres colonnes
                             conservées et une constante (même quand le modèle n'a pas de constante)
```

Une colonne colinéaire aux précédentes (combinaison linéaire des colonnes conservées avant elle, dont elle s'écarte de moins de 10⁻⁹ fois sa norme) est retirée avant l'ajustement : son coefficient reste vide et p ne compte que les colonnes conservées. Le VIF est calculé pour chaque colonne conservée, y compris chaque indicatrice et chaque produit d'interaction ; il n'a de sens qu'avec une constante dans le modèle. Il est infini (cellule vide) quand la colonne est, avec la constante, une combinaison des autres colonnes à la même tolérance près (cela arrive dans un modèle sans constante), et vide pour une colonne sans variabilité. Le test F compare le modèle à une droite horizontale Y = ȳ (à Y = 0 sans constante) ; quand il ne reste aucune colonne en dehors de la constante, R² vaut 0 et F et sa P restent vides.

Avec une constante, l'ajustement est calculé sur les colonnes et sur Y diminués chacun d'une valeur commune (soustraction exacte pour des valeurs proches), ce qui ne change pas le modèle ; les estimations et leur covariance sont ensuite ramenées exactement aux colonnes d'origine. Des variables proches de 10⁹ gardent ainsi tous leurs chiffres. SSreg est calculée à partir des valeurs ajustées, ce qui garde la précision d'un petit R².

**Régression de Poisson.** Le modèle est log μi = xi'β, où μi est le comptage moyen attendu du sujet i, et Yi suit une loi de Poisson de moyenne μi. Les coefficients sont estimés par maximum de vraisemblance, par moindres carrés itérativement repondérés (IRLS) :

```
départ : β0 = ln ȳ (avec une constante), autres coefficients nuls
itération : η = Xβ,  μ = exp(η),  W = diag(μ),  z = η + (y − μ)/μ,  β ← (X'WX)⁻¹ X'Wz
pas : divisé par 2 (jusqu'à 30 fois) tant qu'il augmenterait −2·LL
arrêt : quand −2·LL varie de moins de 10⁻¹⁰ en valeur relative (100 itérations au plus)

SE(β̂j) = √[ (X'WX)⁻¹ ]jj      z = β̂j / SE(β̂j)      P = 2·[1 − Φ(|z|)]
IC : β̂j ± z*·SE(β̂j)          z* = quantile (1 + C)/2 de la loi normale
Rate ratio = exp(β̂j), IC = exponentielle des bornes
LL = Σ [ yi·ln μi − μi − ln(yi!) ]
Deviance = 2·Σ [ yi·ln(yi/μi) − (yi − μi) ]          (terme égal à μi si yi = 0)
χ² = 2·(LL − LL0), ddl = p − 1                       LL0 : modèle constant μi = ȳ
     sans constante : ddl = p                         LL0 : tous les coefficients nuls, μi = 1
AICc = −2·LL + 2p + 2p(p + 1) / (n − p − 1)
```

Sans constante, le modèle de référence du test du rapport de vraisemblance est celui où tous les coefficients sont nuls (η = 0, soit μi = 1), le seul qui soit emboîté dans un modèle sans constante ; le test a alors p degrés de liberté.

**Régression binomiale négative.** Les comptages biologiques (parasites par hôte, colonies par boîte, cellules par champ) varient souvent plus que ne le permet une loi de Poisson : les sujets diffèrent par bien plus que les variables du modèle. Le modèle binomial négatif (forme dite NB2) garde log μi = xi'β et ajoute un paramètre de dispersion θ > 0 : plus θ est petit, plus la surdispersion est forte ; quand θ est très grand, on retrouve le modèle de Poisson. Les coefficients et θ maximisent ensemble la vraisemblance :

```
Var(Yi) = μi + μi²/θ = μi + α·μi²                    α = 1/θ
LL = Σ [ ln Γ(yi + θ) − ln Γ(θ) − ln(yi!) + yi·ln(μi/(μi + θ)) − θ·ln(1 + μi/θ) ]

départ : régression de Poisson, puis θ par maximum de vraisemblance
alternance : β par IRLS avec W = diag[θμ/(θ + μ)], puis θ par Newton-Raphson
fin : Newton-Raphson sur β et ln θ ensemble, jusqu'à une variation inférieure à 10⁻⁹

SE(β̂j) = √[ (X'WX)⁻¹ ]jj                            z, P, IC et rapports de taux : comme Poisson
SE(θ̂) = 1 / √(−∂²LL/∂θ²)
Deviance = 2·Σ [ yi·ln(yi/μi) − (yi + θ)·ln((yi + θ)/(μi + θ)) ]
χ² = 2·(LL − LL0), ddl = p − 1                       LL0 : modèle constant, avec son propre θ
AICc = −2·LL + 2K + 2K(K + 1) / (n − K − 1)          K = p + 1 (θ est estimé)
surdispersion : χ² = 2·(LL − LL_Poisson)             P = moitié de P(χ² à 1 ddl ≥ χ²)
```

Le P du test de surdispersion est divisé par deux parce que θ ne peut s'écarter du modèle de Poisson que dans un sens (α ne peut pas être négatif ; Self et Liang, 1987). Quand les comptages ne sont pas plus variables que des comptages de Poisson, la vraisemblance augmente sans fin avec θ : Variance s'arrête à θ = 10⁶ et le signale par une ligne « Warning ».

*Comparaison avec R.* `MASS::glm.nb` ajuste le même modèle, mais s'arrête dès que θ varie de moins de 10⁻⁴ : son erreur type de θ peut différer de celle de Variance à partir du quatrième chiffre. De plus, il ne raccourcit pas les pas trop grands ; avec quelques très grands comptages parmi des zéros, il peut osciller sans atteindre le maximum de vraisemblance. Le script de **Vérifier dans R** part de ses estimations et termine l'ajustement avec `nlminb`.

**Termes du modèle.** Une interaction est le produit de ses facteurs : pour deux variables continues, une colonne A·B ; avec une variable catégorielle, une colonne par colonne indicatrice (« Age:Sex[F] ») ; `Age*Sex*Dose` donne les produits des trois. Une puissance `Age^2` ajoute la colonne Age² (variables continues seulement ; `Age*Age` équivaut à `Age^2`). Un terme écrit deux fois ne compte qu'une fois. Respectez la hiérarchie des termes : un modèle qui contient `Age*Sex` doit en général contenir aussi `Age` et `Sex`, et un modèle qui contient `Age^2` aussi `Age`.

**Comparaison de modèles emboîtés.** Avec « Comparer au même modèle sans », Variance ajuste aussi le modèle privé des termes indiqués, sur les mêmes lignes, et compare les deux :

```
moindres carrés : F = [(SS_simple − SS_complet) / (ddl_simple − ddl_complet)] / (SS_complet / ddl_complet)
                  SS_simple − SS_complet = Σ(ŷ_complet − ŷ_simple)²
                  P selon la loi F à (ddl_simple − ddl_complet ; ddl_complet) ddl
Poisson :         χ² = déviance_simple − déviance_complet, à autant de ddl que de coefficients retirés
bin. négative :   χ² = 2·(LL_complet − LL_simple), chaque modèle avec son propre θ, mêmes ddl
probabilité que le modèle complet soit le meilleur = 1 / (1 + exp[(AICc_complet − AICc_simple) / 2])
```

Le test répond à « les termes retirés améliorent-ils l'ajustement plus que le hasard ne l'expliquerait ? » ; l'AICc, qui pénalise le nombre de paramètres, compare les deux modèles sans privilégier l'un comme hypothèse nulle (la probabilité est le poids d'Akaike). Retirer tous les termes compare au modèle réduit à la constante, ce qui redonne le test F global.

### Lire les résultats

**Moindres carrés.** Onglet « Parameter estimates », colonnes « Estimate », « Std. Error », « 95% CI », « |t| or |z| », « P value » et « VIF », une ligne par coefficient (« Intercept », nom de chaque variable continue, « Sex[F] » pour une indicatrice, « Age:Height » pour une interaction) :

- un coefficient de variable continue est la variation de la moyenne de Y quand cette variable augmente d'une unité, les autres restant constantes ; celui d'une indicatrice est l'écart entre ce niveau et le niveau de référence, à valeurs égales des autres variables ; « Intercept » est la valeur prédite quand toutes les variables continues valent 0 (aux niveaux de référence), souvent hors du domaine observé ;
- « |t| or |z| » est une valeur absolue : le sens de l'effet est donné par le signe de l'estimation ;
- « VIF » vaut 1 en l'absence de colinéarité ; un VIF supérieur à 5 ou 10 (seuils usuels) signale une forte colinéarité, qui gonfle l'erreur type du coefficient (d'un facteur √VIF).

Viennent ensuite, dans le même onglet, « Goodness of fit » : « Degrees of freedom » (n − p), « Multiple R », « R squared », « Adjusted R squared », « Sum of squares » (somme des carrés des résidus), « Sy.x », « RMSE » et « AICc » ; puis « Is the model better than a horizontal line? » : « F », « DFn », « DFd » et « P value » (un P petit indique qu'au moins un coefficient, constante exclue, est non nul) ; enfin « Number of observations ».

**Poisson.** Même onglet « Parameter estimates » (la colonne « |t| or |z| » contient |z|, la colonne « VIF » reste vide), puis « Goodness of fit » : « Deviance », « Log likelihood », « AICc » et « Likelihood ratio χ² vs intercept only » (« Likelihood ratio χ² vs all coefficients zero » sans constante ; statistique dans la première colonne, P dans la colonne « P value »). Une ligne « Warning » précède ces lignes si l'ajustement n'a pas convergé en 100 itérations. L'onglet « Rate ratios » (colonnes « Rate ratio » et « 95% CI », sans la constante) donne le facteur multiplicatif du comptage attendu quand la variable augmente d'une unité.

**Binomiale négative.** Mêmes onglets que pour Poisson. « Goodness of fit » commence par « Dispersion (θ) », « SE of θ » et « Overdispersion (α = 1/θ) », et se termine par « Overdispersion test vs Poisson (LR χ²) » : un P petit indique que les comptages varient plus que ne le permet une loi de Poisson ; la régression de Poisson donnerait alors des intervalles trop étroits et des P trop petits. Une ligne « Warning » signale soit que les comptages ne sont pas plus variables que des comptages de Poisson (utilisez la régression de Poisson), soit que l'ajustement n'a pas convergé, en général parce qu'un groupe ne contient que des zéros.

**Table de sortie « Actual vs predicted ».** X = « Predicted » (ŷ), jeux « Actual » (y) et « Residual » (y − ŷ) ; c'est elle que montre le graphe créé automatiquement.

- Onglet « Comparison of models » (onglet Compare rempli) : « Simpler model » (« without » suivi des termes retirés), « Test », puis « F », « DFn » et « DFd » (moindres carrés) ou « Chi-square » et « df » (Poisson et binomiale négative), « P value », « Preferred model (alpha = 0.05) » (le modèle complet si P < 0,05, sinon le modèle simple), « R squared (simpler model) » et « R squared (full model) » (moindres carrés), « AICc (simpler model) », « AICc (full model) » et « Probability the full model is better (%) ».

Le dernier onglet, « Résumé des résultats », énonce en phrases le test global (le modèle fait-il mieux qu'une droite horizontale ?, avec R² et R² ajusté ; pour des comptages, le modèle les prédit-il mieux que la constante seule ?, et, avec la régression binomiale négative, varient-ils plus que ne le permet une loi de Poisson ?), puis, pour chaque variable, son coefficient (son rapport de taux pour des comptages) avec son intervalle de confiance et sa valeur P, les autres variables restant constantes, et enfin la comparaison avec le modèle emboîté, si elle est demandée.

### Exemple travaillé

Données d'exemple « Étude clinique » (40 sujets). « Variable dépendante (Y) » : Weight ; « Variables indépendantes » : Age, Height et Sex. Le premier sujet est un homme : M est le niveau de référence et la colonne indicatrice s'appelle « Sex[F] ». Variance affiche :

```
            Estimate   Std. Error   95% CI                |t| or |z|   P value   VIF
Intercept   -23.82     20.12        -64.63 to 16.99       1.184        0.2442
Age         0.0414     0.04446      -0.04877 to 0.1316    0.9312       0.3580    1.046
Height      51.59      11.19        28.89 to 74.3         4.609        <0.0001   3.171
Sex[F]      -2.989     1.661        -6.358 to 0.3803      1.799        0.0804    3.148
Goodness of fit
Degrees of freedom                         36
Multiple R                                 0.8748
R squared                                  0.7652
Adjusted R squared                         0.7456
Sum of squares                             315.6
Sy.x                                       2.961
RMSE                                       2.809
AICc                                       94.38
Is the model better than a horizontal line?
F                                          39.11
DFn                                        3
DFd                                        36
P value                                    <0.0001
Number of observations                     40
```

Vérification à la main de quelques lignes (n = 40, p = 4) :

```
Sy.x = √(315,559 / 36) = 2,9607          RMSE = √(315,559 / 40) = 2,8087
R² ajusté = 1 − (1 − 0,76521) × 39/36 = 0,74565
F = (0,76521 / 3) / ((1 − 0,76521) / 36) = 39,11            DFn = 3, DFd = 36
t (Height) = 51,594 / 11,194 = 4,609      P = 4,9 × 10⁻⁵ (36 ddl)
IC 95 % (Height) = 51,594 ± 2,0281 × 11,194 = [28,89 ; 74,30]
AICc = 40 × ln(315,559 / 40) + 2 × 5 + 2 × 5 × 6 / 34 = 82,619 + 10 + 1,765 = 94,38
```

Interprétation : à âge et sexe égaux, le poids augmente de 51,6 kg par mètre de taille, soit 0,52 kg par cm (IC 95 % 0,29 à 0,74). À âge et taille égaux, les femmes pèsent 3,0 kg de moins que les hommes (IC 95 % −6,4 à +0,4 ; P = 0,08) : la différence n'est pas significative, mais un écart de plusieurs kilogrammes reste compatible avec les données. Aucun effet de l'âge n'est détecté (IC 95 % −0,05 à +0,13 kg par an). Le poids prédit d'une femme de 50 ans mesurant 1,65 m est −23,823 + 0,0414 × 50 + 51,594 × 1,65 − 2,989 = 60,39 kg.

Les VIF de Height et de Sex (environ 3,2) traduisent la corrélation entre taille et sexe (r = −0,83 entre Height et l'indicatrice Sex[F]). Sans Sex dans le modèle, le coefficient de Height devient 68,08 (erreur type 6,62 ; VIF 1,045) : l'erreur type de Height est 1,7 fois plus grande quand Sex est présent, et une partie de l'effet « taille » du modèle réduit était un effet « sexe ».

Avec « Inclure les interactions d’ordre deux », le modèle compte 7 coefficients (dont « Age:Height », « Age:Sex[F] » et « Height:Sex[F] ») : R² = 0,794, R² ajusté = 0,7566, mais AICc = 98,03, plus élevé que 94,38 (le modèle avec interactions n'est pas meilleur), et des VIF allant jusqu'à 2 140, parce que les produits sont formés sur des variables non centrées.

#### Comptages : Poisson ou binomiale négative ?

Données d'exemple « Tiques comptées sur des campagnols dans deux habitats (régression binomiale négative) » : 40 campagnols, avec le nombre de tiques trouvées sur chacun. « Variable dépendante (Y) » : Ticks ; « Variables indépendantes » : Habitat et Weight. En forêt, la moyenne est de 3,55 tiques par campagnol mais la variance de 12,3 : bien plus que ne le permet une loi de Poisson. Les deux régressions donnent :

```
                                        Poisson                  Negative binomial
Habitat[Forest]: rate ratio             2.577                    2.587
                 95% CI                 1.642 to 4.043           1.437 to 4.660
                 P value                <0.0001                  0.0015
Weight: rate ratio                      1.016                    1.010
Dispersion (θ)                                                   2.797
Deviance                                76.04                    39.98
Log likelihood                          -83.75                   -76.84
AICc                                    174.2                    162.8
Overdispersion test vs Poisson (LR χ²)                           13.81 (P = 0.0001)
```

Vérification à la main (n = 40, p = 3, K = 4) :

```
χ² de surdispersion = 2 × (−76,8433 + 83,7488) = 13,811    P = 0,000202 / 2 = 0,000101
AICc = 2 × 76,8433 + 2 × 4 + 2 × 4 × 5 / 35 = 162,83
```

La déviance de Poisson (76,0) vaut deux fois ses degrés de liberté (37), le test de surdispersion rejette le modèle de Poisson et l'AICc est plus petit de 11 unités avec la binomiale négative : c'est ce modèle qu'il faut rapporter. L'estimation change à peine, mais son intervalle est plus large et plus honnête : à poids égal, un campagnol de forêt porte 2,6 fois plus de tiques qu'un campagnol de prairie (IC 95 % 1,4 à 4,7).

### Rédiger les résultats

« Dans une régression linéaire multiple (moindres carrés ; n = 40), le poids était associé à la taille à âge et sexe égaux (+0,52 kg par cm ; IC 95 % 0,29 à 0,74 ; P < 0,0001), mais ni à l'âge (+0,04 kg par an ; IC 95 % −0,05 à 0,13 ; P = 0,36) ni significativement au sexe (femmes −3,0 kg ; IC 95 % −6,4 à 0,4 ; P = 0,08). Le modèle expliquait 77 % de la variance du poids (R² ajusté 0,75 ; F(3, 36) = 39,1 ; P < 0,0001). »

« Les nombres de tiques ont été analysés par une régression binomiale négative (lien log ; n = 40 campagnols), car ils étaient surdispersés (test du rapport de vraisemblance contre Poisson : χ² = 13,8 ; P = 0,0001 ; θ = 2,8). À poids égal, les campagnols de forêt portaient 2,6 fois plus de tiques que ceux de prairie (rapport de taux 2,59 ; IC 95 % 1,44 à 4,66 ; P = 0,0015). »

Donnez la liste complète des variables du modèle, le codage des variables catégorielles (niveau de référence) et le nombre d'observations utilisées.

### Pièges fréquents

- **Trop de variables pour l'effectif** : le modèle s'ajuste au bruit (surajustement), R² est gonflé et les coefficients instables.
- **Colinéarité** : des VIF élevés rendent les coefficients imprécis, voire de signe inattendu ; un coefficient décrit alors l'effet d'une variable « à valeur égale des autres », situation parfois irréaliste quand les variables évoluent ensemble.
- **Interactions sur des variables non centrées** : chaque effet principal devient l'effet de la variable quand l'autre vaut 0 (ici, l'effet de l'âge pour une taille de 0 m) et les VIF explosent. Centrez d'abord les variables (en soustrayant leur moyenne ou une valeur de référence).
- **Interpréter les coefficients comme des effets causaux** : l'ajustement ne porte que sur les variables mesurées et incluses ; n'ajustez pas sur une variable intermédiaire de la chaîne causale.
- **Catégories codées par des nombres** (1, 2, 3) : sans le type **Catégorielle**, elles sont traitées comme une variable continue.
- **« Variables indépendantes » laissé vide** : toutes les autres variables entrent dans le modèle, y compris des variables de résultat (Response, Event dans l'exemple).
- **Valeurs manquantes** : toute ligne incomplète est exclue ; vérifiez « Number of observations ». Deux modèles ne se comparent (R², AICc) que s'ils portent sur les mêmes lignes et la même variable Y.
- **R² augmente toujours** quand on ajoute une variable : comparez les modèles avec le R² ajusté ou l'AICc (le plus petit est préférable).
- **Modèle sans constante** : R² et F sont alors calculés par rapport à Y = 0, pas à ȳ. Pour Weight en fonction de Height seule, R² vaut 0,9968 sans constante contre 0,739 avec : ces valeurs ne sont pas comparables. Les VIF, eux, sont toujours calculés avec une constante dans les régressions auxiliaires.
- **Sélection pas à pas** des variables d'après leur P : Variance ne la propose pas, et les P obtenus après une sélection sont trop optimistes.
- **Poisson et surdispersion** : si la déviance est nettement supérieure à ses degrés de liberté n − p, la variance dépasse la moyenne, les erreurs types sont sous-estimées et les P trop petits. Choisissez « Binomiale négative (comptage surdispersé) » et lisez « Overdispersion test vs Poisson (LR χ²) ».
- **Pas de terme d'exposition** : Variance ne propose pas d'offset pour les comptages ; ils doivent correspondre à des durées, des surfaces ou des volumes d'observation égaux.
- **Un groupe qui ne contient que des zéros** n'a pas de rapport de taux fini, avec Poisson comme avec la binomiale négative : Variance affiche une ligne « Warning », et les estimations ne doivent pas être rapportées.

---

## Régression logistique simple

La régression logistique simple relie une variable binaire Y (1 = oui, 0 = non : décès, réponse au traitement, présence d'une maladie) à une variable continue X. Elle modélise la probabilité que Y vaille 1 par une courbe sigmoïde, π(X) = 1 / (1 + e^−(β0 + β1·X)) ; autrement dit, le logarithme de la cote (logit) varie linéairement avec X. Les coefficients sont estimés par maximum de vraisemblance. Variance donne β0 et β1 avec leur erreur type et leur intervalle de confiance, la valeur de X pour laquelle la probabilité vaut 50 %, l'odds ratio par unité de X, deux pseudo-R², la déviance, le test du rapport de vraisemblance, le P de Wald et l'aire sous la courbe ROC ; la courbe ajustée est tracée sur le graphe des données.

### Quand l'utiliser

- Y est binaire et le prédicteur est continu (dose, âge, concentration d'un marqueur).
- Réponse quantale à une dose (chaque animal répond ou non) : X = dose ou log de la dose, Y = 0 ou 1, un réplicat par animal.
- Plusieurs prédicteurs, ou un prédicteur catégoriel : régression logistique multiple. Comparaison de deux proportions : tables de contingence.
- Si vous disposez de proportions (k répondeurs sur n sujets) plutôt que de données individuelles, saisissez-les sous forme de n réplicats : k valeurs 1 et n − k valeurs 0.

### Hypothèses et vérifications

- **Indépendance** des observations (un sujet par valeur).
- **Logit linéaire en X** : la cote est multipliée par le même facteur à chaque unité de X. Une relation en U (risque élevé aux deux extrêmes) n'est pas décrite par ce modèle. Vérification : regroupez X en classes et comparez les proportions observées de Y = 1 à la courbe ajustée ; la régression logistique multiple fournit aussi le test de Hosmer-Lemeshow.
- **Assez d'événements** : on recommande souvent au moins 10 sujets de la catégorie la plus rare par coefficient estimé.
- **Pas de séparation complète** : si une valeur de X sépare parfaitement les 0 des 1, l'estimation du maximum de vraisemblance n'existe pas (coefficients infinis). Variance le signale par une ligne « Warning ».
- **Y codé exactement 0 ou 1.**

### Pas à pas dans Variance

1. Créez une table **XY** : le prédicteur en X, la réponse (0 ou 1) en Y. Plusieurs sujets ayant le même X peuvent être saisis en réplicats (chaque réplicat est un sujet) ou sur des lignes distinctes. Chaque jeu de données est analysé séparément. Pour suivre l'exemple, copiez les colonnes Age (en X) et Response (en Y) des données d'exemple « Étude clinique » dans une table XY.
2. Choisissez **Analyse › Courbes et régression › Régression logistique simple**.
3. Onglet **Options** :
  - « Afficher la courbe ROC et l’aire sous la courbe » (cochée) : ajoute l'aire sous la courbe ROC des probabilités prédites, avec son erreur type, son intervalle de confiance et le P du test « aire = 0,5 », et une table de sortie « ROC curve: <jeu> » (100 % − spécificité en X, sensibilité en Y) pour tracer la courbe ;
  - « Niveau de confiance (%) », « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**. La courbe logistique ajustée (probabilité que Y = 1 en fonction de X) est tracée sur le graphe de la table, de la plus petite à la plus grande valeur de X. Si Y contient une valeur autre que 0 ou 1, le jeu n'est pas ajusté : une ligne « Could not fit » en donne la raison (un message s'affiche si aucun jeu ne peut être ajusté).

### Calculs

```
π(x) = Prob(Y = 1 | X = x) = 1 / ( 1 + exp(−(β0 + β1·x)) )
logit π = ln[ π / (1 − π) ] = β0 + β1·x
LL(β) = Σ [ yi·ln πi + (1 − yi)·ln(1 − πi) ]              log-vraisemblance
```

**Estimation (IRLS).** Variance maximise LL par moindres carrés itérativement repondérés, équivalents ici à la méthode de Newton-Raphson :

```
départ    : β0 = ln[ ȳ / (1 − ȳ) ],  β1 = 0                  (ȳ = proportion de Y = 1)
itération : ηi = β0 + β1·xi    πi = 1 / (1 + e^−ηi)    wi = πi·(1 − πi)
            zi = ηi + (yi − πi) / wi
            β ← (X'WX)⁻¹ X'Wz                   X : colonne de 1 et colonne des xi
pas       : si un pas augmente la déviance −2·LL, il est divisé par 2 (jusqu'à 30 fois)
arrêt     : quand la déviance varie de moins de 10⁻¹⁰ en valeur relative et les coefficients
            de moins de 10⁻⁸ (100 itérations au plus)
```

Le calcul se fait sur X centré et réduit (écart quadratique moyen 1), puis les coefficients et
leurs erreurs types sont ramenés exactement à l'échelle de X : le résultat ne dépend pas d'un
décalage ou d'une échelle extrêmes des données. Une pente au niveau du bruit d'arrondi (moins
de 10⁻¹⁰ sur X centré réduit) vaut 0 : les probabilités prédites sont alors toutes égales et
« X where Y = 50% » n'est pas défini.

En cas de séparation complète ou quasi complète, le maximum de vraisemblance n'existe pas : les coefficients grandissent à chaque itération et des probabilités prédites deviennent numériquement égales à 0 ou à 1. Variance le détecte (probabilité prédite à moins de 10⁻¹⁰ de 0 ou de 1) et ajoute une ligne « Warning » en tête des résultats ; il le fait aussi quand la déviance n'a pas convergé en 100 itérations.

**Tests, intervalles et indices.**

```
SE(β̂j) = √[ (X'WX)⁻¹ ]jj                    (information de Fisher aux estimations finales)
Wald : z = β̂1 / SE(β̂1)      P = 2·[1 − Φ(|z|)]
IC   : β̂j ± z*·SE(β̂j)       z* = quantile (1 + C)/2 de la loi normale       (IC de Wald)
Odds ratio = exp(β̂1)         IC = [ exp(borne basse de β1) ; exp(borne haute de β1) ]
X where Y = 50% : −β̂0 / β̂1
LL0 = n·[ ȳ·ln ȳ + (1 − ȳ)·ln(1 − ȳ) ]          modèle sans X
Chi-square = 2·(LL − LL0)     1 ddl      P = Prob(χ²₁ ≥ Chi-square)
Deviance = −2·LL
Tjur's R² = moyenne des π̂i des sujets Y = 1 − moyenne des π̂i des sujets Y = 0
Cox-Snell's R² = 1 − exp[ 2·(LL0 − LL) / n ]
Area = proportion des paires (un sujet Y = 1, un sujet Y = 0) où π̂ est plus grande
       pour le sujet Y = 1 (ex aequo comptés ½)
```

L'odds ratio est le facteur par lequel la cote est multipliée quand X augmente d'une unité ; pour une augmentation de Δ unités, il vaut exp(Δ·β̂1), avec l'IC exp(Δ·bornes). Les intervalles sont des intervalles de Wald, pas des intervalles de vraisemblance profilée.

### Lire les résultats

Onglet « Main results », une colonne par jeu de données :

- « Fitted parameters » : « β0 (intercept) » (logit de la probabilité quand X = 0), « β1 (slope) » (variation du logit par unité de X), « X where Y = 50% » (X pour lequel la probabilité vaut 0,5, par exemple une dose efficace 50) et « Odds ratio (per unit X) ».
- « Std. Error » : « β0 » et « β1 ».
- « 95% CI » : « β0 », « β1 » et « Odds ratio ». Un IC de l'odds ratio qui exclut 1 correspond à un P de Wald inférieur au seuil.
- « Goodness of fit » : « Tjur's R squared », « Cox-Snell's R squared » et « Deviance ». Les pseudo-R² ne sont pas des parts de variance expliquée : celui de Tjur est l'écart entre les probabilités prédites moyennes des deux groupes (de 0 à 1) ; celui de Cox-Snell ne peut pas atteindre 1. La déviance ne s'interprète qu'en comparant des modèles ajustés aux mêmes données.
- « Likelihood ratio test » : « Chi-square » et « P value » (test de β1 = 0 par comparaison avec le modèle sans X), puis « Wald P value (β1) ».
- « Area under the ROC curve » : « Area » (0,5 = pas de discrimination, 1 = discrimination parfaite), « Std. Error », « 95% CI » et « P value » (test de l'hypothèse « aire = 0,5 »), calculés comme pour la régression logistique multiple (voir plus bas).
- « Data » : « Number of observations ».
- En tête du tableau, si besoin : « Warning » (pas de convergence, ou séparation) et « Could not fit » (jeu qui n'a pas pu être ajusté, avec la raison).

### Exemple travaillé

Age (X, années) et Response (Y) des 40 sujets des données d'exemple « Étude clinique », dont 12 répondeurs. Variance affiche :

```
Fitted parameters
β0 (intercept)               -8.753
β1 (slope)                   0.1468
X where Y = 50%              59.63
Odds ratio (per unit X)      1.158
Std. Error
β0                           3.014
β1                           0.05295
95% CI
β0                           -14.66 to -2.846
β1                           0.04301 to 0.2506
Odds ratio                   1.044 to 1.285
Goodness of fit
Tjur's R squared             0.2853
Cox-Snell's R squared        0.2652
Deviance                     36.54
Likelihood ratio test
Chi-square                   12.33
P value                      0.0004
Wald P value (β1)            0.0056
Area under the ROC curve
Area                         0.8318
Std. Error                   0.07861
95% CI                       0.6778 to 0.9859
P value                      <0.0001
Data
Number of observations       40
```

Vérification à la main :

```
ȳ = 12/40 = 0,3
LL0 = 40 × [0,3 × ln 0,3 + 0,7 × ln 0,7] = −24,4346
LL  = −18,2717 au maximum               Deviance = 36,543
Chi-square = 2 × (−18,2717 + 24,4346) = 12,326      P = 0,00045 (1 ddl)
z (Wald) = 0,14679 / 0,052952 = 2,772                P = 0,0056
Odds ratio = e^0,14679 = 1,1581      IC 95 % = e^(0,14679 ± 1,96 × 0,052952) = [1,0439 ; 1,2848]
X where Y = 50% : 8,7526 / 0,14679 = 59,63 ans
Cox-Snell = 1 − exp(2 × (−24,4346 + 18,2717) / 40) = 0,2652
```

Interprétation : chaque année d'âge multiplie la cote de réponse par 1,158 (+16 %), soit par e^(10 × 0,14679) = 4,34 par décennie (IC 95 % 1,54 à 12,25). La probabilité de réponse prédite vaut 0,196 à 50 ans, 0,5 à 59,6 ans et 0,821 à 70 ans. Le P du rapport de vraisemblance (0,0004) et celui de Wald (0,0056) diffèrent sensiblement avec 40 sujets : le test du rapport de vraisemblance est en général préféré. Le même modèle lancé avec **Régression logistique multiple** (Age seul) donne les mêmes coefficients, et en plus McFadden 0,2522, Nagelkerke 0,376, Hosmer-Lemeshow 11,28 (P = 0,1863) et un tableau de classification (77,5 % de sujets bien classés).

### Rédiger les résultats

« La probabilité de réponse augmentait avec l'âge (régression logistique, n = 40, 12 répondeurs) : odds ratio 1,16 par année (IC 95 % de Wald 1,04 à 1,28), soit 4,3 par décennie (IC 95 % 1,5 à 12,3) ; test du rapport de vraisemblance χ²(1) = 12,3, P = 0,0004. La probabilité estimée de réponse atteignait 50 % à 59,6 ans ; aire sous la courbe ROC 0,83. »

### Pièges fréquents

- **Odds ratio par unité** : sa valeur dépend de l'unité de X (par année ou par décennie) ; exprimez-le pour un écart qui a un sens.
- **Odds ratio ≠ risque relatif** : quand l'événement est fréquent (ici 30 %), l'odds ratio exagère le rapport des probabilités.
- **Wald pour de petits échantillons** : l'IC et le P de Wald sont approximatifs quand n est petit ou que le coefficient est grand ; préférez le test du rapport de vraisemblance.
- **Séparation complète ou quasi complète** : coefficients et erreurs types énormes, IC immenses ; l'estimation n'existe pas et Variance n'affiche pas d'avertissement. Décrivez plutôt les données (aucun répondeur sous tel seuil).
- **Aire sous la courbe ROC optimiste** : elle est calculée sur les données qui ont servi à ajuster le modèle.
- **Extrapoler** la courbe hors des X observés.

---

## Régression logistique multiple

La régression logistique multiple étend la régression logistique simple à plusieurs variables explicatives, continues ou catégorielles : logit π = β0 + β1·X1 + … + βk·Xk, où π est la probabilité que l'issue binaire vaille 1. Chaque odds ratio est ajusté sur les autres variables du modèle. Variance donne les coefficients avec leur erreur type, leur IC et leur test de Wald, les odds ratios et leurs IC, quatre pseudo-R², le test du rapport de vraisemblance du modèle, le test de Hosmer-Lemeshow, l'AICc, l'aire sous la courbe ROC, un tableau de classification pour un seuil choisi, ainsi que la courbe ROC et un forest plot des odds ratios.

### Quand l'utiliser

- L'issue est binaire et vous voulez l'effet de plusieurs facteurs, chacun ajusté sur les autres (prise en compte de facteurs de confusion), ou un score de prédiction.
- Études cas-témoins : l'odds ratio y est la mesure d'association naturelle (la constante n'y a en revanche pas de sens, puisque la proportion de cas est fixée par le plan d'étude).
- Vous voulez tester une interaction entre deux facteurs (option « Inclure les interactions d’ordre deux »).
- Un seul prédicteur continu : la régression logistique simple donne les mêmes coefficients. Délai jusqu'à un événement, avec censure : modèle de Cox.

### Hypothèses et vérifications

- **Indépendance** des observations (un sujet par ligne).
- **Logit linéaire** pour chaque variable continue, et effets additifs sur l'échelle du logit (sauf interactions).
- **Assez d'événements** : on recommande souvent au moins 10 événements (de la catégorie la plus rare) par coefficient estimé ; en dessous, les coefficients sont instables et souvent exagérés.
- **Colinéarité limitée** : cette analyse n'affiche pas de VIF. Le VIF ne dépend que des variables explicatives : lancez une régression linéaire multiple avec les mêmes « Variables indépendantes » (n'importe quelle variable Y continue) pour l'obtenir.
- **Pas de séparation** : aucune combinaison des variables ne doit prédire parfaitement l'issue (Variance le signale par une ligne « Warning »).
- **Calibration** (test de Hosmer-Lemeshow) et **discrimination** (aire sous la courbe ROC) renseignent sur la qualité du modèle.

### Pas à pas dans Variance

1. Créez une table **Variables multiples**, une ligne par sujet. L'issue peut être une colonne numérique codée 0/1, ou une variable catégorielle à exactement deux niveaux : le second niveau (dans l'ordre d'apparition) est alors codé 1 ; par exemple, si « No » apparaît avant « Yes », « Yes » vaut 1. Les variables explicatives catégorielles sont codées par des indicatrices, comme en régression linéaire multiple (niveau de référence : le premier rencontré). Pour suivre l'exemple : données d'exemple « Étude clinique ».
2. Choisissez **Analyse › Courbes et régression › Régression logistique multiple**.
3. Onglet **Modèle** :
  - « Variable de réponse (0/1) » : l'issue ;
  - « Variables indépendantes » : les variables explicatives ; si aucune n'est cochée, Variance prend toutes les autres variables cochées dans l'onglet « Jeux de données », sauf celles de type Étiquette ;
  - « Inclure les interactions d’ordre deux » (décochée) ;
  - « Termes du modèle » (vide par défaut) : les termes du modèle, un par ligne ou séparés par des virgules : une variable (`Age`), une interaction (`Age*Sex`, `Age*Sex*Dose`) ou une puissance (`Age^2`, `Age^3`) ; les noms s'écrivent comme dans la table, sans tenir compte des majuscules, une espace pouvant s'écrire `_`. Vide : les variables cochées ci-dessus (et leurs interactions deux à deux si la case est cochée) ; avec des termes, ces cases sont ignorées .
4. Onglet **Comparer** : « Comparer au même modèle sans » (vide par défaut) : les termes à retirer pour obtenir un modèle plus simple, emboîté dans le premier, séparés par des virgules (par exemple `Age*Sex, Age^2`). Les deux modèles sont ajustés sur les mêmes lignes et comparés (voir Calculs).
5. Onglet **Options** : « Seuil de classification » (0,5 par défaut, entre 0 et 1), « Niveau de confiance (%) », « Chiffres significatifs » et « Format des valeurs p ».
6. Onglet **Jeux de données**, puis **OK**. Une constante est toujours incluse ; seules les lignes complètes sont utilisées. Un graphe de la courbe ROC est créé. Messages d'erreur possibles : « the outcome must have exactly two values », « logistic regression needs Y coded as 0 or 1 », « design matrix is singular (collinear predictors?) ».

### Calculs

**Estimation.** Le modèle est logit πi = xi'β, où xi est la ligne de la matrice du modèle (constante, variables continues, indicatrices, produits d'interaction). L'estimation suit exactement l'algorithme IRLS de la régression logistique simple (même départ, même division du pas, même critère d'arrêt, même détection de la séparation), avec p coefficients. Erreurs types, tests de Wald (z, P = 2·[1 − Φ(|z|)]), IC de Wald et odds ratios (exp(β̂j), IC = exponentielle des bornes) se calculent comme en régression logistique simple, pour chaque coefficient.

**Qualité globale.**

```
LL0 = n·[ ȳ·ln ȳ + (1 − ȳ)·ln(1 − ȳ) ]                modèle constant
G² = 2·(LL − LL0)      ddl = p − 1      P = Prob(χ²(p − 1) ≥ G²)
Tjur        = moyenne des π̂i (Y = 1) − moyenne des π̂i (Y = 0)
McFadden    = 1 − LL / LL0
Cox-Snell   = 1 − exp[ 2·(LL0 − LL) / n ]
Nagelkerke  = Cox-Snell / [ 1 − exp(2·LL0 / n) ]       (Cox-Snell ramené à un maximum de 1)
AICc        = −2·LL + 2p + 2p(p + 1) / (n − p − 1)
```

**Test de Hosmer-Lemeshow.** Les sujets sont triés par probabilité prédite croissante puis répartis en G = 10 groupes d'effectifs égaux à une unité près (le groupe g contient les sujets de rang ⌊(g − 1)·n/10⌋ + 1 à ⌊g·n/10⌋) :

```
Og = nombre de Y = 1 du groupe g     Eg = somme des π̂i du groupe     ng = effectif du groupe
H  = Σg (Og − Eg)² / [ Eg·(1 − Eg/ng) ]      ddl = G − 2 (8 avec 10 groupes)      P = Prob(χ² ≥ H)
```

Le test exige au moins 20 sujets (sinon la ligne n'apparaît pas). Quand les probabilités prédites ont moins de 10 valeurs distinctes (variables explicatives toutes catégorielles, par exemple), chaque valeur distincte forme un groupe, si bien que des sujets ex aequo ne sont jamais séparés ; il faut alors au moins 3 valeurs distinctes (G ≥ 3), sinon la ligne n'apparaît pas. Avec 10 valeurs distinctes ou plus, des sujets de même probabilité prédite peuvent tomber dans deux groupes voisins.

**Courbe ROC et aire.** Les seuils sont placés au milieu de deux probabilités prédites distinctes successives (plus un seuil sous la plus petite et un au-dessus de la plus grande). Pour chaque seuil, la sensibilité est la proportion des sujets Y = 1 dont π̂ dépasse le seuil, la spécificité la proportion des sujets Y = 0 dont π̂ ne le dépasse pas. L'aire A est la statistique de Mann-Whitney (proportion des paires concordantes, ex aequo comptés ½) ; son erreur type est celle de Hanley et McNeil :

```
n1 = nombre de Y = 1      n0 = nombre de Y = 0
Q1 = A / (2 − A)          Q2 = 2A² / (1 + A)
SE² = [ A(1 − A) + (n1 − 1)(Q1 − A²) + (n0 − 1)(Q2 − A²) ] / (n1·n0)
IC : intervalle de type score, comme pour la courbe ROC : les aires θ telles que
     |A − θ| = z · SE(θ), SE(θ) étant la formule ci-dessus évaluée en θ
P :  z = (A − 0,5) / SE0      P = 2·[1 − Φ(|z|)]
     SE0² = [ (N + 1) − Σ(t³ − t) / (N(N − 1)) ] / (12 · n1 · n0),  N = n1 + n0
     (variance de l'aire sous l'hypothèse A = 0,5 : le test de Mann-Whitney)
```

**Classification.** Un sujet est classé « 1 » si π̂i ≥ « Seuil de classification ».

Des probabilités prédites qui diffèrent de moins de 10⁻¹² sont égales : elles sont ex aequo pour l'aire, et une probabilité égale au seuil l'atteint. Les équations de l'ajustement donnent exactement la même probabilité à certains sujets, par exemple 0,5 à un groupe dont la moitié a l'événement, que l'arrondi des calculs séparerait sinon.

**Termes et comparaison de modèles.** Les termes s'écrivent comme pour la régression linéaire multiple. La comparaison avec le modèle privé des termes indiqués utilise le test du rapport de vraisemblance : χ² = déviance_simple − déviance_complet (c'est aussi G²_complet − G²_simple), à autant de ddl que de coefficients retirés, et les AICc des deux modèles (probabilité du meilleur modèle par les poids d'Akaike).

### Lire les résultats

- Onglet « Parameter estimates » : colonnes « β », « Std. Error », « 95% CI », « |z| » et « P value », une ligne par coefficient (« Intercept », nom des variables, « Sex[F] » pour une indicatrice, « A:B » pour une interaction). Chaque β est la variation du logit pour une unité de la variable, les autres restant constantes.
- Onglet « Odds ratios » : « Odds ratio » et « 95% CI ». La ligne « Intercept » donne exp(β0), la cote quand toutes les variables continues valent 0 aux niveaux de référence, rarement interprétable. Un odds ratio d'indicatrice compare ce niveau au niveau de référence ; son inverse (1/OR, avec l'IC inversé) compare la référence à ce niveau.
- Une ligne « Warning » termine l'onglet « Parameter estimates » si l'ajustement n'a pas convergé ou en cas de séparation : les estimations ne sont alors pas fiables.
- Onglet « Goodness of fit » (colonnes « Value » et « P value ») : « Tjur's R squared », « McFadden's R squared », « Cox-Snell's R squared », « Nagelkerke's R squared », « Log likelihood ratio (G squared) » et son P (le modèle fait-il mieux que la seule constante ?), « Hosmer-Lemeshow statistic » et son P (un P petit signale un défaut de calibration ; un P grand ne prouve pas l'adéquation, surtout avec peu de sujets), « AICc » (pour comparer des modèles ajustés aux mêmes sujets : le plus petit est préférable) et « Area under the ROC curve » avec le P du test de l'hypothèse « aire = 0,5 ».
- Onglet « Classification » : colonnes « Predicted 0 », « Predicted 1 » et « % correct » ; lignes « Observed 0 » (le pourcentage est la spécificité au seuil choisi), « Observed 1 » (la sensibilité) et « Total » (le pourcentage de sujets bien classés).
- Tables de sortie : « ROC curve » (X = « 100% - Specificity% », Y = « Sensitivity% »), tracée automatiquement, et « Forest plot (odds ratios) » (colonnes « Odds ratio », « Lower limit » et « Upper limit », sans la constante), qui se trace avec **Tracer ces résultats** en forest plot sur un axe logarithmique.

- Onglet « Comparison of models » (onglet Compare rempli) : « Simpler model » (« without » suivi des termes retirés), « Test », puis « Chi-square » et « df », « P value », « Preferred model (alpha = 0.05) » (le modèle complet si P < 0,05, sinon le modèle simple), « AICc (simpler model) », « AICc (full model) » et « Probability the full model is better (%) ».

Le dernier onglet, « Résumé des résultats », énonce en phrases le test du rapport de vraisemblance du modèle (prédit-il mieux que la seule constante ?), l'aire sous la courbe ROC des probabilités prédites, puis le rapport de cotes de chaque variable avec son intervalle de confiance et sa valeur P, et la comparaison avec le modèle emboîté, si elle est demandée.

### Exemple travaillé

Données d'exemple « Étude clinique » : « Variable de réponse (0/1) » = Response (12 répondeurs sur 40), « Variables indépendantes » = Age et Sex (référence : M). Variance affiche :

```
Parameter estimates
            β          Std. Error   95% CI                |z|      P value
Intercept   -16.95     6.448        -29.59 to -4.309      2.628    0.0086
Age         0.3391     0.1289       0.0864 to 0.5917      2.63     0.0085
Sex[F]      -4.968     1.914        -8.719 to -1.216      2.596    0.0094

Odds ratios
            Odds ratio   95% CI
Intercept   4.362e-8     1.416e-13 to 0.01344
Age         1.404        1.09 to 1.807
Sex[F]      0.006959     0.0001634 to 0.2963

Goodness of fit                       Value     P value
Tjur's R squared                      0.5972
McFadden's R squared                  0.5486
Cox-Snell's R squared                 0.4884
Nagelkerke's R squared                0.6925
Log likelihood ratio (G squared)      26.81     <0.0001
Hosmer-Lemeshow statistic             6.043     0.6425
AICc                                  28.73
Area under the ROC curve              0.9345    <0.0001

Classification   Predicted 0   Predicted 1   % correct
Observed 0       27            1             96.43
Observed 1       2             10            83.33
Total            29            11            92.5
```

Vérification à la main (LL = −11,0294 au maximum, LL0 = −24,4346, n = 40, p = 3) :

```
G²         = 2 × (−11,0294 + 24,4346) = 26,810      2 ddl      P = 1,5 × 10⁻⁶
McFadden   = 1 − (−11,0294) / (−24,4346) = 0,5486
Cox-Snell  = 1 − exp(2 × (−24,4346 + 11,0294) / 40) = 1 − exp(−0,67026) = 0,4884
Nagelkerke = 0,4884 / (1 − exp(2 × (−24,4346) / 40)) = 0,4884 / 0,7053 = 0,6925
AICc       = 22,0588 + 2 × 3 + 2 × 3 × 4 / 36 = 28,725
OR (Age)   = e^0,33907 = 1,404      IC 95 % = e^(0,33907 ± 1,96 × 0,12891) = [1,090 ; 1,807]
Aire       = 0,9345      SE (Hanley-McNeil) = 0,0518      IC 95 % (score) = 0,759 à 0,985
SE0        = √(41 / (12 × 12 × 28)) = 0,1008      z = (0,9345 − 0,5) / 0,1008 = 4,31      P < 0,0001
Classification : (27 + 10) / 40 = 92,5 % de sujets bien classés au seuil 0,5
```

Interprétation : à sexe égal, chaque année d'âge multiplie la cote de réponse par 1,40 (IC 95 % 1,09 à 1,81). À âge égal, la cote des femmes vaut 0,7 % de celle des hommes (OR 0,0070) ; dit autrement, celle des hommes est 144 fois plus élevée (1/0,006959 = 143,7 ; IC 95 % 3,4 à 6 118). L'énormité de cet intervalle traduit la fragilité de l'estimation : 12 événements pour 2 variables, soit 6 événements par coefficient. Le sexe peut aussi refléter une variable absente du modèle : dans ces données, les femmes sont plus légères (60,3 contre 69,4 kg en moyenne) et le poids est corrélé à la réponse (r = 0,39).

Les P de Wald (0,0085 et 0,0094) sont bien plus grands que ceux des tests du rapport de vraisemblance obtenus en comparant des modèles emboîtés : G² vaut 26,81 avec Age et Sex, 12,33 avec Age seul et 4,435 avec Sex seul, d'où χ² = 26,81 − 12,33 = 14,48 pour Sex (1 ddl, P = 0,00014) et χ² = 26,81 − 4,435 = 22,38 pour Age (1 ddl, P = 2,2 × 10⁻⁶). Le test de Hosmer-Lemeshow ne détecte pas de défaut de calibration, mais avec 40 sujets il est peu puissant.

### Rédiger les résultats

« Dans une régression logistique multiple (n = 40, 12 répondeurs), la réponse était associée à l'âge (OR 1,40 par année ; IC 95 % 1,09 à 1,81) et au sexe (OR femmes/hommes 0,007 ; IC 95 % 0,0002 à 0,30), chacun ajusté sur l'autre (tests du rapport de vraisemblance : P < 0,0001 pour l'âge, P = 0,00014 pour le sexe). Le modèle était globalement significatif (G² = 26,8, 2 ddl, P < 0,0001), sans défaut de calibration détecté (Hosmer-Lemeshow H = 6,04, 8 ddl, P = 0,64) ; aire sous la courbe ROC 0,93, non validée sur un échantillon indépendant. »

Donnez toujours le nombre d'événements, la liste des variables du modèle et le niveau de référence des variables catégorielles.

### Pièges fréquents

- **Trop peu d'événements par variable** : avec moins d'une dizaine d'événements par coefficient, les odds ratios sont instables et souvent exagérés, comme dans l'exemple.
- **Tests de Wald pour des effets forts** : quand un coefficient est grand, son erreur type croît plus vite que lui et le test de Wald perd de la puissance. Variance ne donne le rapport de vraisemblance que pour le modèle entier ; pour une variable, ajustez le modèle avec et sans elle et faites la différence des G² (même jeu de sujets), à comparer à une loi du χ² dont le ddl est le nombre de coefficients retirés.
- **Séparation** : une variable, ou un niveau d'une variable catégorielle, qui prédit parfaitement l'issue donne des coefficients et des IC démesurés ; Variance n'affiche pas d'avertissement.
- **Hosmer-Lemeshow** : peu puissant avec peu de sujets ; avec peu de valeurs distinctes de π̂ (variables explicatives toutes catégorielles), les groupes sont formés par valeur distincte, le test a peu de degrés de liberté et renseigne peu ; avec moins de 3 valeurs distinctes, il n'est pas calculé.
- **Tableau de classification** : il dépend du seuil choisi et de la proportion d'événements ; calculé sur les données d'ajustement, il est optimiste, comme l'aire sous la courbe ROC.
- **Odds ratio ≠ risque relatif** quand l'événement est fréquent.
- **Interactions sans centrage** : comme en régression linéaire multiple, les effets principaux deviennent des effets à la valeur 0 de l'autre variable.

---

## Références

Ouvrages :

- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Motulsky H, Christopoulos A. *Fitting Models to Biological Data Using Linear and Nonlinear Regression*. Oxford University Press, 2004.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.
- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Sokal RR, Rohlf FJ. *Biometry*, 4e éd. W. H. Freeman, 2012.
- Draper NR, Smith H. *Applied Regression Analysis*, 3e éd. Wiley, 1998.
- Deming WE. *Statistical Adjustment of Data*. Wiley, 1943.
- McCullagh P, Nelder JA. *Generalized Linear Models*, 2e éd. Chapman & Hall, 1989.
- Venables WN, Ripley BD. *Modern Applied Statistics with S*, 4e éd. Springer, 2002.
- Cox DR, Snell EJ. *Analysis of Binary Data*, 2e éd. Chapman & Hall, 1989.
- Agresti A. *Categorical Data Analysis*, 3e éd. Wiley, 2013.
- Hosmer DW, Lemeshow S, Sturdivant RX. *Applied Logistic Regression*, 3e éd. Wiley, 2013.

Articles :

- Spearman C. The proof and measurement of association between two things. *American Journal of Psychology* 1904;15:72-101.
- Fisher RA. On the "probable error" of a coefficient of correlation deduced from a small sample. *Metron* 1921;1:3-32.
- Wald A, Wolfowitz J. On a test whether two samples are from the same population. *Annals of Mathematical Statistics* 1940;11:147-162.
- Cornbleet PJ, Gochman N. Incorrect least-squares regression coefficients in method-comparison analysis. *Clinical Chemistry* 1979;25:432-438.
- Linnet K. Evaluation of regression procedures for methods comparison studies. *Clinical Chemistry* 1993;39:424-432.
- Bland JM, Altman DG. Statistical methods for assessing agreement between two methods of clinical measurement. *Lancet* 1986;1:307-310.
- Nelder JA, Wedderburn RWM. Generalized linear models. *Journal of the Royal Statistical Society A* 1972;135:370-384.
- Lawless JF. Negative binomial and mixed Poisson regression. *Canadian Journal of Statistics* 1987;15:209-225.
- Self SG, Liang KY. Asymptotic properties of maximum likelihood estimators and likelihood ratio tests under nonstandard conditions. *Journal of the American Statistical Association* 1987;82:605-610.
- Hurvich CM, Tsai CL. Regression and time series model selection in small samples. *Biometrika* 1989;76:297-307.
- Hauck WW, Donner A. Wald's test as applied to hypotheses in logit analysis. *Journal of the American Statistical Association* 1977;72:851-853.
- Hosmer DW, Lemeshow S. Goodness of fit tests for the multiple logistic regression model. *Communications in Statistics – Theory and Methods* 1980;9:1043-1069.
- McFadden D. Conditional logit analysis of qualitative choice behavior. In : Zarembka P (dir.). *Frontiers in Econometrics*. Academic Press, 1974:105-142.
- Nagelkerke NJD. A note on a general definition of the coefficient of determination. *Biometrika* 1991;78:691-692.
- Tjur T. Coefficients of determination in logistic regression models: a new proposal, the coefficient of discrimination. *The American Statistician* 2009;63:366-372.
- Hanley JA, McNeil BJ. The meaning and use of the area under a receiver operating characteristic (ROC) curve. *Radiology* 1982;143:29-36.
- Peduzzi P, Concato J, Kemper E, Holford TR, Feinstein AR. A simulation study of the number of events per variable in logistic regression analysis. *Journal of Clinical Epidemiology* 1996;49:1373-1379.

