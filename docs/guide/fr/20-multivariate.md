# Analyses multivariées

Les analyses de ce chapitre portent sur plusieurs variables mesurées chez les mêmes individus, sans variable réponse privilégiée. **Analyse en composantes principales (ACP)** résume des variables corrélées par quelques composantes non corrélées ; **Classification hiérarchique** et **Classification par k-moyennes** cherchent des groupes d'individus (ou de variables) qui se ressemblent. Toutes trois utilisent une table **Variables multiples** (chapitre 03) ; l'ACP se trouve dans **Analyse › Décrire et explorer**, les deux classifications dans **Analyse › Classification**. Ce sont des méthodes descriptives : elles ne donnent pas de valeur P (sauf la régression sur composantes principales) et ne prouvent ni l'existence de « facteurs » ni celle de groupes. Les notions générales (variance, écart-type, percentiles) sont exposées au chapitre 10 ; la corrélation et la régression multiple, au chapitre 16.

Les exemples utilisent les données d'exemple « Étude clinique (variables continues, catégorielles et issue) » (fenêtre Démarrer, table Variables multiples, « Exemple ») : 40 sujets décrits par Age (ans), Weight (kg), Height (m), Sex (M ou F), Response (0 ou 1), Time (durée de suivi) et Event (0 ou 1).

---

## Préparer les données

Les trois analyses choisissent de la même façon les variables et les lignes :

- **Variables** : cochez-les dans « Variables (vide = toutes les continues) » (onglet **Données**). Si aucune case n'est cochée, Variance prend toutes les variables cochées dans l'onglet **Jeux de données**, sauf les variables qualitatives (type Catégorielle, ou Auto avec du texte). Une variable codée 0/1, comme Response ou Event, est numérique : elle est alors incluse. Les deux classifications écartent aussi les variables de type Étiquette ; l'ACP ne le fait pas (voir ses pièges).
- **Lignes** : seules les lignes complètes pour toutes les variables retenues sont analysées ; une valeur manquante écarte la ligne entière, sans imputation.
- **Noms des lignes** (classifications) : la première variable de type Label, à défaut le libellé de ligne, sinon « Row 1 », « Row 2 »… Les données d'exemple n'ont pas de variable Label : les lignes s'appellent « Row 1 », « Row 2 »… Pour afficher des identifiants, ajoutez une colonne de type Label (chapitre 03).

**Mise à l'échelle.** La variance (ACP) et la distance euclidienne (classifications) additionnent les contributions des variables dans leurs unités : une variable de grande variance écrase les autres. Dans l'exemple, la variance de Height vaut 0,0057 m², celle d'Age 119 ans² ; exprimer la taille en centimètres multiplierait sa variance par 10 000 et changerait le résultat. **Réduire** chaque variable (z = (x − moyenne) / écart-type, écart-type calculé avec n − 1) lui donne une variance de 1 et rend l'analyse indépendante des unités : c'est le choix par défaut des trois analyses, et le seul raisonnable quand les unités diffèrent. Il a un prix : une variable de bruit pèse alors autant qu'une variable informative, d'où l'importance de ne retenir que des variables pertinentes. Centrer seulement, ou ne rien faire, ne se justifie que pour des variables de même unité dont les différences de variance ont un sens.

---

## Analyse en composantes principales (ACP)

L'analyse en composantes principales (ACP) remplace p variables corrélées par p nouvelles variables, les **composantes principales**, combinaisons linéaires des variables de départ, non corrélées entre elles et classées par variance décroissante. Quand les variables sont fortement liées, les deux ou trois premières résument l'essentiel de leur variation : chaque individu se place sur un plan par ses deux premières coordonnées (ses **scores**), et le graphe des **chargements** (loadings) montre quelles variables varient ensemble. L'ACP décrit une structure de corrélations ; elle ne teste rien (Jolliffe, 2002 ; Jolliffe et Cadima, 2016).

### Quand l'utiliser

- Plusieurs variables quantitatives corrélées, mesurées chez les mêmes individus (mensurations, dosages, scores cliniques), que l'on veut résumer ou visualiser : quelles variables vont ensemble, quels individus se ressemblent, lesquels sont atypiques.
- Pour remplacer des prédicteurs très corrélés par quelques composantes avant une régression (« Variable dépendante (PCR) »), avec les précautions décrites plus loin.
- Pas pour des variables qualitatives (l'analyse des correspondances n'est pas proposée), ni pour comparer des groupes (chapitre 14).
- Pas comme une analyse factorielle : Variance ne propose ni modèle à facteurs latents ni rotation des axes (varimax).

### Hypothèses et vérifications

L'ACP n'exige aucune loi de distribution, mais son résultat n'a de sens que si :

- **les relations sont linéaires** : l'ACP résume des corrélations de Pearson (ou des covariances) ; regardez les nuages de points (graphe **Graphe à bulles** de la table) et la matrice de corrélation (**Corrélation**, chapitre 16) ;
- **aucune valeur aberrante ne domine** : un individu extrême peut créer à lui seul une composante ; vérifiez les points isolés du graphe des scores ;
- **les variables sont réduites** dès que leurs unités diffèrent (option par défaut) ;
- **les variables sont corrélées** : sinon, toutes les valeurs propres restent proches de 1 et l'ACP ne résume rien ;
- **l'effectif est suffisant** : avec peu d'individus, valeurs et vecteurs propres varient beaucoup d'un échantillon à l'autre, et deux composantes de valeurs propres voisines peuvent pivoter ou s'échanger. Variance exige 3 lignes complètes et 2 variables ; visez beaucoup plus d'individus que de variables.

### Pas à pas dans Variance

1. Créez une table **Variables multiples** (une ligne par individu, une colonne par variable) ou ouvrez les données d'exemple.
2. Choisissez **Analyse › Décrire et explorer › Analyse en composantes principales (ACP)**.
3. Onglet **Données** :
  - « Variables (vide = toutes les continues) » : les variables de l'ACP (voir « Préparer les données ») ;
  - « Variable dépendante (PCR) » : facultatif, le titre d'une variable tapé au clavier (majuscules indifférentes). Cette variable est exclue de l'ACP, puis régressée sur les composantes retenues ; les lignes où elle manque sont aussi retirées de l'ACP ;
  - « Méthode » : « Standardiser : centrer et réduire (matrice de corrélation) » (par défaut) ou « Centrer seulement (matrice de covariance) ».
4. Onglet **Composantes** :
  - « Sélection des composantes principales » : « Analyse parallèle (Monte-Carlo) » (par défaut), « Règle de Kaiser (valeurs propres supérieures à 1) », « Valeurs propres supérieures à », « Nombre fixe de composantes » ou « Composantes expliquant au moins ce % de la variance » ;
  - « Valeur (seuil, nombre ou %) » (1 par défaut) : selon la règle, le seuil, le nombre de composantes (partie entière : 2,7 donne 2) ou le pourcentage (80 pour 80 %) ;
  - « Analyse parallèle : simulations » (200 par défaut, de 10 à 10 000), « Analyse parallèle : centile » (95 par défaut, de 50 à 99,9) et « Graine aléatoire » (1 par défaut) ne servent qu'à l'analyse parallèle.
5. Onglet **Options** : « Chiffres significatifs » et « Format des valeurs p » (utile seulement pour la régression). Aucun niveau de confiance à régler : les intervalles de la régression sont à 95 %.
6. Onglet **Jeux de données**, puis **OK**. Variance crée la feuille de résultats et le graphe des scores (PC2 en fonction de PC1). Les autres tables de sortie se tracent depuis leur onglet (⊞) avec **Tracer ces résultats** ; pour nommer les variables sur le graphe des chargements ou sur le biplot, cochez dans **Formater le graphe** « Afficher le libellé de ligne à côté de chaque point ».

### Calculs

Notations : n individus (lignes complètes), p variables, xij la valeur de la variable j chez l'individu i.

```
moyenne, écart-type    x̄j = Σi xij / n          sj = √[ Σi (xij − x̄j)² / (n − 1) ]
variables analysées    zij = (xij − x̄j) / sj     « Standardize » (par défaut)
                       zij = xij − x̄j            « Center only »
matrice p × p          C = Zᵀ·Z / (n − 1)        corrélations (Standardize) ou covariances (Center only)
décomposition          C·vk = λk·vk     avec λ1 ≥ λ2 ≥ … ≥ λp ≥ 0 et ‖vk‖ = 1
part de variance       πk = λk / (λ1 + … + λp)   (la somme des λ vaut p en mode Standardize)
part cumulée           Πk = π1 + … + πk
chargement             ljk = vjk · √λk
score                  tik = Σj zij · vjk        (moyenne 0, variance λk)
```

Valeurs et vecteurs propres sont obtenus par la méthode de Jacobi cyclique ; le résultat est celui d'une décomposition en valeurs singulières de Z (λk = σk² / (n − 1)). Une valeur propre négative due aux arrondis, ou inférieure à 10⁻¹² fois la plus grande (bruit d'arrondi d'une matrice de rang incomplet, par exemple avec moins de lignes que de variables), est ramenée à 0. Le signe d'un vecteur propre est arbitraire : Variance rend positive sa plus grande coordonnée (en valeur absolue ; entre coordonnées égales à 10⁻⁹ près, la première) ; un autre logiciel peut inverser une composante entière sans que l'interprétation change.

En mode Standardize, ljk est la corrélation entre la variable j et la composante k : la somme des ljk² vaut λk sur les variables et 1 sur toutes les composantes ; sur les composantes retenues, elle donne la part de la variance de la variable qu'elles représentent. En mode Center only, ljk est la covariance de xj avec tk / √λk, dans l'unité de la variable (divisez par sj pour obtenir une corrélation).

**Nombre de composantes retenues** (ligne « Selected ») :

```
Kaiser                        m = nombre de λk > 1
Eigenvalues greater than      m = nombre de λk > Value
Fixed number of components    m = partie entière de Value (au plus p)
% of variance                 m = plus petit k tel que Πk ≥ Value / 100
Parallel analysis             pour b = 1 … B (« simulations ») : tirer n × p valeurs normales
                              indépendantes (écart-type 1, ou sj en mode Center only) et
                              calculer les valeurs propres λk(b) de la même matrice ;
                              seuil qk = percentile choisi des B valeurs λk(b) ;
                              m = nombre de composantes initiales consécutives avec λk > qk
dans tous les cas             m ≥ 1 : PC1 est toujours marquée « Yes »
```

La règle de Kaiser (1960) suppose une matrice de corrélation, où une composante de valeur propre inférieure à 1 résume moins qu'une seule variable ; en mode Center only, elle n'a pas de sens, et une ligne « Note » le rappelle si vous la choisissez. L'éboulis de Cattell (1966) se lit sur le graphe « Scree plot » : on garde les composantes situées avant le coude où la courbe s'aplatit. L'analyse parallèle de Horn (1965) garde les composantes qui expliquent plus de variance que celle de même rang dans des données sans corrélation ; le 95e percentile, plutôt que la moyenne de Horn, écarte mieux le bruit (Glorfeld, 1995). Le percentile suit la méthode (n + 1)·p (chapitre 10) ; le seuil varie un peu avec la graine.

**Biplot.** La table « Biplot » superpose les scores sur PC1 et PC2 et les chargements multipliés par c = 0,9 × (plus grand |score|) / (plus grand |chargement|), maxima pris sur PC1 et PC2, pour que les deux nuages aient la même étendue. Ce n'est qu'une commodité d'affichage : le graphe n'a pas les propriétés exactes du biplot de Gabriel (1971).

**Régression sur composantes principales.** Variance ajuste par les moindres carrés Y = b0 + b1·t1 + … + bm·tm sur les m composantes retenues (chapitre 16). Les scores étant non corrélés, bk = cov(Y, tk) / λk ne dépend pas des autres composantes incluses. Les coefficients portent sur les composantes : Variance ne les convertit pas en coefficients des variables.

### Lire les résultats

- Onglet « Composantes » (une colonne par composante, PC1 à PCp) :
  - « Eigenvalue » : λk, la variance de la composante (en unités au carré en mode Center only) ;
  - « Proportion of variance (%) » et « Cumulative proportion (%) » : 100·πk et 100·Πk ;
  - « Parallel analysis threshold » (analyse parallèle seulement) : le seuil qk ;
  - « Selected » : « Yes » pour les m composantes retenues ; ce n'est pas un test. Une règle peut ne retenir aucune composante (l'analyse parallèle sur des données sans structure, par exemple) : toutes les cases valent alors « No ».
- Onglet « Loadings » : une ligne par variable, les chargements ljk.
- Onglet « Eigenvectors » : les coefficients vjk, poids de chaque variable réduite (ou centrée) dans le calcul des scores.
- Onglet « Principal component regression » (si « Variable dépendante (PCR) » est rempli) : « Dependent variable: … », puis « Intercept », « PC1 »… avec « Estimate », « Std. Error », « 95% CI » et « P value » ; sous « Goodness of fit », « R squared », « Adjusted R squared », « Sy.x », « F test P value » et « Components used » (m).
- Tables de sortie : « Score plot » (X = score sur PC1, Y = « PC2 »), « Scree plot » (« Component », « Eigenvalue »), « Loading plot » (« PC1 loading », « PC2 loading », une ligne par variable, titrée par son nom) et « Biplot » (X « PC1 » ; « Scores » et « Loadings (scaled) »), puis « Scores », une table Variables multiples des scores sur **toutes** les composantes (« PC1 », « PC2 »… ; une ligne par individu, titrée comme dans la table analysée), qui se prête à d'autres analyses (régression sur les composantes, comparaison de groupes sur PC3…).

**Lire les graphes.** Sur le graphe des chargements (mode Standardize), le carré de la distance d'une variable à l'origine est la part de sa variance contenue dans le plan PC1–PC2 : près de l'origine, la variable est mal représentée. Pour deux variables a et b bien représentées, des directions voisines indiquent une corrélation positive, opposées une corrélation négative, perpendiculaires une corrélation faible (la1·lb1 + la2·lb2 approche leur corrélation). Sur le graphe des scores, des individus proches ont des profils voisins ; un point isolé est à vérifier. Le biplot se lit qualitativement : un individu situé dans la direction d'une variable en a plutôt une valeur élevée.

### Exemple travaillé

Dans les données d'exemple, cochez Age, Weight, Height et Time dans « Variables (vide = toutes les continues) » (Sex est qualitative ; Response et Event sont des indicateurs 0/1) et gardez les autres options. Les corrélations (analyse **Corrélation**) forment deux blocs, Weight–Height et Age–Time, faiblement liés entre eux :

```
           Age       Weight    Height    Time
Age        1        −0,110    −0,208    −0,739
Weight    −0,110     1         0,860     0,226
Height    −0,208     0,860     1         0,292
Time      −0,739     0,226     0,292     1
```

Variance affiche :

```
Components                    PC1       PC2       PC3        PC4
Eigenvalue                    2.226     1.384     0.2562     0.134
Proportion of variance (%)    55.64     34.61     6.404      3.35
Cumulative proportion (%)     55.64     90.25     96.65      100
Parallel analysis threshold   1.582     1.236     0.9934     0.8133
Selected                      Yes       Yes       No         No

Loadings                      PC1       PC2       PC3        PC4
Age                           -0.6487   0.6768    0.3451     0.04483
Weight                        0.7707    0.5836    0.01828    -0.2551
Height                        0.8242    0.4996    -0.06709   0.258
Time                          0.7291    -0.5796   0.3636     0.01788

Eigenvectors                  PC1       PC2       PC3        PC4
Age                           -0.4348   0.5753    0.6819     0.1225
Weight                        0.5166    0.4961    0.03611    -0.697
Height                        0.5525    0.4247    -0.1326    0.7049
Time                          0.4887    -0.4926   0.7184     0.04885
```

**À la main** (moyennes 50,7 ans, 64,8525 kg, 1,707 m et 53,375 ; écarts-types 10,908, 5,8704, 0,07542 et 11,072) :

```
somme des valeurs propres = trace de R = 4          part de PC1 = 2,2256 / 4 = 55,64 %
chargement de Height sur PC1 = 0,5525 × √2,2256 = 0,5525 × 1,4918 = 0,8242
Σ chargements² sur PC1 = 0,4208 + 0,5940 + 0,6793 + 0,5316 = 2,2257 ≈ λ1

sujet 1 (60 ans, 70,5 kg, 1,78 m, Time 52) :
  z = (60 − 50,7) / 10,908 = 0,8526        (70,5 − 64,8525) / 5,8704 = 0,9620
      (1,78 − 1,707) / 0,07542 = 0,9679    (52 − 53,375) / 11,072 = −0,1242
  score sur PC1 = 0,8526 × (−0,4348) + 0,9620 × 0,5166 + 0,9679 × 0,5525 + (−0,1242) × 0,4887
                = −0,3707 + 0,4970 + 0,5347 − 0,0607 = 0,6003      (1re ligne de « Score plot »)

corrélations reconstituées par le plan PC1–PC2 :
  Weight–Height ≈ 0,7707 × 0,8242 + 0,5836 × 0,4996 = 0,927            (observée 0,860)
  Age–Time      ≈ (−0,6487) × 0,7291 + 0,6768 × (−0,5796) = −0,865     (observée −0,739)
```

**Interprétation.** Les règles s'accordent sur deux composantes : λ1 et λ2 dépassent leur seuil (1.582 et 1.236) et la valeur 1, λ3 = 0,256 reste très sous le sien (0.9934), et l'éboulis montre un coude net après PC2. Le plan PC1–PC2 contient 90,2 % de la variance totale et 87 à 93 % de celle de chaque variable (sommes des carrés des deux premiers chargements : de 0,868 pour Time à 0,935 pour Weight). Sur le graphe des chargements, Weight et Height pointent dans la même direction, Age et Time dans des directions opposées, et les deux paires sont presque perpendiculaires : les quatre mesures portent surtout deux informations, la corpulence et le couple âge–durée de suivi. Les axes ne coïncident pourtant pas avec ces blocs : PC1 oppose les sujets jeunes, grands, lourds et longtemps suivis aux autres, PC2 oppose l'âge et la corpulence à la durée de suivi ; les faibles corrélations entre blocs suffisent à mêler les deux informations. Une composante est une direction de variance maximale, pas un facteur biologique. Le sujet 13 (41 ans, 78 kg, 1,83 m, Time 67) a le score le plus élevé sur PC1 (3.046).

**Sans réduction** (« Centrer seulement (matrice de covariance) »), PC1 (« Eigenvalue » 211.4, 76,6 % de la variance) est presque uniquement Age et Time (coefficients -0.6955 et 0.7133), les variables de plus grande variance (119 et 123) ; Height (0,0057 m²) forme à elle seule PC4 (« Eigenvalue » 0.001406). Kaiser retiendrait trois composantes (211.4, 37.6 et 27.05 dépassent 1).

**Bruit pur.** Sur 40 lignes de 4 variables normales indépendantes simulées, les valeurs propres valaient 1.241, 1.027, 0.9178 et 0.8138 : Kaiser retenait deux composantes de bruit, l'analyse parallèle aucune (seuils 1.582 et 1.236) : « Selected » vaut « No » pour toutes les composantes.

**Régression sur composantes.** Avec Age, Height et Time comme variables et « Variable dépendante (PCR) » = Weight, l'analyse parallèle ne retient qu'une composante (λ2 = 0,863, sous son seuil de 1,092). PC1, surtout Age et Time (chargements -0.8865 et 0.9129), explique peu le poids (« R squared » 0.1562). PC2, écartée, est presque Height seule (chargement 0.8581) : avec « Nombre fixe de composantes » et « Valeur » = 2, « R squared » passe à 0.745. Les composantes sont choisies d'après la variance des prédicteurs, sans regarder Y (Jolliffe, 1982).

### Rédiger les résultats

« Une analyse en composantes principales des variables centrées réduites (âge, poids, taille et durée de suivi ; n = 40) a retenu deux composantes par analyse parallèle (200 simulations, 95e percentile), qui expliquaient 55,6 % et 34,6 % de la variance (90,2 % au total). Le poids et la taille (r = 0,86) avaient des chargements de 0,77 et 0,82 sur la première composante ; l'âge et la durée de suivi (r = −0,74) s'opposaient sur les deux (−0,65 et 0,73 sur la première, 0,68 et −0,58 sur la seconde). »

### Pièges fréquents

- **Ne pas réduire des variables d'unités différentes** : les premières composantes reflètent alors les variables de plus grande variance.
- **Prendre l'ACP pour un test** : elle produit des composantes même à partir de bruit ; « Selected » applique une règle de décision, sans valeur P, et les parts de variance décrivent l'échantillon.
- **Se fier à la seule règle de Kaiser** : elle retient trop de composantes quand les variables sont nombreuses ou peu corrélées ; croisez analyse parallèle, éboulis et interprétabilité.
- **Interpréter une composante comme un facteur biologique** : son signe est arbitraire, et deux composantes de valeurs propres voisines sont instables.
- **Garder les variables par défaut** : les indicateurs 0/1 (Response, Event) sont inclus ; décochez-les s'ils n'ont pas leur place dans l'analyse. Les variables de type Label et les variables qualitatives sont toujours écartées.
- **Garder une variable constante** : elle n'a pas de variance ; Variance l'écarte et le signale par un avertissement (« Constant variables left out: … »).
- **Régression sur composantes** : comparez « R squared » avec davantage de composantes ; les coefficients portent sur les composantes, pas sur les variables.

---

## Classification hiérarchique

La classification hiérarchique ascendante part d'autant de groupes que d'éléments (individus, ou variables), puis fusionne à chaque étape les deux groupes les plus proches, jusqu'à n'en garder qu'un. Elle produit une hiérarchie de partitions emboîtées, représentée par un dendrogramme dont la hauteur des nœuds est la distance de fusion ; couper l'arbre donne k groupes. Deux choix déterminent l'arbre : la **distance** entre éléments et la **méthode d'agrégation** (linkage), qui définit la distance entre deux groupes (Kaufman et Rousseeuw, 1990).

### Quand l'utiliser

- Explorer si des individus forment des groupes, sans fixer d'avance leur nombre, et voir à quel niveau ils se séparent.
- Regrouper des variables qui varient ensemble (« Colonnes (variables) ») ; ordonner les lignes d'une carte de chaleur.
- Pas pour démontrer l'existence de groupes, ni pour classer de nouveaux individus.

### Hypothèses et vérifications

La méthode ne repose sur aucun modèle probabiliste : son résultat dépend entièrement des variables, de leur mise à l'échelle, de la distance, de la méthode d'agrégation et du nombre de groupes.

- **La distance doit traduire la ressemblance cherchée** : euclidienne pour des valeurs proches, corrélation pour des profils de même forme quel que soit leur niveau.
- **Ward, Centroid et Median supposent des distances euclidiennes** : Variance élève au carré la distance choisie avant de les appliquer, ce qui n'a de justification géométrique qu'avec « Euclidienne ».
- **Les valeurs aberrantes** restent isolées jusqu'aux dernières fusions ; le lien simple (« Simple ») enchaîne les points de proche en proche et produit des groupes allongés.
- **La stabilité se vérifie** : relancez avec une autre méthode d'agrégation, sans quelques variables ou individus, ou avec **Classification par k-moyennes** ; des groupes qui changent à chaque variation sont des artefacts. Plus le coefficient de corrélation cophénétique est proche de 1, moins l'arbre déforme les distances de départ.

### Pas à pas dans Variance

1. Table **Variables multiples**, une ligne par individu.
2. Choisissez **Analyse › Classification › Classification hiérarchique**.
3. Onglet **Données** :
  - « Variables (vide = toutes les continues) » ;
  - « Regrouper » : « Lignes » (les individus, par défaut) ou « Colonnes (variables) » ;
  - « Mise à l’échelle » : « Standardiser (scores z) » (par défaut), « Centrer (soustraire la moyenne) » ou « Aucune mise à l’échelle ». La mise à l'échelle porte toujours sur chaque variable, même quand on classe les variables.
4. Onglet **Méthode** :
  - « Distance » : « Euclidienne » (par défaut), « Manhattan », « Corrélation de Pearson », « Cosinus » ou « Minkowski (p = 3) » ;
  - « Agrégation » : « Complète », « Simple », « Moyenne simple (WPGMA) », « Centroïde », « Médiane », « Moyenne de groupe (UPGMA) » ou « Variance minimale de Ward » (par défaut).
5. Onglet **Classification** : « Nombre de classes » (3 par défaut), le nombre de groupes de la coupe.
6. Onglet **Options** (« Format des valeurs p » est sans objet), onglet **Jeux de données**, puis **OK**. Variance crée la feuille de résultats et une carte de chaleur (**Carte de chaleur des variables**) de la table de sortie « Clustered data ».

### Calculs

Distances entre deux éléments x et y (valeurs mises à l'échelle, q coordonnées) :

```
Euclidean             d = √[ Σ (xj − yj)² ]
Manhattan             d = Σ |xj − yj|
Minkowski (p = 3)     d = [ Σ |xj − yj|³ ]^(1/3)
Pearson correlation   d = 1 − r(x, y)            r : corrélation de Pearson entre les deux profils
Cosine                d = 1 − Σ xj·yj / (‖x‖·‖y‖)
```

Entre deux lignes, r se calcule sur les variables de chaque ligne : il en faut au moins trois (avec deux, toutes les distances valent 0 ou 2). Entre deux variables réduites, la distance euclidienne vaut √[2 (n − 1)(1 − r)], fonction croissante de 1 − r ; avec l'une ou l'autre distance, deux variables fortement corrélées négativement sont éloignées. Un élément dont toutes les valeurs sont égales (toutes nulles pour le cosinus) n'a pas de distance de corrélation (ou de cosinus) aux autres : l'analyse est alors refusée.

Avec « Standardiser » ou « Centrer », la moyenne et l'écart-type de chaque variable sont calculés sur ses valeurs diminuées de la première (soustraction exacte pour des valeurs proches) : une variable proche de 10⁹ garde tous ses chiffres.

À chaque étape, les deux groupes i et j les plus proches fusionnent (en cas d'égalité, la première paire dans l'ordre de la table), puis la distance du nouveau groupe à chaque autre groupe k est recalculée par la formule de Lance et Williams (1967), ni, nj et nk étant les effectifs :

```
Single                     d(k, i∪j) = min(dki, dkj)
Complete                   d(k, i∪j) = max(dki, dkj)
Simple average (WPGMA)     d(k, i∪j) = (dki + dkj) / 2
Group average (UPGMA)      d(k, i∪j) = (ni·dki + nj·dkj) / (ni + nj)
Centroid *                 D(k, i∪j) = (ni·Dki + nj·Dkj) / (ni + nj) − ni·nj·Dij / (ni + nj)²
Median *                   D(k, i∪j) = (Dki + Dkj) / 2 − Dij / 4
Ward's minimum variance *  D(k, i∪j) = [(ni + nk)·Dki + (nj + nk)·Dkj − nk·Dij] / (ni + nj + nk)
* calculées sur D = d² ; la hauteur affichée est √D
```

Avec la distance euclidienne, Centroid donne la distance entre les centres de gravité des deux groupes, et Ward donne √(2·ΔSS), où ΔSS = ni·nj / (ni + nj) × ‖ci − cj‖² est l'augmentation de la somme des carrés intra-groupes due à la fusion (Ward, 1963) ; ce sont les hauteurs de `ward.D2` dans R (Murtagh et Legendre, 2014). Avec Centroid et Median, une fusion peut se faire plus bas que la précédente (inversion), ce qui rend l'arbre difficile à lire.

La coupe en k groupes applique les n − k premières fusions ; les groupes sont numérotés dans l'ordre où ils apparaissent le long du dendrogramme. Le coefficient de corrélation cophénétique (Sokal et Rohlf, 1962) est la corrélation de Pearson, sur les n(n − 1)/2 paires, entre la distance de départ d(i, j) (non élevée au carré) et la distance cophénétique, hauteur de la fusion qui réunit i et j pour la première fois.

### Lire les résultats

- Onglet « Summary » : « Items clustered » (nombre de lignes, ou de variables), « Cophenetic correlation coefficient » et « Number of clusters ».
- Onglet « Cluster membership » : le groupe (« Cluster ») de chaque élément, dans l'ordre du dendrogramme et non dans celui de la table.
- Onglet « Fusion table » : pour chaque étape (« Step 1 » à « Step n − 1 »), les deux groupes fusionnés (« Joined », « With »), la hauteur de fusion (« Height ») et l'effectif du groupe créé (« Size »). Un groupe déjà formé s'y nomme « Node s », s étant l'étape qui l'a créé (à ne pas confondre avec les groupes de « Cluster membership »). Un grand saut de hauteur entre deux étapes suggère de couper juste avant.
- Table de sortie « Clustered data » : les valeurs mises à l'échelle (z par défaut, pas les valeurs d'origine), lignes (ou colonnes, si l'on classe les variables) dans l'ordre du dendrogramme.
- Carte de chaleur : les lignes suivent l'ordre de l'analyse ; chaque colonne est de nouveau réduite pour l'affichage (couleurs fixes de −2,5 à +2,5, palette divergente bleu-blanc-rouge par défaut ; une palette choisie dans **Formater le graphe** ou l'Inspecteur, Viridis comprise, est respectée). La case « Dendrogramme (classification hiérarchique des lignes) » de l'Inspecteur (section « Carte de chaleur ») dessine le dendrogramme **de l'analyse** (sa distance, sa méthode d'agrégation, ses hauteurs) quand celle-ci classe les lignes ; de même pour le graphe **Dendrogramme** de la table « Clustered data ». Quand l'analyse classe les colonnes, ou sur une table de données, le dendrogramme est recalculé (distance euclidienne sur valeurs réduites, Group average).

### Exemple travaillé

**À la main.** Saisissez cinq points dans une table à deux variables X et Y : A (1, 1), B (2, 1), C (4, 3), D (7, 5) et E (8, 6) ; choisissez « Mise à l’échelle » : « Aucune mise à l’échelle » et gardez « Euclidienne ». Les distances valent :

```
       A       B       C       D       E
A      0
B      1       0
C      3,606   2,828   0
D      7,211   6,403   3,606   0
E      8,602   7,810   5       1,414   0
```

Toutes les méthodes fusionnent d'abord A et B (hauteur 1), puis D et E (1,414), puis {A, B} avec C, enfin les deux groupes ; seules les deux dernières hauteurs diffèrent :

```
fusion de {A, B} avec C
  Single     min(3,606 ; 2,828) = 2,828
  Complete   max(3,606 ; 2,828) = 3,606
  UPGMA      (3,606 + 2,828) / 2 = 3,217
  Ward       centre de {A, B} = (1,5 ; 1) ; ‖(1,5 ; 1) − (4 ; 3)‖² = 10,25
             ΔSS = 2 × 1 / 3 × 10,25 = 6,833       hauteur = √(2 × 6,833) = 3,697
fusion de {A, B, C} avec {D, E}
  Single     plus petite des six distances : d(C, D) = 3,606
  Complete   plus grande : d(A, E) = 8,602
  UPGMA      (7,211 + 8,602 + 6,403 + 7,810 + 3,606 + 5) / 6 = 6,439
  Ward       centres (2,333 ; 1,667) et (7,5 ; 5,5) ; distance² = 41,39
             ΔSS = 3 × 2 / 5 × 41,39 = 49,67       hauteur = √(2 × 49,67) = 9,967
```

Avec Ward (par défaut), Variance affiche « Cophenetic correlation coefficient » 0.8499 et :

```
Fusion table   Joined      With        Height   Size
Step 1         Row 1       Row 2       1        2
Step 2         Row 4       Row 5       1.414    2
Step 3         Node 1      Row 3       3.697    3
Step 4         Node 3      Node 2      9.967    5
```

« Node 1 » est le groupe créé à l'étape 1 ({A, B}). Coupé en deux groupes (« Nombre de classes » = 2), l'arbre donne {A, B, C} et {D, E} avec toutes les méthodes ; Single, Complete et UPGMA retrouvent les hauteurs ci-dessus.

**Données d'exemple.** Avec Weight et Height, les options par défaut (z, Euclidean, Ward) et « Nombre de classes » = 2, « Cophenetic correlation coefficient » vaut 0.6923. Les dernières fusions ont lieu aux hauteurs 2.095, 3.741, 5.383 et 9.666 : le grand saut final suggère deux groupes. Le premier réunit 27 sujets (20 hommes et 7 femmes), le second 13 femmes (les noms « M » et « F » des lignes viennent de la variable Sex) : la coupe isole les plus petites corpulences sans retrouver le sexe. Sa somme des carrés intra-groupes vaut 78 − 9,666² / 2 = 31,29 (78 = (n − 1) × 2 variables réduites) ; k-means fait mieux (26,03), avec d'autres groupes.

**Variables.** En classant Age, Weight, Height et Time (« Colonnes (variables) », « Corrélation de Pearson », « Moyenne de groupe (UPGMA) »), Weight et Height fusionnent à 0.1403 (1 − 0,860), Time les rejoint à 0.7414 et Age arrive en dernier (1.352) : fortement liée à Time (r = −0,739), elle en est pourtant la plus éloignée, puisque la distance vaut 1 − r.

### Rédiger les résultats

« Les 40 sujets ont été classés par classification hiérarchique ascendante (poids et taille centrés réduits, distance euclidienne, méthode de Ward). Coupé au niveau du plus grand saut de hauteur, le dendrogramme (coefficient de corrélation cophénétique 0,69) séparait 13 femmes de petite corpulence des 27 autres sujets. Une classification par k-means a donné une partition différente ; ces groupes sont donc exploratoires. »

### Pièges fréquents

- **Croire que les groupes existent parce que l'arbre les montre** : toute classification produit un dendrogramme et des groupes, même sur des données sans structure (voir l'exemple d'Age dans la section suivante). Vérifiez la stabilité.
- **Tester les variables de classement entre les groupes** : les groupes ont été construits pour différer sur ces variables ; un test t ou une ANOVA sur ces mêmes variables donne des P artificiellement petits. Comparez les groupes sur d'autres variables, ou validez-les sur d'autres données.
- **Confondre les numéros** : « Node s » de « Fusion table » désigne le groupe créé à l'étape s, pas le groupe s de la coupe (« Cluster membership »).
- **Prendre le dendrogramme d'une carte de chaleur recalculé pour celui de l'analyse** : seul le graphe de la table « Clustered data » d'une classification des lignes montre l'arbre de l'analyse.
- **Ne pas réduire** des variables d'unités différentes, ou employer Ward, Centroid ou Median avec une distance non euclidienne.
- **Choisir la méthode d'agrégation après coup**, parce qu'elle donne les groupes attendus.

---

## Classification par k-moyennes

K-means partage les n lignes en k groupes, k étant fixé d'avance, de façon à minimiser la somme des carrés des distances euclidiennes de chaque point au centre (la moyenne) de son groupe. L'algorithme part de centres tirés au hasard et les améliore jusqu'à stabilité ; il atteint un minimum local qui dépend du départ, d'où plusieurs départs dont Variance garde le meilleur. Pour aider à choisir k, l'analyse calcule aussi, pour k = 1 à kmax, la somme des carrés intra-groupes (critère du coude) et la silhouette moyenne.

### Quand l'utiliser

- Variables quantitatives pour lesquelles la distance euclidienne a un sens, groupes attendus compacts, à peu près sphériques et de dispersions comparables.
- Nombre de groupes connu, ou à explorer avec le coude et la silhouette.
- Pas pour des groupes allongés, emboîtés ou d'effectifs très différents, ni pour des variables qualitatives.

### Hypothèses et vérifications

- **Échelle** : réduisez les variables (option par défaut), sinon la plus dispersée impose les groupes.
- **Forme des groupes** : k-means découpe l'espace en régions convexes autour des centres ; il coupe un groupe allongé et sépare mal des groupes de tailles inégales. Regardez les données colorées par groupe.
- **Valeurs aberrantes** : elles attirent un centre ou forment un groupe à elles seules.
- **Minimum local** : gardez plusieurs départs (« Départs aléatoires ») et vérifiez que la solution ne change pas avec la graine.
- **Qualité de l'affectation** : une silhouette négative signale un individu plus proche, en moyenne, d'un autre groupe que du sien.

### Pas à pas dans Variance

1. Table **Variables multiples**, une ligne par individu.
2. Choisissez **Analyse › Classification › Classification par k-moyennes**.
3. Onglet **Données** : « Variables (vide = toutes les continues) » et « Mise à l’échelle » (mêmes choix que pour la classification hiérarchique).
4. Onglet **Classification** : « Nombre de classes » (3 par défaut) et « Évaluer k de 1 à (coude et silhouette) » (8 par défaut, de 2 à 50, limité au nombre de lignes).
5. Onglet **Méthode** : « Algorithme » (« Hartigan-Wong » par défaut, « Forgy/Lloyd » ou « MacQueen »), « Itérations maximales » (100), « Départs aléatoires » (10) et « Graine aléatoire » (1).
6. Onglet **Options**, onglet **Jeux de données**, puis **OK**. Variance crée la feuille de résultats et le graphe de la table « Elbow and silhouette » : « Within SS » sur l'axe Y de gauche, « Mean silhouette » (au plus 1) sur l'axe Y de droite, chacune à son échelle.

### Calculs

Notations : zi le vecteur des valeurs mises à l'échelle de l'individu i (q variables), z̄c le centre du groupe c, nc son effectif.

```
somme des carrés totale    T = Σi ‖zi − z̄‖²          (= (n − 1)·q en mode Standardize)
intra-groupes              W = Σc Σi∈c ‖zi − z̄c‖²     « Total within-cluster SS »
inter-groupes              B = T − W                   « Between-cluster SS »

départ          k lignes distinctes tirées au hasard servent de centres ;
                chaque point est affecté au centre le plus proche
Forgy/Lloyd     répéter : centres = moyennes des groupes, puis chaque point va au centre
                le plus proche ; arrêt quand aucune affectation ne change
MacQueen        les points sont examinés un à un ; dès qu'un point change de groupe,
                les centres des deux groupes concernés sont recalculés ; passages répétés
Hartigan-Wong   le point i du groupe l (nl > 1) passe dans le groupe m qui minimise
                nm / (nm + 1) · ‖zi − z̄m‖², si cette valeur est inférieure à
                nl / (nl − 1) · ‖zi − z̄l‖² (le transfert diminue alors W) ;
                centres mis à jour aussitôt ; passages répétés jusqu'à ce qu'aucun point ne bouge
limite          « Itérations maximales » passages
départs         « Départs aléatoires » exécutions, générateur initialisé par « Graine aléatoire » ;
                l'exécution de plus petit W est conservée
```

Les trois algorithmes choisissent leurs centres de départ de la même façon (pas d'initialisation k-means++ ; Arthur et Vassilvitskii, 2007). « Forgy/Lloyd » est l'algorithme par lots de Forgy (1965) et Lloyd (1982) ; MacQueen (1967) décrivait une seule passe, que Variance répète jusqu'à stabilité. « Hartigan-Wong » applique point par point le critère de Hartigan et Wong (1979), sans les raccourcis de leur algorithme AS 136 : à la fin, aucun déplacement d'un seul point ne diminue W, condition plus exigeante que celle de Lloyd (chaque point plus proche de son centre), d'où des minimums souvent meilleurs.

Silhouette (Rousseeuw, 1987), avec les distances euclidiennes des valeurs mises à l'échelle :

```
a(i)   distance moyenne de i aux autres points de son groupe
b(i)   plus petite, sur les autres groupes, des distances moyennes de i aux points du groupe
s(i) = (b(i) − a(i)) / max(a(i), b(i))          s(i) = 0 si i est seul dans son groupe
```

La table « Elbow and silhouette » refait l'analyse pour k = 1 à kmax, avec le même algorithme, la même graine et le même nombre de départs. La silhouette n'est pas définie pour k = 1 (case vide) ; pour « Nombre de classes » = 1, « Mean silhouette width » reste vide.

### Lire les résultats

- Onglet « Summary » : « Number of clusters », « Total within-cluster SS » (W), « Between-cluster SS » (B), « Mean silhouette width » et « Iterations » (passages de la meilleure exécution). B / T est la part de la variance totale expliquée par la partition ; elle augmente toujours avec k.
- Onglet « Classification » (une colonne par groupe, « Cluster 1 »…) : « Size », « Within-cluster SS », puis, sous « Centroids », les coordonnées du centre pour chaque variable, **dans les unités mises à l'échelle** (en mode Standardize, la moyenne d'origine du groupe vaut x̄j + z × sj). La numérotation des groupes est arbitraire.
- Onglet « Cluster membership » (ordre de la table) : « Cluster », « Silhouette » s(i) et « Distance to centroid » (distance euclidienne, unités mises à l'échelle).
- Table de sortie « Data with clusters » : les valeurs mises à l'échelle et une colonne « Cluster » (« Cluster 1 »…). **Tracer ces résultats** en fait un graphe **Graphe à bulles** ; dans **Formater le graphe** (double-clic sur une bulle), choisissez « Axe X », « Axe Y » et « Couleur » : Cluster (« Enveloppes convexes » entoure chaque groupe).
- Table de sortie « Elbow and silhouette » : « Number of clusters » en X, « Within SS » et « Mean silhouette » en Y.

Une silhouette proche de 1 indique un individu bien au centre de son groupe, proche de 0 un individu entre deux groupes, négative un individu probablement mal classé. Kaufman et Rousseeuw (1990) proposent des repères pour la silhouette moyenne : plus de 0,70, structure forte ; 0,51 à 0,70, raisonnable ; 0,26 à 0,50, faible et peut-être artificielle ; 0,25 ou moins, pas de structure substantielle. Ce ne sont pas des tests (voir l'exemple d'Age). W diminue toujours quand k augmente : on cherche le k au-delà duquel le gain devient faible (le coude), qui coïncide souvent avec le maximum de la silhouette moyenne.

### Exemple travaillé

Avec Weight et Height, les options par défaut et « Nombre de classes » = 2, Variance affiche :

```
Summary                    Value
Number of clusters         2
Total within-cluster SS    26.03
Between-cluster SS         51.97
Mean silhouette width      0.5308
Iterations                 3

Clusters                   Cluster 1   Cluster 2
Size                       19          21
Within-cluster SS          12.52       13.51
Centroids
Weight                     0.8455      -0.765
Height                     0.8493      -0.7684
```

**À la main** (moyennes 64,8525 kg et 1,707 m ; écarts-types 5,8704 et 0,07542) :

```
T = (n − 1) × q = 39 × 2 = 78        B = 78 − 26,03 = 51,97        B / T = 66,6 %
groupe 1 :  Weight = 64,8525 + 0,8455 × 5,8704 = 69,82 kg     Height = 1,707 + 0,8493 × 0,07542 = 1,771 m
groupe 2 :  Weight = 64,8525 − 0,7650 × 5,8704 = 60,36 kg     Height = 1,707 − 0,7684 × 0,07542 = 1,649 m
sujet 1 (z = 0,9620 ; 0,9679), groupe 1 :
  a = distance moyenne aux 18 autres membres du groupe 1 = 0,7717
  b = distance moyenne aux 21 membres du groupe 2 = 2,4827
  s = (2,4827 − 0,7717) / 2,4827 = 0,6892                          (« Silhouette » 0.6892)
  distance au centre = √[(0,9620 − 0,8455)² + (0,9679 − 0,8493)²] = 0,1663   (« Distance to centroid »)
```

Le groupe 1 réunit 19 hommes, le groupe 2 les 20 femmes et un homme (sujet 35 : 1,72 m, 62,2 kg, silhouette 0.2468). « Forgy/Lloyd » et « MacQueen » trouvent la même partition, en 2 passages. La table « Elbow and silhouette » donne :

```
Number of clusters   1     2        3        4        5        6        7        8
Within SS            78    26.03    14.68    9.801    7.606    6.076    4.689    3.834
Mean silhouette            0.5308   0.4498   0.4569   0.4504   0.4064   0.4651   0.4382
```

Le coude est net à k = 2, où la silhouette moyenne est aussi la plus haute. La classification hiérarchique de Ward, sur les mêmes données, groupait autrement (somme des carrés 31,29) : deux méthodes raisonnables, deux partitions.

**Des groupes sans structure.** Avec Age seule, dont les valeurs s'étalent assez régulièrement de 31 à 67 ans, et k = 2, k-means forme deux groupes de 22 et 18 sujets (centres à 59,2 et 40,3 ans), avec une silhouette moyenne de 0.6371, « structure raisonnable » selon les repères ci-dessus ; de k = 2 à 8, elle reste entre 0.58 et 0.66. Rien ne justifie pourtant deux groupes : k-means a découpé un continuum.

**Sensibilité au départ.** Avec Age, Weight, Height et Time, k = 4, « Forgy/Lloyd » et « Départs aléatoires » = 1, les graines 1 à 6 donnent six partitions différentes : W = 52.28, 59.83, 56.01, 59.77, 55.76 et 50.37. Avec les options par défaut (Hartigan-Wong, 10 départs), W = 50.37, inchangé avec 100 départs.

**Échelle.** Age et Height sans réduction (« Aucune mise à l’échelle ») donnent les centres (59,2 ans ; 1,694 m) et (40,3 ans ; 1,723 m) : la partition coupe l'âge et ignore la taille, dont la variance (0,0057) est négligeable devant celle de l'âge (119). Réduites, les deux variables comptent (centres en z : Age 0.6438 et -0.5267, Height -0.7926 et 0.6485).

### Rédiger les résultats

« Une classification par k-means (algorithme de Hartigan et Wong, 10 départs aléatoires, graine 1 ; poids et taille centrés réduits) a été réalisée avec k = 2, valeur suggérée par le coude de la somme des carrés intra-groupes et par la silhouette moyenne maximale (0,53). Les groupes comptaient 19 sujets (moyennes 69,8 kg et 1,77 m) et 21 sujets (60,4 kg et 1,65 m) ; la partition expliquait 66,6 % de la variance totale. La classification hiérarchique de Ward donnait une partition différente. »

### Pièges fréquents

- **Conclure qu'il existe des groupes** : k-means renvoie toujours k groupes, et une silhouette « raisonnable » s'obtient sur des données sans structure (exemple d'Age). Comparez avec la classification hiérarchique, entre sous-échantillons ou avec des données simulées sans groupes.
- **Tester les variables de classement entre les groupes** : les groupes ont été construits pour différer sur ces variables (voir la classification hiérarchique).
- **Se contenter d'un départ, ou ne pas noter la graine** : la solution peut changer d'une exécution à l'autre.
- **Ne pas réduire** des variables d'unités différentes (exemple d'Age et Height).
- **Lire les centres comme des valeurs d'origine** : ils sont dans les unités mises à l'échelle, comme la table « Data with clusters ».
- **Choisir k au seul coude** : W diminue toujours et le coude peut manquer ; croisez avec la silhouette et avec le sens biologique des groupes.
- **Appliquer k-means à des groupes allongés ou d'effectifs très différents** : il les découpe mal ; la classification hiérarchique avec un lien adapté (le lien simple suit les groupes allongés) convient mieux.

---

## Références

Ouvrages :

- Jolliffe IT. *Principal Component Analysis*, 2e éd. Springer, 2002.
- Kaufman L, Rousseeuw PJ. *Finding Groups in Data: An Introduction to Cluster Analysis*. Wiley, 1990.

Articles :

- Jolliffe IT, Cadima J. Principal component analysis: a review and recent developments. *Philosophical Transactions of the Royal Society A* 2016;374:20150202.
- Kaiser HF. The application of electronic computers to factor analysis. *Educational and Psychological Measurement* 1960;20:141-151.
- Cattell RB. The scree test for the number of factors. *Multivariate Behavioral Research* 1966;1:245-276.
- Horn JL. A rationale and test for the number of factors in factor analysis. *Psychometrika* 1965;30:179-185.
- Glorfeld LW. An improvement on Horn's parallel analysis methodology for selecting the correct number of factors to retain. *Educational and Psychological Measurement* 1995;55:377-393.
- Gabriel KR. The biplot graphic display of matrices with application to principal component analysis. *Biometrika* 1971;58:453-467.
- Jolliffe IT. A note on the use of principal components in regression. *Applied Statistics* 1982;31:300-303.
- Lance GN, Williams WT. A general theory of classificatory sorting strategies. 1. Hierarchical systems. *The Computer Journal* 1967;9:373-380.
- Ward JH. Hierarchical grouping to optimize an objective function. *Journal of the American Statistical Association* 1963;58:236-244.
- Murtagh F, Legendre P. Ward's hierarchical agglomerative clustering method: which algorithms implement Ward's criterion? *Journal of Classification* 2014;31:274-295.
- Sokal RR, Rohlf FJ. The comparison of dendrograms by objective methods. *Taxon* 1962;11:33-40.
- Forgy EW. Cluster analysis of multivariate data: efficiency versus interpretability of classifications (résumé). *Biometrics* 1965;21:768-769.
- MacQueen J. Some methods for classification and analysis of multivariate observations. In : *Proceedings of the Fifth Berkeley Symposium on Mathematical Statistics and Probability*, vol. 1. University of California Press, 1967:281-297.
- Lloyd SP. Least squares quantization in PCM. *IEEE Transactions on Information Theory* 1982;28:129-137.
- Hartigan JA, Wong MA. Algorithm AS 136: a K-means clustering algorithm. *Applied Statistics* 1979;28:100-108.
- Arthur D, Vassilvitskii S. k-means++: the advantages of careful seeding. In : *Proceedings of the Eighteenth Annual ACM-SIAM Symposium on Discrete Algorithms*, 2007:1027-1035.
- Rousseeuw PJ. Silhouettes: a graphical aid to the interpretation and validation of cluster analysis. *Journal of Computational and Applied Mathematics* 1987;20:53-65.
