# Principes de statistique

Ce chapitre pose les bases sur lesquelles reposent tous les autres chapitres du tutoriel :
ce que l'on décrit quand on résume des données, les lois de probabilité utilisées par les
tests, ce qu'est exactement un intervalle de confiance et une valeur P, pourquoi multiplier
les tests pose problème, quelles conditions chaque test suppose et comment les vérifier.
Chaque fois que Variance fait un choix de calcul (définition des percentiles, méthode de
l'intervalle d'une proportion, corrections pour comparaisons multiples, affichage des P),
ce choix est indiqué et la formule utilisée est donnée.

Conventions de ce chapitre : n est le nombre de valeurs, x₁ … xₙ les valeurs, x₍₁₎ ≤ … ≤
x₍ₙ₎ les mêmes valeurs triées (statistiques d'ordre), m la moyenne de l'échantillon et s
son écart-type. Les nombres sont écrits avec une virgule décimale dans le texte ;
Variance les affiche avec un point décimal (`5.251`).

## Populations, échantillons et inférence

Une étude mesure un **échantillon** pour apprendre quelque chose sur une **population** :
toutes les souris de cette lignée élevées dans ces conditions, tous les patients répondant
aux critères d'inclusion, toutes les répétitions possibles d'une expérience. Les valeurs de
la population (moyenne μ, écart-type σ, proportion π) sont des **paramètres**, fixes mais
inconnus ; les valeurs calculées sur l'échantillon (m, s, p) sont des **statistiques**, qui
varient d'un échantillon à l'autre. L'**inférence statistique** consiste à tirer des
conclusions sur les paramètres à partir des statistiques, en tenant compte de cette
variabilité d'échantillonnage.

Cette démarche n'est valide que si :

- l'échantillon est **représentatif** de la population visée (tirage au sort, ou du moins
  absence de sélection liée à ce que l'on mesure) ;
- les observations sont **indépendantes**, ou leur dépendance est prise en compte par
  l'analyse (mesures appariées, répétées ou emboîtées) ;
- l'**unité expérimentale** est bien identifiée : c'est la plus petite entité à laquelle
  le traitement est attribué indépendamment (l'animal, la cage, la boîte de culture, le
  patient). Le nombre n d'une analyse est le nombre d'unités expérimentales, pas le nombre
  de mesures techniques.

La **variabilité** observée a plusieurs sources : la variabilité biologique entre unités,
l'erreur de mesure, et parfois des erreurs (saisie, manipulation). Les statistiques
quantifient la première et la deuxième ; elles ne corrigent pas la troisième.

Deux grandeurs distinctes en découlent. L'**écart-type** (SD) décrit la dispersion des
valeurs individuelles ; il ne diminue pas quand n augmente. L'**erreur standard** d'une
statistique décrit la dispersion de cette statistique d'un échantillon à l'autre ; celle
de la moyenne (SEM = SD/√n) diminue quand n augmente. Le **théorème central limite**
garantit que, pour n assez grand, la moyenne d'un échantillon suit approximativement une
loi normale quelle que soit la loi des valeurs, ce qui fonde beaucoup de méthodes ; « assez
grand » dépend de l'asymétrie de la loi : quelques valeurs suffisent pour une loi
symétrique, plusieurs dizaines peuvent être nécessaires pour une loi très asymétrique.

## Types de variables

Le type de variable détermine les résumés et les tests possibles :

| Type | Exemples | Résumés | Tests typiques |
|---|---|---|---|
| Quantitative continue | concentration, poids, temps de réaction | moyenne, SD, médiane, quartiles | t, ANOVA, régression, Mann-Whitney |
| Quantitative discrète (comptages) | nombre de colonies, de cellules | moyenne, médiane ; loi de Poisson | régression de Poisson ou binomiale négative, tests non paramétriques |
| Ordinale | score de douleur 0–10, stade | médiane, quartiles, fréquences | tests de rangs (Mann-Whitney, Kruskal-Wallis, Spearman) |
| Nominale (catégorielle) | génotype, sexe, groupe sanguin | effectifs, proportions | khi-deux, test exact de Fisher |
| Binaire | malade / non malade, 1 / 0 | proportion | Fisher, khi-deux, régression logistique |
| Temps jusqu'à un événement | survie, délai de rechute | courbe de Kaplan-Meier, médiane de survie | log-rank, modèle de Cox |

Pour les variables quantitatives, on distingue l'**échelle d'intervalle** (le zéro est
arbitraire : température en °C) et l'**échelle de rapport** (le zéro signifie l'absence :
masse, concentration). Les rapports, le coefficient de variation et les moyennes
géométriques n'ont de sens que sur une échelle de rapport.

Les **données censurées** (sujet perdu de vue ou vivant à la fin de l'étude) ne donnent
qu'une borne inférieure du temps de survie ; elles exigent des méthodes de survie, jamais
une moyenne des temps observés.

Dans Variance, le type de variable se traduit par le type de table : **Un facteur** (une
variable de groupement, chaque colonne est un groupe), **XY** (une variable X et une ou
plusieurs Y), **Deux facteurs** (deux variables de groupement, lignes × colonnes),
**Contingence** (effectifs croisant groupes et issues), **Survie** (temps et code
d'événement 1 = événement, 0 = censuré), **Proportions** (catégories d'un tout),
**Variables multiples** (une ligne par individu, une colonne par variable, catégorielles
comprises) et **Imbriqué** (sous-colonnes emboîtées dans des groupes). Les analyses proposées
par le menu **Analyser** dépendent du type de la table active.

## Statistiques descriptives

Les statistiques descriptives résument un échantillon par sa position, sa dispersion et
sa forme. Dans Variance, elles sont calculées par **Analyse › Décrire et explorer › Statistiques descriptives** (tables Un facteur, XY, Deux facteurs, Imbriqué et Variables
multiples) et, pour une liste de valeurs collée, par **Outils › Calculateurs…** › « Statistiques
descriptives ». Seules les valeurs numériques finies sont utilisées : cellules vides, textes
et valeurs exclues sont ignorés. Les détails de l'analyse (options, lignes de résultats)
sont donnés au chapitre « Décrire et explorer » ; voici les définitions exactes.

### Position

```
Moyenne          m = (x₁ + x₂ + … + xₙ) / n
Médiane          x₍(n+1)/2₎ si n est impair ;
                 (x₍n/2₎ + x₍n/2+1₎) / 2 si n est pair
```

Les **percentiles** (quartiles compris) ont plusieurs définitions dans la littérature ;
Hyndman et Fan (1996) en recensent neuf, qui donnent des résultats différents sur de petits
échantillons. Variance utilise la méthode « (n + 1)p », dite type 6 de Hyndman et Fan (ou
méthode NIST), la plus répandue dans les logiciels de biostatistique :

```
h = (n + 1) × p              p = 0,25 pour Q1, 0,75 pour Q3, 0,10, 0,90…
si h ≤ 1 :   Pp = x₍₁₎
si h ≥ n :   Pp = x₍ₙ₎
sinon :      Pp = x₍k₎ + (h − k) × (x₍k+1₎ − x₍k₎)    avec k = partie entière de h
```

Pour p = 0,5 cette définition redonne la médiane. Un tableur utilise souvent une autre
définition (type 7, h = (n − 1)p + 1) : les quartiles peuvent donc différer légèrement de
ceux de Variance sans qu'aucun ne soit faux.

### Dispersion

```
Étendue (Range)        x₍ₙ₎ − x₍₁₎
Variance               s² = Σ (xᵢ − m)² / (n − 1)
Écart-type (SD)        s = √s²
Erreur standard (SEM)  SEM = s / √n
Coefficient de         CV = s / m          (affiché en %, × 100)
  variation
Écart interquartile    IQR = Q3 − Q1
MAD                    médiane des |xᵢ − médiane|
```

Le dénominateur n − 1 (et non n) rend s² sans biais pour σ² : la moyenne m étant calculée
sur les mêmes données, il ne reste que n − 1 écarts indépendants (degrés de liberté). Il
faut au moins deux valeurs pour calculer un SD.

Points d'attention :

- Variance affiche « Std. Deviation » (SD) et « Standard error of the mean » (SEM), mais pas la
  variance, qui est simplement SD².
- Le **SEM** n'est pas une mesure de dispersion des données : il mesure la précision de la
  moyenne. Il sert à construire l'intervalle de confiance de la moyenne.
- Le **CV** (« Coefficient of variation (%) ») n'a de sens que pour des valeurs
  positives sur une échelle de rapport ; il est négatif si la moyenne l'est.
- L'**IQR** n'est pas une ligne des résultats : il se déduit des lignes « 25%
  Percentile » et « 75% Percentile ».
- La **MAD** affichée (« Median absolute deviation ») est la médiane des écarts absolus à
  la médiane, **non mise à l'échelle**. Pour estimer σ de façon robuste quand les données
  sont normales, multipliez-la par 1,4826 (= 1/Φ⁻¹(0,75)).

### Forme : asymétrie et aplatissement

Variance calcule les coefficients ajustés G1 et G2 (Joanes et Gill, 1998), ceux de la
plupart des logiciels de statistique et des tableurs :

```
zᵢ = (xᵢ − m) / s
Asymétrie (Skewness)      G1 = n / ((n − 1)(n − 2)) × Σ zᵢ³                  (n ≥ 3)
Aplatissement (Kurtosis)  G2 = n(n + 1) / ((n − 1)(n − 2)(n − 3)) × Σ zᵢ⁴
                               − 3(n − 1)² / ((n − 2)(n − 3))                  (n ≥ 4)
```

G1 vaut 0 pour une distribution symétrique ; il est positif quand la queue droite est la
plus longue (cas typique des concentrations, des temps, des comptages). G2 est
l'aplatissement **en excès** : 0 pour une loi normale, positif pour une loi à queues plus
épaisses (plus de valeurs extrêmes), négatif pour une loi plus « plate ». Sur de petits
échantillons ces deux coefficients sont très imprécis : ne les interprétez qu'avec
prudence en dessous de quelques dizaines de valeurs.

### Moyennes géométrique, harmonique et quadratique

```
Moyenne géométrique         GM = exp( moyenne des ln xᵢ )          (tous xᵢ > 0)
Facteur d'écart-type        GSD = exp( SD des ln xᵢ )
  géométrique
Moyenne harmonique          H = 1 / ( moyenne des 1/xᵢ )           (tous xᵢ > 0)
Moyenne quadratique         Q = √( moyenne des xᵢ² )
```

La **moyenne géométrique** est la moyenne adaptée aux données lognormales (concentrations,
titres, rapports) : elle est la moyenne calculée sur l'échelle logarithmique, ramenée à
l'échelle d'origine. Le **facteur d'écart-type géométrique** (« Geometric SD factor ») est
sans unité et s'utilise par multiplication et division : pour des données lognormales,
environ 68 % des valeurs sont comprises entre GM/GSD et GM × GSD. Si une valeur est nulle
ou négative, ces grandeurs (et la moyenne harmonique) ne sont pas calculées et la cellule
reste vide. Pour toutes données positives non constantes, H < GM < m.

### Intervalles de confiance affichés par Statistiques descriptives

```
IC de la moyenne        m ± t(1 − α/2 ; n − 1) × SEM
IC de la moyenne        exp( IC de la moyenne des ln xᵢ )
  géométrique
IC de la moyenne        1 / bornes de l'IC de la moyenne des 1/xᵢ (bornes inversées ;
  harmonique              non calculé si la borne inférieure de cet IC est ≤ 0)
IC de la moyenne        √ des bornes de l'IC de la moyenne des xᵢ² (borne basse ≥ 0)
  quadratique
```

L'IC de la **médiane** est non paramétrique, fondé sur les statistiques d'ordre. Le nombre
de valeurs inférieures à la médiane de la population suit une loi binomiale B(n ; 1/2).
Variance cherche le plus grand rang l tel que P(B ≤ l − 1) ≤ α/2, avec B ~ B(n ; 1/2) :

```
IC de la médiane   [ x₍l₎ ; x₍n−l+1₎ ]
Niveau réel        1 − 2 × P(B ≤ l − 1)        (≥ niveau demandé)
```

Comme la loi binomiale est discrète, le niveau réel dépasse en général le niveau demandé ;
Variance l'affiche (« Actual confidence level of median CI (%) »). Si aucun rang ne
convient (n ≤ 5 pour 95 %), l'intervalle est [x₍₁₎ ; x₍ₙ₎] et son niveau réel, 1 − 2 × 0,5ⁿ,
est alors **inférieur** au niveau demandé (93,75 % pour n = 5).

### Exemple travaillé : la colonne « Wild type »

Dans la fenêtre Démarrer, choisissez une table **Un facteur**, puis « Exemple » › **Deux groupes (test t)**. La colonne « Wild type » contient 12
valeurs ; triées :

```
4.432  4.836  5.128  5.206  5.235  5.238  5.303  5.348  5.378  5.584  5.605  5.718
```

Calcul à la main :

```
n = 12        Σx = 63,011        m = 63,011 / 12 = 5,25092
Σ(x − m)² = 1,343101             s² = 1,343101 / 11 = 0,122100
s = 0,34943                      SEM = 0,34943 / √12 = 0,10087
Médiane = (x₍₆₎ + x₍₇₎)/2 = (5,238 + 5,303)/2 = 5,2705
Q1 : h = 13 × 0,25 = 3,25  →  5,128 + 0,25 × (5,206 − 5,128) = 5,1475
Q3 : h = 13 × 0,75 = 9,75  →  5,378 + 0,75 × (5,584 − 5,378) = 5,5325
P10 : h = 1,3              →  4,432 + 0,3 × (4,836 − 4,432) = 4,5532
t(0,975 ; 11) = 2,20099
IC 95 % de la moyenne = 5,25092 ± 2,20099 × 0,10087 = 5,0289 à 5,4729
IC de la médiane : P(B ≤ 2) = 79/4096 = 0,0193 ≤ 0,025 mais P(B ≤ 3) = 0,0730
  → l = 3 → [x₍₃₎ ; x₍₁₀₎] = [5,128 ; 5,584], niveau réel 1 − 2 × 0,0193 = 96,14 %
CV = 0,34943 / 5,25092 = 6,655 %
MAD : écarts |x − 5,2705| triés, médiane des 6ᵉ et 7ᵉ = (0,1075 + 0,1425)/2 = 0,125
```

Variance donne les mêmes valeurs : moyenne 5.251, SD 0.3494, SEM 0.1009, IC 5.029 à 5.473,
CV 6.655 %, asymétrie −1.115, aplatissement 1.839, moyenne géométrique 5.24 (facteur 1.071),
moyenne harmonique 5.228, moyenne quadratique 5.262, MAD 0.125. Avec 4 chiffres
significatifs (réglage par défaut de « Chiffres significatifs », onglet
« Options »), les quartiles s'affichent 5.147, 5.271 et 5.532 : les valeurs exactes 5,1475,
5,2705 et 5,5325 tombent à mi-chemin et sont arrondies d'après leur représentation binaire ;
augmentez le nombre de chiffres pour les voir en entier. L'asymétrie négative (−1,12) vient
de la valeur 4,432, nettement plus basse que les autres : un exemple de valeur qui mérite
une vérification (voir la section sur les valeurs aberrantes) plutôt qu'une suppression.

> **Conseil** : décrivez des données à peu près symétriques par la moyenne et le SD, des
> données asymétriques par la médiane et les quartiles (ou par la moyenne géométrique et
> son facteur si elles sont lognormales). Indiquez toujours n.

## Lois de probabilité utilisées par les tests

Un test compare une statistique calculée sur les données à sa **loi sous l'hypothèse
nulle** ; un intervalle de confiance utilise les quantiles d'une loi. Les lois suivantes
reviennent dans tout le tutoriel :

| Loi | Paramètres | Moyenne | Variance | Utilisée dans Variance par |
|---|---|---|---|---|
| Normale N(μ ; σ²) | μ, σ > 0 | μ | σ² | approximations z (Mann-Whitney, Wilcoxon, Dunn), IC de Wilson, IC de r (z de Fisher), QQ plots, simulations |
| Lognormale | μ et σ de ln X | exp(μ + σ²/2) | (exp(σ²) − 1) exp(2μ + σ²) | options « Lognormal » des tests t et de l'ANOVA (calculs sur log10), moyenne géométrique |
| t de Student t(ν) | ν degrés de liberté | 0 (ν > 1) | ν/(ν − 2) (ν > 2) | tests t, IC de moyennes et de différences, test de r, comparaisons multiples, Grubbs, ROUT |
| Khi-deux χ²(ν) | ν | ν | 2ν | khi-deux, Kruskal-Wallis, Friedman, log-rank, Bartlett, D'Agostino-Pearson, rapports de vraisemblance |
| F(ν₁ ; ν₂) | ν₁, ν₂ | ν₂/(ν₂ − 2) (ν₂ > 2) | voir les manuels | ANOVA, test F des variances, Brown-Forsythe, Welch, F de la somme des carrés supplémentaire |
| Binomiale B(n ; π) | n, π | nπ | nπ(1 − π) | test binomial, IC de la médiane, IC de Clopper-Pearson (via la loi bêta) |
| Poisson P(λ) | λ > 0 | λ | λ | comptages : régressions de Poisson, erreur « Poisson » des simulations |
| Binomiale négative NB(μ ; θ) | μ > 0, θ > 0 | μ | μ + μ²/θ | comptages surdispersés : régression binomiale négative |
| Hypergéométrique | N, K, n | nK/N | n(K/N)(1 − K/N)(N − n)/(N − 1) | test exact de Fisher |

Leurs définitions :

```
Normale          densité f(x) = exp(−(x − μ)² / (2σ²)) / (σ √(2π))
Lognormale       X est lognormale si ln X ~ N(μ ; σ²) ; médiane = exp(μ)
t de Student     T = Z / √(V/ν)  avec Z ~ N(0 ; 1), V ~ χ²(ν) indépendantes
Khi-deux         V = Z₁² + … + Z_ν²  (somme de ν carrés de normales centrées réduites)
F                F = (V₁/ν₁) / (V₂/ν₂)  avec V₁ ~ χ²(ν₁), V₂ ~ χ²(ν₂) indépendantes
Binomiale        P(X = k) = C(n, k) π^k (1 − π)^(n − k)          k = 0 … n
Poisson          P(X = k) = e^(−λ) λ^k / k!                     k = 0, 1, 2…
Hypergéométrique P(X = k) = C(K, k) C(N − K, n − k) / C(N, n)
                 (k succès parmi n tirages sans remise dans N objets dont K succès)
```

Quand ν augmente, t(ν) tend vers N(0 ; 1) ; ses queues plus épaisses traduisent
l'incertitude supplémentaire due à l'estimation de σ par s. Variance calcule les
fonctions de répartition par les fonctions bêta et gamma incomplètes régularisées, et
calcule directement la probabilité de la queue supérieure (au lieu de 1 − F(x)), ce qui
garde toute leur précision relative aux très petits P.

Quelques valeurs critiques (bilatérales à 5 %, sauf χ² et F, à droite à 5 %) :

| Loi | Valeur critique |
|---|---|
| z | 1,960 (2,576 à 1 %) |
| t, ν = 2 / 5 / 9 / 11 / 20 / 30 / 100 | 4,303 / 2,571 / 2,262 / 2,201 / 2,086 / 2,042 / 1,984 |
| χ², ν = 1 / 2 | 3,841 / 5,991 |
| F, ν₁ = 2, ν₂ = 21 | 3,467 |

> **Conseil** : **Outils › Calculateurs…** calcule une valeur P à partir d'une statistique
> (« Valeur P d’une statistique » : t, F, χ², z ou r avec ses degrés de liberté) et les
> valeurs critiques de z, t, χ² et F pour un α donné (« Valeurs critiques »).

## Intervalles de confiance

### Définition et interprétation

Un intervalle de confiance (IC) à 95 % est le résultat d'une **procédure** qui, appliquée à
un grand nombre d'échantillons tirés de la même population, produirait des intervalles
contenant le vrai paramètre dans 95 % des cas, si les hypothèses du calcul sont vraies.
Pour un intervalle donné, le paramètre est dedans ou n'y est pas ; « 95 % » qualifie la
méthode, pas cet intervalle particulier.

Ce qu'un IC à 95 % n'est pas :

- il ne contient pas 95 % des valeurs individuelles (c'est le rôle d'un intervalle de
  prédiction ou de tolérance, bien plus large) ;
- il ne donne pas, au sens strict, une probabilité de 95 % que le paramètre s'y trouve
  (cette lecture est celle d'un intervalle de crédibilité bayésien) ;
- il ne tient compte que de l'erreur d'échantillonnage : un biais (sélection, mesure,
  confusion) le laisse étroit mais faux.

La largeur d'un IC dépend de la dispersion des données, de n (elle varie comme 1/√n : il
faut environ quatre fois plus de données pour la diviser par deux) et du niveau choisi.
Dans Variance, le niveau se règle par « Niveau de confiance (%) » (onglet « Options », 95 %
par défaut, de 50 à 99,99 %). Les IC affichés sont **bilatéraux** ; dans les tests t, l'IC
reste bilatéral même si l'on choisit un P unilatéral.

Un IC à 95 % d'une différence exclut 0 exactement quand le test bilatéral correspondant
donne P < 0,05, **si les deux sont calculés par la même méthode** (par exemple le test t
et l'IC t). Ce n'est plus exact quand l'IC et le test reposent sur des méthodes
différentes (P de Mann-Whitney et IC de Hodges-Lehmann, P exact de Fisher et IC d'un
risque relatif…).

### IC d'une moyenne

```
IC = m ± t(1 − α/2 ; n − 1) × s / √n
```

Il suppose des observations indépendantes et, pour de petits n, une population à peu près
normale. Pour n = 12, s = 0,349 et 95 % : t = 2,201, demi-largeur 0,222 (voir l'exemple
« Wild type »). **Outils › Calculateurs…** › « IC d’une moyenne » le calcule à partir de la
moyenne, du SD et de n (lignes « ES », « IC à 95 % », « Marge d’erreur »).

### IC d'une proportion

Pour x succès sur n essais (p = x/n), Variance propose trois méthodes ; z = Φ⁻¹(1 − α/2)
(1,960 pour 95 %) :

```
Wilson score (sans correction de continuité)
  centre       = (p + z²/(2n)) / (1 + z²/n)
  demi-largeur = z / (1 + z²/n) × √( p(1 − p)/n + z²/(4n²) )
  IC           = centre ± demi-largeur, borné à [0 ; 1]

Clopper-Pearson (« exact »)
  borne basse  = quantile α/2 de la loi Bêta(x ; n − x + 1)       (0 si x = 0)
  borne haute  = quantile 1 − α/2 de la loi Bêta(x + 1 ; n − x)   (1 si x = n)

Wald
  IC           = p ± z √( p(1 − p)/n ), borné à [0 ; 1]
```

L'intervalle de **Wilson** (1927) est celui que recommandent Brown, Cai et DasGupta
(2001) : sa couverture reste proche du niveau annoncé même
pour de petits n ou des proportions proches de 0 ou de 1. **Clopper-Pearson** garantit une
couverture au moins égale au niveau annoncé, au prix d'intervalles plus larges
(conservateurs). **Wald** couvre mal quand n est petit ou p extrême, et se réduit même à un
point quand x = 0 ou x = n : il n'est proposé que pour comparaison.

Où ces méthodes sont utilisées : **Tests sur une table de contingence**, liste « Méthode pour les
proportions » (« Score de Wilson (recommandé) », « Clopper-Pearson (exact) », « Wald »)
pour la sensibilité, la spécificité et les valeurs prédictives d'une table 2 × 2 ; **Courbe
ROC** (« Score de Wilson » ou « Clopper-Pearson ») ; **Part du total** (option
« Calculer les intervalles de confiance binomiaux (totaux des colonnes) », méthode de Wilson) ; la proportion
de simulations qui remplissent le critère dans **Simulation de Monte-Carlo** (Wilson) ; **Outils › Calculateurs…** › « IC d’une
proportion », qui affiche les trois.

Exemple (table d'exemple **Contingence** « Traitement et issue (2×2) ») : 15 malades
sur 100 sujets traités, p = 0,15.

```
z² = 3,8415
centre       = (0,15 + 3,8415/200) / (1 + 3,8415/100) = 0,169207 / 1,038415 = 0,16295
demi-largeur = (1,95996 / 1,038415) × √(0,15 × 0,85/100 + 3,8415/40000)
             = 1,88746 × √0,00137104 = 1,88746 × 0,037028 = 0,06989
Wilson           : 0,0931 à 0,2328
Clopper-Pearson  : 0,0865 à 0,2353
Wald             : 0,0800 à 0,2200
```

Avec 0 succès sur 20, Wald donne l'absurde « 0 à 0 », Wilson 0 à 0,161 et Clopper-Pearson
0 à 0,168.

## Tests d'hypothèse et valeur P

### Hypothèse nulle et statistique de test

Un test d'hypothèse part d'une **hypothèse nulle** H0, le plus souvent l'absence d'effet
(les moyennes des populations sont égales, la proportion vaut 0,5, deux variables sont
indépendantes), et d'une **hypothèse alternative** H1 (les moyennes diffèrent). Il calcule
une **statistique de test** (t, F, χ², U, z…) qui mesure l'écart entre les données et H0
en unités de son incertitude, et dont la loi est connue quand H0 et les conditions du test
sont vraies.

### Définition exacte de la valeur P

**La valeur P est la probabilité, calculée en supposant que H0 est vraie (ainsi que toutes
les hypothèses du modèle : indépendance, forme des lois…), d'obtenir une statistique de
test au moins aussi éloignée de H0 que celle observée, dans la ou les directions prévues
par H1.**

Conséquences directes :

- P n'est **pas** la probabilité que H0 soit vraie, ni la probabilité que le résultat soit
  dû au hasard ; ces probabilités demanderaient de connaître la probabilité a priori de
  H0 (approche bayésienne).
- 1 − P n'est pas la probabilité que l'effet soit réel ni que l'expérience se reproduise.
- Un P petit signifie que les données seraient surprenantes si H0 était vraie : soit H0 est
  fausse, soit un événement rare s'est produit, soit une hypothèse du test est violée.
- P dépend à la fois de la taille de l'effet et de n : un effet minuscule devient
  « significatif » avec un très grand n, un effet important peut ne pas l'être avec un
  petit n.
- Sous H0 (pour un test continu dont les conditions sont remplies), P suit une loi
  uniforme entre 0 et 1 : sous H0, un P de 0,04 n'est pas plus « rare » qu'un P de 0,73.

### Test unilatéral ou bilatéral

Un P **bilatéral** compte les écarts aussi extrêmes dans les deux directions ; un P
**unilatéral** n'en compte qu'une. Dans Variance, la liste « Valeur P » (onglet
« Options ») propose « Bilatéral », « Unilatéral (second groupe supérieur) » et « Unilatéral
(second groupe inférieur) ». Le P bilatéral est calculé comme deux fois la plus petite des
deux probabilités de queue, plafonné à 1 :

```
P bilatéral = min( 1 ; 2 × min( P(T ≥ t_obs) ; P(T ≤ t_obs) ) )
```

Pour une loi symétrique (t, z), c'est deux fois le P unilatéral dans la direction
observée. Les tests exacts discrets bilatéraux font autrement : le test exact de Fisher et
le test binomial additionnent les probabilités de toutes les issues **pas plus probables**
que l'issue observée. Les tests F et χ² n'utilisent que la queue droite de leur loi mais
détectent des écarts dans toutes les directions.

Un test unilatéral n'est justifié que si la direction a été fixée **avant** de voir les
données et si un effet dans l'autre direction, même grand, aurait été traité comme une
absence d'effet. Dans le doute, utilisez un test bilatéral.

### Seuil α, signification statistique et décision

Le seuil **α** (« Seuil de signification (alpha) », 0,05 par défaut) est fixé à l'avance. Si
P < α, le résultat est dit « statistiquement significatif » et H0 est rejetée ; sinon, on
ne peut pas la rejeter, ce qui **ne prouve pas** qu'elle soit vraie. Les lignes du type
« Difference significant at α = 0.05 » des résultats de Variance comparent le P exact
(non arrondi) à α et répondent « Yes » ou « No ».

|  | H0 vraie | H0 fausse |
|---|---|---|
| P < α (H0 rejetée) | erreur de type I (faux positif), probabilité α | décision correcte, probabilité 1 − β (puissance) |
| P ≥ α (H0 conservée) | décision correcte, probabilité 1 − α | erreur de type II (faux négatif), probabilité β |

La **puissance** (1 − β) est la probabilité de détecter un effet d'une taille donnée ; elle
augmente avec la taille de l'effet, avec n et avec α, et diminue quand la variabilité
augmente.

> **Attention** : le résumé en astérisques (« Significance code ») utilise des seuils fixes,
> indépendants de α : `ns` pour P ≥ 0,05, `*` pour P < 0,05, `**` pour P < 0,01, `***`
> pour P < 0,001 et `****` pour P < 0,0001 (ce dernier seulement dans les styles Standard
> et Detailed). Si vous choisissez α = 0,01, un P de 0,03 reçoit « No » dans la ligne de
> décision mais garde son astérisque.

### Taille de l'effet

Un test répond à « l'effet est-il distinct de zéro ? » ; il ne dit pas s'il est grand.
Rapportez toujours la **taille de l'effet avec son IC**, dans les unités des données
quand c'est possible. Ce que Variance affiche :

| Analyse | Taille d'effet |
|---|---|
| Tests t | différence des moyennes (± SEM) et son IC ; « R squared (eta squared) » = t²/(t² + ddl) ; d de Cohen et g de Hedges avec un IC approché (données normales) ; rapport des moyennes géométriques (option lognormale) |
| Mann-Whitney, Wilcoxon | différence des médianes ; estimateur de Hodges-Lehmann et son IC |
| ANOVA | « R squared » (part de la variance expliquée) ; différences de moyennes et leurs IC dans les comparaisons multiples |
| Corrélation, régression | r, r², pente et leurs IC |
| Tables 2 × 2 | risque relatif, différence de risques, NNT, odds ratio, sensibilité, spécificité, avec IC |
| Survie | médianes de survie, hazard ratio et IC |
| ROC | aire sous la courbe et IC |

La différence standardisée de Cohen, d = (m₂ − m₁)/s_poolé, n'est pas affichée ; pour deux
groupes indépendants, elle se déduit du t non apparié : d = t × √(1/n₁ + 1/n₂). Les repères
« petit, moyen, grand » (0,2 ; 0,5 ; 0,8) proposés par Cohen sont génériques : l'importance
d'un effet se juge d'abord dans son contexte biologique ou clinique.

### Exemple travaillé : un test t sur l'exemple « Deux groupes (test t) »

Sur la table d'exemple (Wild type, n = 12 ; Knock-out, n = 10), lancez **Analyse › Comparer des groupes › Comparaisons de deux groupes** avec les options par défaut (non apparié,
test paramétrique, mêmes SD, bilatéral).

```
m_A = 5,25092   s_A = 0,34943   n_A = 12
m_B = 6,52760   s_B = 0,57837   n_B = 10
Variance poolée      s_p² = (11 × 0,122100 + 9 × 0,334513) / 20 = 0,217686
SE de la différence  √(0,217686 × (1/12 + 1/10)) = 0,19977
Différence B − A     1,27668
t = 1,27668 / 0,19977 = 6,391          ddl = 12 + 10 − 2 = 20
P bilatéral = 2 × P(T₂₀ ≥ 6,391) = 3,1 × 10⁻⁶
IC 95 % = 1,27668 ± 2,08596 × 0,19977 = 0,860 à 1,693
R² = 6,391² / (6,391² + 20) = 0,671      d de Cohen = 6,391 × √(1/12 + 1/10) = 2,74
```

Variance affiche « P value » `<0.0001`, « Significance code » `****`, « t » 6.391 avec
« df » 20, la différence 1.277 et son erreur standard 0.1998, l'IC 0.86 to 1.693 et
« R squared (eta squared) » 0.6713. Lecture : si les deux populations avaient la même moyenne, des échantillons de
cette taille montreraient une différence au moins aussi grande (dans un sens ou dans
l'autre) avec une probabilité d'environ 3 sur un million ; l'IC indique que la vraie
différence est vraisemblablement comprise entre 0,86 et 1,69 unité.

## Comparaisons multiples

### Le problème

Chaque test réalisé au seuil α a une probabilité α de donner un faux positif quand H0 est
vraie. Avec m tests indépendants dont toutes les hypothèses nulles sont vraies, la
probabilité d'au moins un faux positif, le **taux d'erreur par famille** (FWER,
*familywise error rate*), vaut :

```
FWER = 1 − (1 − α)^m
```

| Nombre de tests m | 1 | 3 | 6 | 10 | 20 | 45 | 100 |
|---|---|---|---|---|---|---|---|
| FWER (α = 0,05) | 0,05 | 0,14 | 0,26 | 0,40 | 0,64 | 0,90 | 0,99 |

Comparer 10 groupes deux à deux, c'est 45 comparaisons : sans correction, au moins un faux
positif est presque certain. Avant toute correction, définissez la **famille** : l'ensemble
des comparaisons qui répondent à une même question et dont les conclusions seront lues
ensemble. Deux stratégies existent : contrôler le FWER (la probabilité d'au moins une
fausse conclusion) ou contrôler le **taux de fausses découvertes** (FDR, la proportion
attendue de fausses découvertes parmi les résultats déclarés positifs), moins strict et
adapté aux grands nombres de tests.

Une **P ajustée** (« Adjusted P Value ») est le plus petit FWER α auquel la comparaison
serait déclarée significative avec la procédure choisie ; une **valeur q** (« q value »)
est le plus petit FDR auquel elle serait une découverte. On les compare directement à α
ou à Q.

### Contrôle du FWER

Avec m P bruts triés P₍₁₎ ≤ P₍₂₎ ≤ … ≤ P₍ₘ₎, Variance calcule :

```
Bonferroni    P_adj = min(1 ; m × P)
Šidák         P_adj = 1 − (1 − P)^m
Holm          P_adj₍ᵢ₎ = max sur j ≤ i de  min(1 ; (m − j + 1) × P₍ⱼ₎)
Holm-Šidák    P_adj₍ᵢ₎ = max sur j ≤ i de  1 − (1 − P₍ⱼ₎)^(m − j + 1)
```

Seuils équivalents : Bonferroni déclare significatif tout P ≤ α/m ; Šidák tout P ≤ 1 −
(1 − α)^(1/m) (0,00512 au lieu de 0,005 pour m = 10). Holm est une procédure **descendante** :
P₍₁₎ est comparé à α/m, P₍₂₎ à α/(m − 1)… et l'on s'arrête au premier P non significatif ;
elle contrôle le FWER comme Bonferroni mais rejette au moins autant d'hypothèses. Bonferroni
et Holm sont valides quelle que soit la dépendance entre les tests ; Šidák et Holm-Šidák
supposent des tests indépendants (ou positivement dépendants) et sont alors un peu plus
puissants.

Après une ANOVA, des procédures propres aux comparaisons de moyennes utilisent la
dépendance connue entre les comparaisons : **Tukey** (toutes les paires, loi de l'étendue
studentisée, version de Tukey-Kramer si les n diffèrent), **Dunnett** (chaque groupe
contre un témoin), **Games-Howell** et **Dunnett T3** (SD inégaux). **LSD de Fisher** ne
corrige rien ; **Newman-Keuls** ne contrôle pas le FWER et n'est proposé que pour
compatibilité. Elles sont décrites au chapitre « Comparer des groupes ».

### Contrôle du taux de fausses découvertes

Si V est le nombre de fausses découvertes parmi R découvertes, FDR = E[V/R] (avec V/R = 0
si R = 0). Avec Q le FDR visé :

```
Benjamini-Hochberg (BH)
  q₍ᵢ₎ = min sur j ≥ i de  min(1 ; m × P₍ⱼ₎ / j)
  découvertes : q ≤ Q  (soit le plus grand k tel que P₍ₖ₎ ≤ k Q / m, et tous les rangs ≤ k)

Benjamini-Yekutieli (BY)
  c(m) = 1 + 1/2 + 1/3 + … + 1/m
  q₍ᵢ₎ = min sur j ≥ i de  min(1 ; c(m) × m × P₍ⱼ₎ / j)

Deux étapes de Benjamini, Krieger et Yekutieli (BKY)
  Q' = Q / (1 + Q)
  étape 1 : procédure BH au niveau Q'  →  r₁ découvertes
            r₁ = 0 : aucune découverte ; r₁ = m : tout est découverte
  étape 2 : m̂₀ = m − r₁ (estimation du nombre d'hypothèses nulles vraies) ;
            découvertes = rangs 1 … k, k le plus grand tel que P₍ₖ₎ ≤ k Q' / m̂₀
  q (BKY) = plus petit Q auquel l'hypothèse est une découverte
            (Variance le calcule par dichotomie)
```

BH contrôle le FDR pour des tests indépendants ou positivement dépendants ; BY le contrôle
pour toute structure de dépendance, au prix d'une forte perte de puissance ; BKY est une
procédure **adaptative** : en estimant le nombre d'hypothèses nulles vraies, elle gagne de
la puissance quand beaucoup d'effets sont réels (validité démontrée pour des tests
indépendants). Ses valeurs q peuvent être inférieures au P brut.

### Exemple travaillé : une pile de dix P

Entrez ces dix P dans une colonne d'une table **Un facteur** et lancez **Analyse › Décrire et explorer › Valeurs P multiples (FDR)** (« Approche », « Q du FDR ou alpha
souhaité (%) » = 5). Résultats de Variance pour chaque méthode :

| P brut | Bonferroni | Šidák | Holm | Holm-Šidák | BH (q) | BY (q) | BKY (q) |
|---|---|---|---|---|---|---|---|
| 0,0008 | 0,0080 | 0,0080 | 0,0080 | 0,0080 | 0,0080 | 0,0234 | 0,0081 |
| 0,0040 | 0,0400 | 0,0393 | 0,0360 | 0,0354 | 0,0200 | 0,0586 | 0,0183 |
| 0,0090 | 0,0900 | 0,0864 | 0,0720 | 0,0698 | 0,0300 | 0,0879 | 0,0246 |
| 0,0150 | 0,1500 | 0,1403 | 0,1050 | 0,1004 | 0,0375 | 0,1098 | 0,0309 |
| 0,0210 | 0,2100 | 0,1912 | 0,1260 | 0,1196 | 0,0420 | 0,1230 | 0,0309 |
| 0,0320 | 0,3200 | 0,2776 | 0,1600 | 0,1501 | 0,0533 | 0,1562 | 0,0388 |
| 0,0430 | 0,4300 | 0,3557 | 0,1720 | 0,1612 | 0,0614 | 0,1799 | 0,0390 |
| 0,1200 | 1 | 0,7215 | 0,3600 | 0,3185 | 0,1500 | 0,4393 | 0,0638 |
| 0,3800 | 1 | 0,9916 | 0,7600 | 0,6156 | 0,4222 | 1 | 0,1450 |
| 0,7400 | 1 | 1,0000 | 0,7600 | 0,7400 | 0,7400 | 1 | 0,1765 |
| **≤ 0,05** | **2** | **2** | **2** | **2** | **5** | **1** | **7** |

Vérifications à la main : Holm pour le 2ᵉ P, max(10 × 0,0008 ; 9 × 0,004) = 0,036 ; BH
pour le 5ᵉ, min(10 × 0,021/5 ; 10 × 0,032/6 ; 10 × 0,043/7 ; …) = min(0,042 ; 0,0533 ;
0,0614 ; …) = 0,042. BKY : Q' = 0,05/1,05 = 0,047619 ; à l'étape 1, le 5ᵉ P (0,021 ≤ 5 ×
0,0047619 = 0,0238) est le dernier sous son seuil, donc r₁ = 5 et m̂₀ = 5 ; à l'étape 2, les
seuils deviennent k × 0,047619/5 = k × 0,0095 : le 7ᵉ P (0,043 ≤ 0,0667) passe, le 8ᵉ
(0,12 > 0,0762) non, d'où 7 découvertes.

Le même ensemble de P donne 1 à 7 résultats « positifs » selon la question posée : FWER
(aucune fausse conclusion tolérée) ou FDR (une proportion contrôlée de fausses découvertes
acceptée).

### Où Variance propose ces corrections

| Analyse | Corrections proposées |
|---|---|
| ANOVA à un facteur, ANOVA emboîtée à un facteur (onglet « Comparaisons multiples », liste « Test ») | Tukey, Šídák, Bonferroni, Holm-Šídák, Dunnett, LSD de Fisher, Newman-Keuls, Games-Howell, Dunnett T3, FDR (BKY, BH, BY) |
| Kruskal-Wallis et Friedman (test de Dunn) | Bonferroni, Šídák, Holm-Šídák, FDR (BKY, BH, BY), aucune (« LSD de Fisher (sans correction) ») |
| ANOVA à deux facteurs | Tukey, Šídák, Bonferroni, Holm-Šídák, LSD de Fisher, FDR (BKY, BH) ; famille par ligne ou unique (« Famille ») |
| Tests t ligne par ligne | FDR (BKY, BH, BY), Holm-Šídák, Šídák-Bonferroni, Bonferroni-Dunn, aucune |
| Courbes de survie (Kaplan-Meier), comparaisons des courbes deux à deux | Bonferroni, Holm-Šídák, FDR (BKY), aucune |
| Valeurs P multiples (FDR) | FDR (BKY, BH, BY), Bonferroni, Šídák, Holm, Holm-Šídák |

> **Attention** : après Kruskal-Wallis ou Friedman, les choix de la liste « Test » qui ne
> s'appliquent pas aux rangs (Tukey, Dunnett, Newman-Keuls, Games-Howell, Dunnett T3)
> donnent la correction de Bonferroni habituelle du test de Dunn ; le titre du tableau
> indique la correction appliquée (par exemple « Dunn's multiple comparisons test
> (Bonferroni-Dunn) »).

Exemple sur la table d'exemple **Trois groupes (ANOVA à un facteur)** : la comparaison Control
vs. Treated A a un P brut de 3,5 × 10⁻⁵ ; sa P ajustée vaut 1,00 × 10⁻⁴ avec Tukey et
1,05 × 10⁻⁴ (= 3 × 3,5 × 10⁻⁵) avec Bonferroni, et son IC à 95 % de la différence s'élargit
de −9,65 à −4,16 (LSD de Fisher, sans correction) à −10,23 à −3,58 (Tukey) et −10,34 à −3,47
(Bonferroni) : les **intervalles de confiance simultanés** tiennent eux aussi compte de la
multiplicité.

Conseils de choix :

- décidez de la famille et de la méthode **avant** de voir les résultats ;
- peu de comparaisons planifiées : Bonferroni, Šidák ou Holm-Šidák ;
- toutes les paires après une ANOVA : Tukey ; chaque groupe contre un témoin : Dunnett ;
- des dizaines ou des milliers de tests exploratoires (gènes, protéines, voxels) : FDR (BKY
  ou BH ; BY si la dépendance entre tests est forte et inconnue) ;
- indiquez toujours la méthode, la taille de la famille et le seuil (α ou Q).

## Hypothèses des tests et leur vérification

Tout test repose sur un modèle. Si ses hypothèses sont fausses, le P et les IC peuvent être
faux, dans un sens ou dans l'autre. Trois hypothèses reviennent sans cesse.

### Indépendance

C'est la plus importante et la seule qu'aucun test ne peut vérifier : elle découle du
**plan d'expérience**. Les valeurs sont indépendantes si connaître l'une n'apprend rien
sur l'écart d'une autre à sa moyenne. Elle est violée par les mesures répétées sur un même
sujet, les réplicats techniques d'un même échantillon, les animaux d'une même portée ou
d'une même cage, les cellules d'une même boîte, les mesures successives dans le temps. La
solution n'est pas de les ignorer mais de les modéliser : plan apparié, mesures répétées,
données emboîtées (tables **Imbriqué**), ou moyenne par unité expérimentale.

### Normalité

Les tests paramétriques (t, ANOVA, régressions par moindres carrés) supposent que les
**résidus** (écarts de chaque valeur à la moyenne de son groupe, ou à la courbe) suivent une
loi normale. Ils sont assez **robustes** aux écarts modérés, surtout avec des groupes de
tailles égales et des n de quelques dizaines (théorème central limite), mais pas à une
forte asymétrie ou à des valeurs extrêmes avec de petits n.

Variance propose quatre tests de normalité dans **Analyse › Décrire et explorer › Tests de normalité** ; l'onglet « Residuals » des tests t paramétriques et
de l'ANOVA à un facteur applique les trois premiers aux résidus :

| Test | Statistique | n requis | Calcul du P |
|---|---|---|---|
| D'Agostino-Pearson omnibus | K² = z₁² + z₂² (asymétrie et aplatissement transformés en z) | ≥ 8 | χ² à 2 ddl |
| Anderson-Darling | A²* = A² × (1 + 0,75/n + 2,25/n²), moyenne et SD estimés | ≥ 8 | formules de D'Agostino et Stephens (1986) |
| Shapiro-Wilk | W | 3 à 5000 | algorithme AS R94 de Royston (1995) |
| Kolmogorov-Smirnov | D, distance maximale entre fonctions de répartition | ≥ 5 | approximation de Dallal-Wilkinson de la loi de Lilliefors ; affiché « >0.1000 » au-delà de 0,10 |

Dans chaque cas, H0 est « les données proviennent d'une loi normale » ; la ligne « Consistent with normality at α = 0.05 » répond « Yes » quand P dépasse α. Ce que ces tests ne
disent pas :

- « Passed » ne prouve pas la normalité : avec 5 à 10 valeurs, ils n'ont presque aucune
  puissance et laissent passer des lois très asymétriques ;
- avec des centaines de valeurs, ils rejettent des écarts minimes, sans conséquence pour un
  test t ;
- ils ne disent pas si l'écart est assez grave pour fausser l'analyse prévue ;
- appliqués aux données brutes de groupes de moyennes différentes, ils mélangent
  l'effet étudié et la forme de la loi : testez les résidus, ou chaque groupe séparément.

Le **QQ plot** est souvent plus informatif. Variance produit la table de sortie « QQ
plot » (valeurs observées triées en X, valeurs prédites par une loi normale de même moyenne
et même SD en Y) et, pour les résidus, « Residuals: QQ plot ». Les quantiles théoriques
utilisent les positions de Blom :

```
zᵢ = Φ⁻¹( (i − 0,375) / (n + 0,25) )        i = 1 … n (rang de la valeur triée)
valeur prédite = m + s × zᵢ                  (table « QQ plot »)
« Residuals: QQ plot » : résidu observé en X, zᵢ lui-même en Y
```

Des points alignés sur la droite sont compatibles avec une loi normale ; une courbure
régulière indique une asymétrie, une forme en S des queues trop épaisses ou trop fines,
quelques points isolés aux extrémités des valeurs extrêmes.

Pour des données **lognormales** (concentrations, titres, durées…), cochez « Loi log-normale » : les tests portent alors sur ln x (les valeurs nulles ou
négatives sont écartées). L'option « Calculer la vraisemblance relative des lois normale et
log-normale » compare les vraisemblances maximales des deux modèles, qui ont chacun deux
paramètres :

```
σ̂² = Σ (xᵢ − m)² / n            (et σ̂²_ln, m_ln sur les ln xᵢ)
ℓ_normale    = −(n/2) × (ln(2π σ̂²) + 1)
ℓ_lognormale = −(n/2) × (ln(2π σ̂²_ln) + 1) − Σ ln xᵢ
Probability of normal = e^ℓ_normale / (e^ℓ_normale + e^ℓ_lognormale)
```

Si les données sont lognormales, analysez-les sur l'échelle logarithmique : options
« Log-normale : test sur les logarithmes (rapport) » du test t, « Log-normale : ANOVA sur les logarithmes » de
l'ANOVA, ou **Analyse › Préparer les données › Transformation**.

### Égalité des variances

Le test t non apparié classique et l'ANOVA ordinaire supposent que les populations ont le
même SD ; avec des groupes de tailles très différentes, une inégalité des SD fausse
nettement les P. Variance affiche :

- dans le test t non apparié, « F test of the variances » : F = plus grande variance /
  plus petite variance, avec (n − 1) ddl pour chaque groupe, P bilatéral = 2 × P(F ≥ F_obs)
  plafonné à 1 ;
- dans l'ANOVA à un facteur, le test de **Brown-Forsythe** (une ANOVA sur les écarts
  absolus |x − médiane du groupe|, robuste à la non-normalité) et le test de **Bartlett** :

```
Bartlett :  χ² = [ (N − k) ln s_p² − Σ (nᵢ − 1) ln sᵢ² ] / C        ddl = k − 1
            C = 1 + ( Σ 1/(nᵢ − 1) − 1/(N − k) ) / (3(k − 1))
            s_p² = Σ (nᵢ − 1) sᵢ² / (N − k)
```

Bartlett est très sensible à la non-normalité ; Brown-Forsythe est préférable. Plutôt que de
choisir le test d'après un test préalable des variances (ce qui modifie les taux d'erreur),
choisissez d'emblée une méthode qui ne suppose pas l'égalité des SD quand elle est
douteuse : « Test t de Welch (ET inégaux) » pour le test t, « ET inégaux : ANOVA de Brown-Forsythe et de Welch » pour l'ANOVA, Games-Howell ou Dunnett T3 pour les
comparaisons multiples.

## Tests paramétriques et non paramétriques

Les tests **paramétriques** supposent une famille de lois (en général normale) et testent
ses paramètres (des moyennes). Les tests **non paramétriques** de Variance (Mann-Whitney,
Wilcoxon, Kruskal-Wallis, Friedman, Spearman, Dunn) remplacent les valeurs par leurs
**rangs** : ils ne supposent pas la normalité, mais supposent toujours l'indépendance des
observations (ou des paires).

Ce qu'ils testent : Mann-Whitney teste l'hypothèse que les deux distributions sont
identiques ; il est surtout sensible à la tendance d'un groupe à prendre des valeurs plus
grandes que l'autre (P(X > Y) ≠ 1/2). Ce n'est un test de **médianes** que si les deux
distributions ont la même forme et la même dispersion (simple décalage). De même pour
Kruskal-Wallis.

**Rangs et ex aequo.** Variance donne aux valeurs égales la moyenne des rangs qu'elles
occupent (rangs moyens) : 10, 20, 10, 30 reçoivent les rangs 1,5 ; 3 ; 1,5 ; 4. Les ex
aequo réduisent la variance de la statistique ; les formules sont corrigées par le terme
Σ(t³ − t), sommé sur les groupes de t valeurs égales :

```
Mann-Whitney (approximation normale)
  U_A = R_A − n_A(n_A + 1)/2          (R_A : somme des rangs du groupe A)
  z = (U_A − n_A n_B / 2) / √( n_A n_B / 12 × ( (N + 1) − Σ(t³ − t) / (N(N − 1)) ) )
Kruskal-Wallis
  H = [ 12 / (N(N + 1)) × Σ Rᵢ²/nᵢ − 3(N + 1) ] / [ 1 − Σ(t³ − t) / (N³ − N) ]
  P par la loi χ² à k − 1 ddl
```

**P exact ou approché.** Mann-Whitney donne un P **exact** (loi de U énumérée) quand il n'y
a aucun ex aequo et que chaque groupe a au plus 50 valeurs ; sinon il utilise
l'approximation normale ci-dessus, sans correction de continuité. Le test de Wilcoxon des
rangs signés est exact quand les différences prises en compte (au plus 50) ne comportent ni
ex aequo ni zéro. Par défaut, les différences nulles sont écartées avant le calcul ; avec
la méthode de Pratt (option « Wilcoxon : traiter les différences nulles par la méthode de Pratt »),
elles participent au classement puis sont retirées des sommes, et le P est alors approché.
Kruskal-Wallis et Friedman utilisent toujours l'approximation du χ² (« P value method » : « Approximate »).

Avantages et limites :

- avec des données normales, Mann-Whitney et Wilcoxon gardent environ 95 % de l'efficacité
  du test t (efficacité relative asymptotique 3/π) ; avec des queues épaisses, ils peuvent
  être bien plus puissants ;
- avec de très petits échantillons, ils ne peuvent pas atteindre de petits P : avec 3
  valeurs par groupe, le plus petit P bilatéral exact de Mann-Whitney est 2/20 = 0,10,
  jamais significatif à 5 % ;
- ils estiment un décalage (Hodges-Lehmann) plutôt qu'une différence de moyennes, et se
  prêtent mal aux plans complexes (facteurs multiples, covariables).

Choisir un test non paramétrique parce qu'un test de normalité est « significatif » avec
de petits n est une règle peu fiable ; mieux vaut s'appuyer sur la nature des données
(scores ordinaux, données bornées, valeurs extrêmes attendues) ou sur une transformation
adaptée (logarithme pour des données lognormales).

## Plans appariés et non appariés

Un plan est **apparié** (ou à mesures répétées) quand chaque valeur d'un groupe est liée à
une valeur précise de l'autre : même sujet avant et après traitement, paires de jumeaux,
expérience répétée un jour donné sur un témoin et un traité, échantillons appariés sur
l'âge et le sexe. L'appariement doit être décidé **par le plan**, avant les mesures, et
non d'après les données.

L'analyse appariée travaille sur les différences intra-paires, ce qui élimine la
variabilité entre sujets :

```
Var(B − A) = s_A² + s_B² − 2 r s_A s_B
```

Plus la corrélation r entre les paires est forte, plus le SD des différences est petit et
plus le test est puissant. Ignorer l'appariement fait perdre cette puissance ; à
l'inverse, apparier des valeurs indépendantes fait perdre des degrés de liberté.

Exemple : table d'exemple **Un facteur** « Données appariées (avant/après) », 10 sujets mesurés avant
et après (une ligne par sujet).

| Analyse | t | ddl | P | Différence (After − Before) et IC 95 % |
|---|---|---|---|---|
| Test t apparié (« Apparié ») | −9,748 | 9 | 4,4 × 10⁻⁶ | −7,31 (−9,01 à −5,61) |
| Test t non apparié (à tort) | −2,799 | 18 | 0,0119 | −7,31 (−12,80 à −1,82) |

Les SD avant et après sont 5,59 et 6,08, mais la corrélation entre les deux mesures d'un
même sujet est r = 0,921 : le SD des différences n'est que de 2,37 (= √(5,587² + 6,080² −
2 × 0,921 × 5,587 × 6,080)). Variance l'indique sous « Effectiveness of the pairing »
(« Correlation coefficient (r) » et son P unilatéral).

Dans Variance, les données appariées se saisissent dans une table **Un facteur**, une ligne par sujet (ou par paire, par expérience) ; on choisit ensuite « Plan expérimental » › « Apparié » (test t), « Apparié ou mesures répétées (un sujet par ligne) » (ANOVA à un facteur) ou les options de mesures répétées de l'ANOVA à deux facteurs. Une paire dont une valeur manque est écartée du test t apparié ; l'ANOVA à mesures répétées peut utiliser un modèle mixte quand des valeurs manquent.

## Valeurs aberrantes

Une valeur aberrante est une valeur si éloignée des autres qu'elle semble venir d'une autre population ou d'une erreur. Avant toute méthode statistique, cherchez une cause : erreur de saisie ou d'unité, incident noté au cahier de laboratoire, échantillon dégradé. Une valeur extrême mais réelle fait partie des données ; une distribution asymétrique (lognormale) produit naturellement des valeurs hautes qui n'ont rien d'aberrant.

Variance propose deux approches (**Analyse › Préparer les données › Détection des valeurs aberrantes**, table
Un facteur ; ROUT aussi dans la régression non linéaire) :

**Test de Grubbs** (« Grubbs (une valeur aberrante) » ; « Grubbs itératif »). Il suppose que les
autres valeurs suivent une loi normale et teste la valeur la plus éloignée de la moyenne :

```
G = max |xᵢ − m| / s
G critique = ((n − 1)/√n) × √( t² / (n − 2 + t²) )
             avec t = quantile 1 − α/(2n) de la loi t à n − 2 ddl      (bilatéral)
la valeur est aberrante si G > G critique
```

La version itérative retire la valeur détectée et recommence jusqu'à ne plus rien trouver ;
elle est sujette au **masquage** (deux valeurs aberrantes proches gonflent s et se cachent
l'une l'autre). Le seuil est « Alpha de Grubbs » (0,05 par défaut).

**Méthode ROUT** (Motulsky et Brown, 2006 ; « ROUT (par défaut) »). Elle ajuste d'abord un
modèle robuste, peu influencé par les valeurs extrêmes, puis décide avec une approche de
type taux de fausses découvertes :

```
1. Ajustement robuste ; pour une colonne : position par M-estimation de Cauchy
   (moindres carrés repondérés, départ à la médiane, poids 1/(1 + (r/c)²),
   c = 2,385 × P68 des |résidus|)
2. RSDR = P68 × N / (N − K)    P68 : 68,27ᵉ percentile des |résidus|,
                               K : nombre de paramètres (1 pour une colonne)
3. Pour le i-ème plus grand |résidu| :  t = |rᵢ| / RSDR,
   P = P bilatéral de la loi t à N − K ddl, comparé au seuil Q × (N − i + 1) / N
4. Sont aberrants tous les points jusqu'au dernier rang dont le P passe sous son seuil
```

Q (« Coefficient Q de ROUT (%) », 1 % par défaut) règle la sévérité : plus Q est grand, plus
on détecte de valeurs aberrantes, vraies ou fausses.

Exemple : dans 10,1 ; 9,9 ; 10,0 ; 10,2 ; 9,8 ; 10,1 ; 9,9 ; 15,0 (n = 8), m = 10,625 et
s = 1,7726 ; G = (15,0 − 10,625)/1,7726 = 2,468 ; avec α = 0,05, t(1 − 0,05/16 ; 6) = 4,115
et G critique = (7/√8) × √(4,115²/(6 + 4,115²)) = 2,127 : 15,0 est déclarée aberrante, et
ROUT (Q = 1 %) la détecte aussi. Dans la colonne « Wild type » de l'exemple « Two groups »,
la valeur 4,432 donne G = 2,344 < 2,412 (critique pour n = 12) : non aberrante pour
Grubbs, ni pour ROUT avec Q = 1 % ; ROUT la signale avec Q = 10 %.

> **Attention** : ne retirez jamais une valeur pour la seule raison qu'elle rend le
> résultat non significatif. Si vous excluez des valeurs, dites combien, lesquelles,
> pourquoi et selon quelle règle fixée à l'avance, et vérifiez si la conclusion change.
> Dans une table, une valeur exclue (Ctrl+Maj+D) reste visible mais est ignorée des analyses.

## Taille d'échantillon et puissance

Le calcul de la taille d'échantillon se fait **avant** l'expérience. Il demande :

- α et le caractère uni- ou bilatéral du test ;
- la puissance voulue (souvent 80 % ou 90 %) ;
- la plus petite taille d'effet qui aurait un intérêt scientifique ou clinique (Δ), fixée
  par le raisonnement biologique et non par les données ;
- la variabilité attendue (σ, issu d'une étude pilote ou de la littérature) ;
- le plan (apparié ou non, nombre de groupes) et le test prévu.

Formules usuelles (approximation normale, test bilatéral ; z₁₋α/₂ = 1,960 pour α = 0,05 ;
z₁₋β = 0,842 pour 80 % de puissance, 1,282 pour 90 %) :

```
Deux moyennes, groupes indépendants (n par groupe)
  n = 2 (z₁₋α/₂ + z₁₋β)² σ² / Δ²
Plan apparié (n paires ; σ_d : SD des différences)
  n = (z₁₋α/₂ + z₁₋β)² σ_d² / Δ²
Deux proportions p₁ et p₂ (n par groupe ; p̄ = (p₁ + p₂)/2, q = 1 − p)
  n = [ z₁₋α/₂ √(2 p̄ q̄) + z₁₋β √(p₁q₁ + p₂q₂) ]² / (p₁ − p₂)²
```

Pour de petits n, l'approximation normale sous-estime légèrement l'effectif : le calcul
exact du test t (loi t non centrale) ajoute en général une ou deux unités par groupe.
Exemples, α = 0,05 bilatéral, puissance 80 % :

```
Δ/σ = 1   : n = 2 × (1,960 + 0,842)² / 1 = 15,7 → 16 par groupe (approximation) ;
            calcul exact : 16 par groupe donnent 78,1 %, 17 donnent 80,7 %
Δ/σ = 0,5 : n = 62,8 par groupe (approximation) ; 64 par groupe donnent 80,1 %
p₁ = 0,15 contre p₂ = 0,32 : n = 96,5 → 97 par groupe
```

**Outils › Calculateurs…** › « Puissance et taille d’échantillon » couvre directement cinq plans :

- **Groupes indépendants (t)** et **Données appariées (t)** : calcul exact par la loi t non centrée (différence Δ, SD, α, effectif, puissance visée ; Δ = 1, SD = 1 demande 17 par groupe pour 80 %).
- **Deux proportions** : approximation normale de Fleiss sans correction de continuité (0,15 contre 0,32 demande 97 par groupe pour 80 %).
- **ANOVA à un facteur** : puissance exacte (plan équilibré, loi F non centrée) à partir du nombre de groupes k et de la taille d'effet f de Cohen (0,10 petit, 0,25 moyen, 0,40 grand ; k = 4 et f = 0,25 demandent 45 par groupe pour 80 %).
- **Corrélation (r)** : test bilatéral de ρ = 0 par transformation arctanh de Fisher corrigée du biais (r = 0,30 demande 85 sujets pour 80 %).
- **Survie (log-rank)** : formule de Schoenfeld à partir du rapport de risque (HR), donnant le nombre d'événements requis D et, selon la probabilité d'événement attendue, l'effectif total correspondant (HR = 0,70 en répartition 1:1 demande 247 événements pour 80 %).

Pour tout autre test ou plan, Variance estime la puissance **par simulation** : **Analyse › Simuler › Groupes aléatoires** (par exemple 2 jeux de 17 valeurs, « Moyennes » 0, 1, erreur gaussienne de SD 1),
analyse des données simulées (le test t prévu), puis **Analyse › Simuler › Simulation de Monte-Carlo** sur les résultats de la simulation, avec le critère « P value » <
0,05. La ligne « Proportion meeting the criterion » estime la puissance, avec son IC (« 95% CI of the
proportion (Wilson score) »). Avec 1000 simulations, la précision est d'environ ± 2,5 points
autour de 80 %. Voir le chapitre « Simulation ».

> **Attention** : la « puissance observée » calculée après coup avec l'effet observé
> n'apporte rien : c'est une fonction directe du P obtenu (Hoenig et Heisey, 2001). Après
> l'expérience, c'est l'IC de l'effet qui dit quels effets les données permettent
> d'exclure.

## Affichage des P dans Variance et rédaction des résultats

### Styles de P

Chaque analyse a, dans son onglet « Options », une liste « Format des valeurs p » et un réglage
« Chiffres significatifs » (4 par défaut, de 1 à 15). Les styles :

| Style (libellé de la liste) | Règle d'affichage | Astérisques |
|---|---|---|
| `Standard : 4 décimales, * à ****` | 4 décimales ; « <0.0001 » sous 0,0001 | jusqu'à `****` |
| `Détaillé : 6 décimales, * à ****` | 6 décimales ; « <0.000001 » sous 0,000001 | jusqu'à `****` |
| `APA : sans zéro initial, * à ***` | sans zéro initial ; 3 décimales si 0,001 ≤ P < 0,1, 2 décimales à partir de 0,1, « <.001 » sous 0,001 | jusqu'à `***` |
| `NEJM : 2 ou 3 décimales, * à ***` | comme APA, avec le zéro initial ; « <0.001 » | jusqu'à `***` |

Exemples d'affichage réels :

| P exact | Standard | Detailed | APA | NEJM |
|---|---|---|---|---|
| 0,1234 | 0.1234 | 0.123400 | .12 | 0.12 |
| 0,0498 | 0.0498 | 0.049800 | .050 | 0.050 |
| 0,0332 | 0.0332 | 0.033200 | .033 | 0.033 |
| 0,0021 | 0.0021 | 0.002100 | .002 | 0.002 |
| 0,0002 | 0.0002 | 0.000200 | <.001 | <0.001 |
| 0,00004 | <0.0001 | 0.000040 | <.001 | <0.001 |

> **Attention** : tout arrondi peut donner à un P significatif l'apparence du seuil : en
> APA et NEJM, 0,0498 s'affiche « .050 » ou « 0.050 » tout en étant significatif (`*`), et,
> en style Standard, 0,04996 s'affiche « 0.0500 ». Pour un P proche du seuil, rapportez-le
> avec le style Detailed.

Le style par défaut des nouvelles analyses se règle dans **Outils › Préférences…**, section
« Analyse » (« Chiffres significatifs », « Format des valeurs p ») ; celui d'une feuille de résultats
existante par **Format › Décimales…** (fenêtre « Décimales des résultats ») ; la case
« Enregistrer par défaut » de la fenêtre des paramètres
mémorise les choix d'une analyse. Sur un graphe, **Objets › Barres de significativité…** trace
les comparaisons d'une analyse avec des astérisques ou des P (« Afficher » « Astérisques » ou
« Valeurs P », préfixe, « Seulement si P ≤ ») dans le style de l'analyse.

### Rédiger les résultats

Indiquez :

- la question, le test et ses options (apparié ou non, correction de Welch, uni- ou
  bilatéral, méthode de comparaisons multiples et taille de la famille), le seuil α ;
- les statistiques descriptives avec n par groupe : moyenne ± SD pour des données à peu
  près normales, médiane [Q1 ; Q3] sinon, en disant toujours ce que représente « ± » ;
- la taille de l'effet avec son IC à 95 % ;
- la statistique de test avec ses degrés de liberté, et le P exact (P = 0,012 ; P < 0,001
  pour les très petits P) plutôt que « P < 0,05 » ou « ns » ;
- le logiciel et sa version (**Aide › Citer Variance**).

Phrase type : « Le taux était plus élevé chez les souris knock-out (6,53 ± 0,58, n = 10)
que chez les sauvages (5,25 ± 0,35, n = 12 ; moyennes ± SD) ; différence 1,28 (IC à 95 %
0,86 à 1,69), test t non apparié bilatéral, t(20) = 6,39, P < 0,001. »

## Idées fausses fréquentes

- **« P > 0,05 : pas d'effet. »** L'absence de preuve n'est pas la preuve de l'absence
  (Altman et Bland, 1995). Regardez l'IC : s'il contient des effets importants, l'étude est
  simplement peu concluante.
- **P-hacking.** Essayer plusieurs tests, transformations, exclusions de valeurs ou
  sous-groupes, ou ajouter des données jusqu'à franchir 0,05, multiplie les faux positifs
  sans que cela se voie (Simmons et al., 2011). Fixez l'analyse à l'avance et rapportez tout
  ce qui a été fait.
- **SD et SEM.** Le SD décrit la dispersion des données, le SEM la précision de la moyenne
  (SEM = SD/√n). Des barres de SEM paraissent petites et ne montrent pas la variabilité ;
  dites toujours ce que représentent les barres d'erreur.
- **Chevauchement des barres d'erreur.** Des IC à 95 % qui se chevauchent légèrement
  n'excluent pas P < 0,05 ; des barres de SEM qui ne se chevauchent pas n'impliquent pas
  P < 0,05 (Cumming et al., 2007). Seul le test de la différence répond à la question.
- **Signification et importance.** Un P minuscule peut accompagner un effet négligeable
  (n énorme) ; jugez la taille de l'effet et son IC.
- **Comparer des significations.** « Significatif dans le groupe A, pas dans le groupe B »
  ne montre pas que A et B diffèrent (Gelman et Stern, 2006) : testez directement la
  différence ou l'interaction.
- **Pseudo-réplication.** Traiter des mesures répétées sur une même unité expérimentale
  (puits, coupes, cellules d'un même animal) comme des observations indépendantes gonfle n
  et produit de faux positifs (Hurlbert, 1984 ; Lazic, 2010). Analysez une valeur par unité
  ou utilisez **Test t emboîté** et **ANOVA emboîtée à un facteur**.
- **Dichotomie stricte.** P = 0,049 et P = 0,051 apportent pratiquement la même preuve ; la
  limite de 0,05 est une convention.
- **Puissance observée.** Elle ne fait que reformuler le P (voir la section précédente).
- **Corrélation et causalité.** Une association, même très significative, ne démontre pas
  un lien de cause à effet (facteurs de confusion, causalité inverse).

## Références

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Altman DG, Bland JM. Absence of evidence is not evidence of absence. *BMJ*
  1995;311:485.
- Benjamini Y, Hochberg Y. Controlling the false discovery rate: a practical and powerful
  approach to multiple testing. *Journal of the Royal Statistical Society, Series B*
  1995;57:289-300.
- Benjamini Y, Krieger AM, Yekutieli D. Adaptive linear step-up procedures that control
  the false discovery rate. *Biometrika* 2006;93:491-507.
- Benjamini Y, Yekutieli D. The control of the false discovery rate in multiple testing
  under dependency. *Annals of Statistics* 2001;29:1165-1188.
- Brown LD, Cai TT, DasGupta A. Interval estimation for a binomial proportion. *Statistical
  Science* 2001;16:101-133.
- Brown MB, Forsythe AB. Robust tests for the equality of variances. *Journal of the
  American Statistical Association* 1974;69:364-367.
- Clopper CJ, Pearson ES. The use of confidence or fiducial limits illustrated in the case
  of the binomial. *Biometrika* 1934;26:404-413.
- Cohen J. *Statistical Power Analysis for the Behavioral Sciences*, 2e éd. Lawrence
  Erlbaum, 1988.
- Cumming G, Fidler F, Vaux DL. Error bars in experimental biology. *Journal of Cell
  Biology* 2007;177:7-11.
- D'Agostino RB, Belanger A, D'Agostino RB Jr. A suggestion for using powerful and
  informative tests of normality. *The American Statistician* 1990;44:316-321.
- D'Agostino RB, Stephens MA (éd.). *Goodness-of-Fit Techniques*. Marcel Dekker, 1986.
- Dallal GE, Wilkinson L. An analytic approximation to the distribution of Lilliefors's
  test statistic for normality. *The American Statistician* 1986;40:294-296.
- Gelman A, Stern H. The difference between "significant" and "not significant" is not
  itself statistically significant. *The American Statistician* 2006;60:328-331.
- Greenland S, Senn SJ, Rothman KJ, Carlin JB, Poole C, Goodman SN, Altman DG. Statistical
  tests, P values, confidence intervals, and power: a guide to misinterpretations.
  *European Journal of Epidemiology* 2016;31:337-350.
- Grubbs FE. Procedures for detecting outlying observations in samples. *Technometrics*
  1969;11:1-21.
- Hoenig JM, Heisey DM. The abuse of power: the pervasive fallacy of power calculations for
  data analysis. *The American Statistician* 2001;55:19-24.
- Holm S. A simple sequentially rejective multiple test procedure. *Scandinavian Journal of
  Statistics* 1979;6:65-70.
- Hsu JC. *Multiple Comparisons: Theory and Methods*. Chapman & Hall, 1996.
- Hurlbert SH. Pseudoreplication and the design of ecological field experiments.
  *Ecological Monographs* 1984;54:187-211.
- Hyndman RJ, Fan Y. Sample quantiles in statistical packages. *The American Statistician*
  1996;50:361-365.
- Joanes DN, Gill CA. Comparing measures of sample skewness and kurtosis. *Journal of the
  Royal Statistical Society, Series D (The Statistician)* 1998;47:183-189.
- Lazic SE. The problem of pseudoreplication in neuroscientific studies: is it affecting
  your analysis? *BMC Neuroscience* 2010;11:5.
- Motulsky HJ. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Motulsky HJ, Brown RE. Detecting outliers when fitting data with nonlinear regression – a
  new method based on robust nonlinear regression and the false discovery rate. *BMC
  Bioinformatics* 2006;7:123.
- Royston P. Remark AS R94: A remark on algorithm AS 181: the W-test for normality.
  *Applied Statistics* 1995;44:547-551.
- Shapiro SS, Wilk MB. An analysis of variance test for normality (complete samples).
  *Biometrika* 1965;52:591-611.
- Šidák Z. Rectangular confidence regions for the means of multivariate normal
  distributions. *Journal of the American Statistical Association* 1967;62:626-633.
- Simmons JP, Nelson LD, Simonsohn U. False-positive psychology: undisclosed flexibility in
  data collection and analysis allows presenting anything as significant. *Psychological
  Science* 2011;22:1359-1366.
- Sokal RR, Rohlf FJ. *Biometry*, 4e éd. W. H. Freeman, 2012.
- Wasserstein RL, Lazar NA. The ASA's statement on p-values: context, process, and purpose.
  *The American Statistician* 2016;70:129-133.
- Wilson EB. Probable inference, the law of succession, and statistical inference.
  *Journal of the American Statistical Association* 1927;22:209-212.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.
