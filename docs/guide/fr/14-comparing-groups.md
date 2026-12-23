# Comparer des groupes

Ce chapitre présente les analyses du sous-menu **Analyse › Comparer des groupes** qui comparent
des moyennes, des médianes ou des distributions entre groupes : tests t et leurs équivalents
non paramétriques, test sur un échantillon, tests d'équivalence et de non-infériorité, tests t
multiples, ANOVA à un, deux et trois facteurs (avec mesures répétées et modèle mixte), analyse de
covariance (ANCOVA) et analyses emboîtées. Les tables de contingence (khi-deux, test exact de
Fisher) font l’objet du chapitre suivant. Pour Bland-Altman et les courbes ROC, ouvrez **Analyse ›
Accord et diagnostic** et consultez le chapitre 19, « Comparaison de méthodes et courbes ROC ».

Pour chaque analyse, le tutoriel décrit exactement ce que calcule Variance. Les exemples
travaillés utilisent les données d'exemple de la fenêtre Démarrer ; les valeurs indiquées ont
été recalculées avec le code de Variance.

## Éléments communs aux analyses de ce chapitre

### Lancer une analyse

1. Ouvrez la table de données à analyser (le type de table requis est indiqué pour chaque
   analyse : **Un facteur**, **Deux facteurs**, **XY** ou **Imbriqué**).
2. Choisissez l'analyse dans **Analyse › Comparer des groupes**, ou cliquez sur le bouton
   **Analyser** du ruban (ou **Analyse › Choisir une analyse…**) : la fenêtre « Choisir une analyse » liste
   à gauche les analyses (« Analyse », avec un champ de recherche et le groupe
   « Récents »), à droite la table (« Table ») et les jeux de données à analyser
   (« Jeux de données à analyser », boutons **Tout sélectionner** et **Tout désélectionner**). Les analyses
   qui ne conviennent pas au type de table sont grisées.
3. La fenêtre « <nom de l'analyse> - Paramètres » s'ouvre. Ses onglets sont propres à chaque
   analyse ; l'onglet « Options » et l'onglet « Jeux de données » (case à cocher par jeu de données,
   « Jeux de données à analyser ») sont toujours présents. Les boutons **OK**, **Annuler** et
   **Par défaut** (rétablir les réglages par défaut) et la case « Enregistrer par défaut »
   sont en bas de la fenêtre.
4. Après **OK**, une feuille de résultats est créée. Elle affiche le nom de l'analyse, les
   boutons **Paramètres…** (Ctrl+Maj+A, aussi **Analyse › Paramètres d’analyse…**),
   **Copier** et **Exporter…**, la ligne « Table d’entrée : … », d'éventuels avertissements
   (précédés de ⚠), puis les onglets de résultats et les tables de sortie (onglets précédés
   de ⊞), que l'on peut représenter (**Tracer ces résultats**) ou analyser à leur tour
   (**Analyser ces résultats**). Les résultats sont recalculés quand les données changent.

### L'onglet Options

- « Valeur P » (dans les analyses qui le proposent) : « Bilatéral » (par défaut),
  « Unilatéral (second groupe supérieur) » ou « Unilatéral (second groupe inférieur) ».
- « Niveau de confiance (%) » : niveau des intervalles de confiance, 95 par défaut (de 50 à
  99,99).
- « Seuil de signification (alpha) » : seuil α, 0,05 par défaut (de 0,0001 à 0,5).
- « Chiffres significatifs » : nombre de chiffres significatifs affichés (valeur
  des préférences, 4 par défaut).
- « Format des valeurs p » : présentation des P (standard à 4 décimales,
  détaillée à 6 décimales, style APA ou style NEJM).

Variance affiche les nombres avec un point décimal ; le texte de ce guide utilise la virgule.
Les lignes de décision (« Difference significant at α = 0.05 », etc.) valent **Yes** si
P < α (inégalité stricte) ; dans les tableaux de comparaisons multiples, « Significant? » vaut
**Yes** si le P ajusté est ≤ α. La ligne « Significance code » suit des seuils fixes, qui ne
dépendent pas de α : ns si P ≥ 0,05, * si P < 0,05, ** si P < 0,01, *** si P < 0,001 et
**** si P < 0,0001 (les styles APA et NEJM s'arrêtent à ***).

### Conventions de signe

- Tests t : la différence est toujours **B − A**, la seconde colonne moins la première
  (« Première colonne (A) », « Deuxième colonne (B) »).
- Comparaisons multiples : une ligne « X vs. Y » donne la moyenne de X moins celle de Y.

### L'onglet Residuals

Les tests t paramétriques, l'ANOVA à un facteur et l'analyse de covariance ont un onglet
« Residuals » qui aide à vérifier l'hypothèse de normalité. Un résidu est l'écart d'une valeur à ce que prédit le
modèle : valeur moins moyenne de son groupe (tests non appariés, ANOVA ordinaire), différence
d'une paire moins la moyenne des différences (tests appariés), valeur moins l'effet de sa ligne
et de sa colonne (mesures répétées), valeur moins la hauteur de la droite de son groupe
(analyse de covariance). L'onglet donne :

- trois tests de normalité des résidus regroupés : « D'Agostino-Pearson (K²) »
  (au moins 8 résidus), « Anderson-Darling (A2*) » (au moins 8 résidus ; statistique
  A²* = A²·(1 + 0,75/n + 2,25/n²), P par les approximations de D'Agostino et Stephens) et
  « Shapiro-Wilk (W) » (de 3 à 5 000 résidus, algorithme AS R94 de Royston) ; pour chacun,
  « Test statistic », « P value » et « Passed normality test (alpha = …)? » (**Yes** si
  P > α) ; avec trop peu de résidus, la ligne indique « Not enough residuals » ;
- « Number of residuals », « Mean » (nulle par construction) et « SD » des résidus ;
- la table de sortie « Residuals: QQ plot » : les résidus triés (« Actual residual ») et les
  quantiles normaux attendus (« Predicted normal quantile » = Φ⁻¹((i − 0,375)/(n + 0,25)),
  positions de Blom). Des points alignés sur une droite indiquent des résidus compatibles avec
  une loi normale.

> **Attention** : un test de normalité « réussi » ne prouve pas la normalité. Avec peu de
> valeurs, ces tests ont peu de puissance ; avec beaucoup de valeurs, ils détectent des écarts
> sans conséquence pratique. Jugez surtout la forme du QQ plot et la nature des données.

### Annoter un graphe

Les P des comparaisons calculées sont mémorisés avec les résultats : sur un graphe des données,
**Objets › Barres de significativité…** trace les crochets et les P (ou astérisques), et
**Objets › Lettres de groupes…** place les lettres de l'affichage compact quand
l'analyse les a calculées.

---

## Comparaisons de deux groupes

Cette analyse compare deux groupes, c'est-à-dire deux colonnes d'une table **Un facteur** : test t
de Student non apparié (variances égales), test t avec correction de Welch, test t apparié,
tests t sur les logarithmes (rapport des moyennes géométriques, données lognormales) et leurs
équivalents non paramétriques : test de Mann-Whitney, test de Kolmogorov-Smirnov à deux
échantillons et test de Wilcoxon pour séries appariées. Outre le P, Variance donne la taille
de la différence (B − A) avec son intervalle de confiance, un R² (taille d'effet), le test F de
comparaison des variances, l'efficacité de l'appariement et l'analyse des résidus.

### Quand l'utiliser

- Vous comparez **deux** groupes sur une variable quantitative. Avec trois groupes ou plus,
  utilisez l'ANOVA à un facteur (plusieurs tests t entre paires de groupes gonflent le risque
  de faux positifs).
- **Non apparié** : les groupes sont formés de sujets différents (souris sauvages et
  knock-out). **Apparié** : chaque valeur de A est liée à une valeur de B (même sujet avant et
  après, jumeaux, même jour d'expérience, même portée) ; l'appariement doit être décidé par le
  plan d'expérience, pas d'après les résultats.
- Données compatibles avec une loi normale : test t. Écarts-types différents, ou effectifs
  inégaux et doute sur les variances : correction de Welch (beaucoup d'auteurs la recommandent
  par défaut, elle ne perd presque rien quand les variances sont égales).
- Valeurs strictement positives, asymétriques à droite, effets multiplicatifs
  (concentrations, titres, expressions) : option lognormale, qui compare les logarithmes et
  exprime le résultat en rapport.
- Données ordinales, très asymétriques ou avec valeurs extrêmes, petits effectifs sans
  information sur la distribution : tests non paramétriques (Mann-Whitney, Wilcoxon), ou
  Kolmogorov-Smirnov si toute différence de distribution (pas seulement de position) vous
  intéresse.

### Hypothèses et vérifications

Tests paramétriques :

1. **Indépendance** des observations (entre sujets ; entre paires pour un test apparié). Elle
   découle du plan d'expérience et ne se teste pas : des mesures répétées sur un même animal ne
   sont pas des réplicats indépendants (voir le test t emboîté).
2. **Normalité** des valeurs de chaque groupe (non apparié) ou des différences (apparié).
   Vérification : onglet « Residuals » (tests de normalité, QQ plot). Le test t tolère des
   écarts modérés quand les effectifs sont grands et voisins.
3. **Égalité des écarts-types** (test t de Student non apparié uniquement). Variance affiche
   le test F de comparaison des variances, mais choisir le test d'après ce test préliminaire est
   déconseillé (il est très sensible à la non-normalité) : décidez à l'avance, et préférez Welch
   en cas de doute.
4. Option lognormale : toutes les valeurs doivent être > 0 ; ce sont les logarithmes qui
   doivent suivre une loi normale.

Tests non paramétriques :

- **Mann-Whitney** : observations indépendantes, distributions continues. Le test compare les
  rangs ; il est sensible au fait que les valeurs de B tendent à être plus grandes que celles de
  A. Il ne s'interprète comme une comparaison de médianes que si les deux distributions ont la
  même forme (modèle de translation), hypothèse aussi requise par l'estimateur de Hodges-Lehmann.
- **Kolmogorov-Smirnov** : détecte toute différence entre les distributions cumulées
  (position, dispersion, forme) ; moins puissant que Mann-Whitney pour un simple décalage.
- **Wilcoxon** : paires indépendantes ; distribution des différences symétrique autour de sa
  médiane.

### Pas à pas dans Variance

1. Créez une table **Un facteur** (fenêtre « Démarrer », type « Un facteur ») :
   « Groupes indépendants, valeurs en colonnes » pour des groupes indépendants, ou « Valeurs appariées, un sujet par ligne » pour des données
   appariées. Pour suivre l'exemple, choisissez « Exemple » puis « Deux groupes (test t) » ou « Données appariées (avant/après) ».
2. Saisissez une colonne par groupe. En apparié, chaque ligne contient les deux valeurs d'une
   même paire ; une ligne où il manque une valeur est ignorée par les tests appariés.
3. Vous pouvez aussi saisir des données résumées (« Centre et erreur calculés ailleurs » avec « Moyenne, ET, N », « Moyenne, ESM, N » ou « Moyenne, %CV, N ») : seuls
   les tests t non appariés (Student et Welch) sont alors possibles ; les autres options
   demandent les valeurs brutes, et sans N le test ne peut pas être calculé.
4. Menu **Analyse › Comparer des groupes › Comparaisons de deux groupes**.
5. Onglet « Plan expérimental » :
   - « Plan expérimental » : « Non apparié » ou « Apparié » ;
   - « Distribution des données » : « Gaussienne : test paramétrique », « Log-normale : test
     sur les logarithmes (rapport) » ou « Non gaussienne : test non paramétrique » ;
   - « Test paramétrique non apparié » : « Test t non apparié (ET égaux) » ou « Test t de Welch (ET inégaux) » (s'applique aussi à l'option
     lognormale non appariée) ;
   - « Test non paramétrique non apparié » : « Test de Mann-Whitney (rangs) » ou
     « Test de Kolmogorov-Smirnov (distributions) » ;
   - « Mann-Whitney : appliquer la correction de continuité », décochée par défaut, s'applique
     uniquement à l'approximation normale ;
   - « Wilcoxon : traiter les différences nulles par la méthode de Pratt » (case à cocher, décochée par
     défaut) ;
   - « Première colonne (A) » et « Deuxième colonne (B) » : les deux jeux de données comparés. Si le
     choix est invalide (même colonne, colonne non analysée), Variance prend les deux
     premiers jeux analysés.
6. Onglet « Options » : « Valeur P », « Niveau de confiance (%) », « Seuil de signification (alpha) »,
   chiffres significatifs et style des P (voir plus haut), et « Marge d’équivalence
   (± différence B − A) » (0 par défaut : pas de test d'équivalence ; voir plus bas).
7. Cliquez sur **OK**.

Le test réalisé dépend de la combinaison des choix :

| Plan expérimental | Distribution des données | Test calculé |
|---|---|---|
| Non apparié | Gaussienne | test t non apparié (Student) ou Welch |
| Non apparié | Log-normale | test t (Student ou Welch) sur log10, rapport des moyennes géométriques |
| Non apparié | Non gaussienne | Mann-Whitney ou Kolmogorov-Smirnov |
| Apparié | Gaussienne | test t apparié |
| Apparié | Log-normale | test t apparié sur les rapports (log10 B − log10 A) |
| Apparié | Non gaussienne | test de Wilcoxon pour séries appariées |

### Calculs

Notations : n_A, n_B effectifs ; ȳ_A, ȳ_B moyennes ; s_A², s_B² variances (dénominateur
n − 1) ; D = ȳ_B − ȳ_A ; C niveau de confiance (0,95 par défaut).

**Test t non apparié (Student)**

```
s_p² = [ (n_A − 1)·s_A² + (n_B − 1)·s_B² ] / (n_A + n_B − 2)    variance commune
SE   = √[ s_p² · (1/n_A + 1/n_B) ]                               erreur type de D
t    = D / SE                     ddl = n_A + n_B − 2
```

Chaque groupe doit compter au moins 2 valeurs, même pour le test de Student, dont la variance
commune resterait calculable avec une seule valeur dans un groupe : sinon le test est refusé.

**Test t de Welch**

```
q_A = s_A² / n_A        q_B = s_B² / n_B
SE  = √(q_A + q_B)
t   = D / SE
ddl = (q_A + q_B)² / [ q_A²/(n_A − 1) + q_B²/(n_B − 1) ]        (Welch-Satterthwaite)
```

Le ddl de Welch n'est pas entier ; Variance l'utilise tel quel (la loi t est calculée par
la fonction bêta incomplète régularisée, sans table ni arrondi).

**P et intervalle de confiance.** T suit une loi t de Student à ddl degrés de liberté :

```
bilatéral                              P = 2 · Prob(T ≥ |t|)
« second group greater » (B > A)       P = Prob(T ≥ t)
« second group smaller » (B < A)       P = Prob(T ≤ t)
IC de D :  D ± t* · SE,   t* = quantile 1 − (1 − C)/2 de la loi t(ddl)
```

L'intervalle de confiance est toujours bilatéral, même si vous demandez un P unilatéral.

**Taille d'effet.** « R squared (eta squared) » = t² / (t² + ddl) (avec le ddl de Welch
pour le test de Welch) : part de la variance totale expliquée par l'appartenance au groupe.

**Test F de comparaison des variances.** F = plus grande variance / plus petite variance,
DFn = n − 1 du groupe de plus grande variance, DFd = n − 1 de l'autre ;
P = min(1 ; 2 · Prob(F(DFn, DFd) ≥ F)) (bilatéral). La fonction var.test de R double au contraire
la plus petite des deux queues : quand la plus grande variance a le plus de degrés de liberté et
que F est proche de 1, elle peut donner un P inférieur à 1 là où Variance donne 1.

**Test t apparié.** Pour les n paires complètes, d_i = B_i − A_i :

```
d̄ = Σ d_i / n        s_d = √[ Σ (d_i − d̄)² / (n − 1) ]        SE = s_d / √n
t = d̄ / SE           ddl = n − 1           IC : d̄ ± t* · SE
R² (partial eta squared) = t² / (t² + ddl)
```

L'efficacité de l'appariement est mesurée par le coefficient de corrélation de Pearson r entre
A et B, avec un P unilatéral (hypothèse alternative r > 0) ; « Pairing significantly effective » vaut **Yes** si ce P < α.

**Option lognormale, non apparié.** Chaque valeur est remplacée par log10(x) (erreur si une
valeur est ≤ 0), puis le test t (Student ou Welch) est calculé sur les logarithmes. Le résultat
est retransformé :

```
rapport des moyennes géométriques (B/A) = 10^( moyenne(log10 B) − moyenne(log10 A) )
IC du rapport = 10^(borne inférieure), 10^(borne supérieure) de l'IC sur l'échelle log
```

Le test F compare alors les variances des logarithmes ; les lignes « Mean of column A/B »
restent les moyennes arithmétiques des valeurs brutes.

**Test t apparié sur les rapports.** d_i = log10(B_i) − log10(A_i) = log10(B_i/A_i) ; test t
apparié sur ces d_i ; « Geometric mean of ratios (B/A) » = 10^d̄, IC = 10^(bornes).
La corrélation de l'appariement est calculée sur les logarithmes.

**Test de Mann-Whitney.**

1. Les N = n_A + n_B valeurs sont rangées ensemble (rangs moyens en cas d'ex æquo) ; R_A et
   R_B sont les sommes des rangs.
2. U_A = R_A − n_A(n_A + 1)/2 (nombre de paires (a, b) avec a > b, les égalités comptant ½) ;
   U_B = n_A·n_B − U_A ; Variance affiche U = min(U_A, U_B).
3. **P exact** s'il n'y a aucun ex æquo et si n_A ≤ 50 et n_B ≤ 50 : la loi exacte de U_A
   sous H0 (tous les arrangements des rangs équiprobables) est calculée par récurrence ;
   bilatéral P = min(1 ; 2·min[Prob(U_A ≤ u_A), Prob(U_A ≥ u_A)]) ; « second groupe supérieur »
   P = Prob(U_A ≤ u_A) ; « second groupe inférieur » P = Prob(U_A ≥ u_A).
4. Sinon, **approximation normale** avec correction des ex æquo :

```
E(U_A)   = n_A · n_B / 2
Var(U_A) = (n_A · n_B / 12) · [ (N + 1) − Σ(t³ − t) / (N(N − 1)) ]
z        = (U_A − E(U_A)) / √Var(U_A)
```

où la somme porte sur les groupes d'ex æquo (t = nombre de valeurs égales dans un groupe).
Avec la correction de continuité, le numérateur se rapproche de zéro de 0,5 pour un test
bilatéral (zéro reste zéro). Pour un test unilatéral, on ajoute 0,5 pour « second groupe
supérieur » ou on soustrait 0,5 pour « second groupe inférieur ».

« Difference: Actual (B - A) » est la différence des médianes. « Hodges-Lehmann difference »
est la médiane des n_A·n_B différences b_j − a_i. Son intervalle de confiance s'obtient en
triant ces m = n_A·n_B différences D(1) ≤ … ≤ D(m) :

```
k = ⌊ n_A·n_B/2 − z · √( n_A·n_B·(N + 1) / 12 ) ⌋        z = quantile 1 − (1 − C)/2 de N(0,1)
IC = [ D(k+1) ; D(m−k) ]
```

(approximation normale, sans correction des ex æquo ; calculé si n_A·n_B ≤ 4 000 000).

**Test de Kolmogorov-Smirnov.** D = max |F_A(x) − F_B(x)|, plus grand écart entre les deux
fonctions de répartition empiriques. P asymptotique avec la correction de Stephens pour petits
échantillons :

```
n_e = n_A·n_B / (n_A + n_B)
λ   = ( √n_e + 0,12 + 0,11/√n_e ) · D
P   = 2 · Σ (k = 1, 2, …) (−1)^(k−1) · exp(−2·k²·λ²)        (P = 1 si λ < 0,2)
```

Ce P est approché et **toujours bilatéral** : l'option « Valeur P » est ignorée (la ligne
« P value tails » reprend pourtant l'option choisie).

**Test de Wilcoxon pour séries appariées.**

1. d_i = B_i − A_i. Méthode de Wilcoxon (par défaut) : les différences nulles sont écartées.
   Méthode de Pratt (case cochée) : les zéros sont rangés avec les autres (ils reçoivent les
   plus petits rangs) puis exclus des sommes.
2. Les |d_i| sont rangées (rangs moyens pour les ex æquo) ; W+ = somme des rangs des
   différences positives, W− = somme des rangs des différences négatives ;
   « W (signed rank sum) » = W+ − W−.
3. **P exact** s'il n'y a ni ex æquo ni zéro parmi les différences rangées et au plus 50
   différences non nulles : loi exacte de W+ (2^n signes équiprobables) ; bilatéral
   P = min(1 ; 2·min[Prob(W+ ≥ w+), Prob(W+ ≤ w+)]) ; « second groupe supérieur »
   P = Prob(W+ ≥ w+) ; « second groupe inférieur » P = Prob(W+ ≤ w+).
4. Sinon, **approximation normale** sans correction de continuité (n = nombre de différences
   rangées, zéros compris avec Pratt ; n0 = nombre de zéros rangés) :

```
E(W+)   = [ n(n + 1) − n0(n0 + 1) ] / 4
Var(W+) = [ n(n + 1)(2n + 1) − n0(n0 + 1)(2n0 + 1) ] / 24 − Σ(t³ − t) / 48
z       = (W+ − E(W+)) / √Var(W+)
```

La somme Σ(t³ − t) porte sur tous les groupes d'ex æquo des |d_i| rangées, y compris, avec la
méthode de Pratt, le groupe des zéros.

« Median » est la médiane de toutes les différences (zéros compris). L'estimateur de
Hodges-Lehmann est la médiane des M = n(n + 1)/2 moyennes de Walsh (d_i + d_j)/2, i ≤ j,
calculées sur toutes les différences ; son IC est [W(k+1) ; W(M−k)] parmi ces moyennes triées,
avec k = ⌊ n(n + 1)/4 − z·√( n(n + 1)(2n + 1)/24 ) ⌋ (approximation normale ; calculé si
n ≤ 3 000).

**Taille d'effet** (tests t sur des données normales, ni lognormales ni non paramétriques).
Le P dit si une différence est démontrée, pas si elle est grande ; la taille d'effet exprime
la différence en écarts-types, ce qui permet de comparer des études et de calculer une
puissance :

```
non apparié : d = (m_B − m_A) / s_p      s_p² = [(n_A − 1)s_A² + (n_B − 1)s_B²] / (n_A + n_B − 2)
apparié     : d_z = moyenne des différences / SD des différences
g = d · J,  J = 1 − 3 / (4·ddl − 1)      (Hedges : correction des petits échantillons,
                                          ddl = n_A + n_B − 2, ou n − 1 en apparié)
ES(g) ≈ √[ (n_A + n_B)/(n_A·n_B) + g²/(2(n_A + n_B)) ]     (apparié : √[ 1/n + g²/(2n) ])
IC de g ≈ g ± z · ES(g)                  (approximation de Hedges et Olkin, 1985)
```

Le d de Cohen utilise l'écart-type commun même avec la correction de Welch. Repères usuels
(Cohen, 1988) : 0,2 petit, 0,5 moyen, 0,8 grand ; ils ne remplacent pas un jugement sur
l'importance biologique ou clinique de la différence.

**Test d'équivalence (TOST).** Pour montrer que deux moyennes sont équivalentes, un P non
significatif ne suffit pas (l'absence de preuve n'est pas la preuve de l'absence). Avec une
marge Δ > 0 fixée **avant** l'étude (la plus grande différence sans importance pratique),
Variance fait deux tests unilatéraux (Schuirmann, 1987), avec la différence D = B − A, son
erreur type et ses degrés de liberté (ceux du test t, Welch compris) :

```
H0 : D ≤ −Δ   contre D > −Δ :   t₁ = (D + Δ) / ES      P₁ = Prob(T > t₁)
H0 : D ≥ +Δ   contre D < +Δ :   t₂ = (D − Δ) / ES      P₂ = Prob(T < t₂)
P du TOST = max(P₁ ; P₂)        équivalence si P du TOST < α
```

De façon équivalente, les moyennes sont équivalentes si l'intervalle de confiance à
100(1 − 2α) % de D (90 % pour α = 0,05) est entièrement compris entre −Δ et +Δ. Pour des marges
qui ne sont pas symétriques, un rapport, une non-infériorité ou plusieurs groupes contre une
référence, utilisez **Tests d’équivalence et de non-infériorité** (plus bas dans ce chapitre).

### Lire les résultats

L'onglet « Résultats » commence par « Input table » et une ligne « Column B: … » / « vs.
Column A: … » qui rappelle le sens de la comparaison. Viennent ensuite le titre du test, puis :

- « P value », « Significance code », « Significantly different (P < α)? » et « P value tails ». Le P est la probabilité d'observer une différence au moins aussi
  grande que celle observée si les deux populations avaient la même moyenne (ou, pour les
  tests non paramétriques, la même distribution). Ce n'est pas la probabilité que H0 soit
  vraie.
- Tests t : « t » et « df » ; tests appariés : « Number of pairs ».
- « Size of the difference » : « Mean of column A », « Mean of column B »,
  « Difference between means (B - A) », « SEM of the difference » (son erreur type), l'IC à 95 %
  (« 95% CI ») et « R squared (eta squared) ». En apparié : « Mean of differences (B - A) »,
  « SD of differences », « SEM of differences », l'IC et « R squared (partial eta
  squared) ». Avec l'option lognormale : « Ratio of geometric means (B/A) » ou « Geometric
  mean of ratios (B/A) » et son IC ; un rapport de 1 signifie l'absence de différence.
- « F test of the variances » (non apparié) : « F », « DFn », « DFd », « P value » et
  « Significantly different (P < α)? ». Un P petit signale des écarts-types différents.
- « Effectiveness of the pairing » (apparié) : « Correlation coefficient (r) », « One-tailed P value », « Pairing significantly effective ». Une corrélation positive
  nette justifie le plan apparié.
- Mann-Whitney : « P value method », « Rank sums (A, B) »,
  « Mann-Whitney U », puis « Difference between medians » : médianes de A et de B,
  « Difference: Actual (B - A) », « Hodges-Lehmann difference » et son IC.
- Kolmogorov-Smirnov : « Kolmogorov-Smirnov D » et « Difference between medians (B - A) ».
- Wilcoxon : « P value method » (« Exact » ou « Gaussian approximation »), « Positive and negative rank sums » (la somme négative est affichée avec un signe −), « W (signed rank sum) », « Number of pairs », puis « Median of differences » : « Median »,
  « Hodges-Lehmann estimate » et son IC.
- « Effect size » (tests t sur données normales) : « Cohen's d (difference / pooled SD) » et
  « Hedges' g » (en apparié : « Cohen's dz (mean / SD of differences) » et « Hedges' gz »),
  puis « 95% CI of g (approximate) ».
- « Equivalence test (TOST) » (marge d'équivalence > 0) : « Equivalence margins » (−Δ to Δ),
  « 90% CI of the difference » (pour α = 0,05), les deux P unilatéraux, « TOST P value (larger
  of the two) » et « Equivalent (both P < 0.05)? ».
- « Sample sizes » : effectif de chaque colonne.

Les autres onglets : « Residuals » (tests paramétriques, voir plus haut) et « Statistiques
descriptives » (« Number of values », « Mean », « Std. Deviation », « Standard error of the mean »,
« Median » de chaque colonne). Les tests t appariés produisent aussi la table de sortie
« Differences » (colonne « Difference (B - A) », différences brutes), qui se représente
directement.

Le dernier onglet, « Résumé des résultats », énonce le test en phrases : la différence (différence des moyennes, ou moyenne des différences pour un test apparié, avec son intervalle de confiance) pour le test t ordinaire, la valeur P, la probabilité d'observer une différence aussi grande si les deux populations étaient identiques, la conclusion et, pour un test apparié, l'efficacité de l'appariement.

### Exemple travaillé

Données d'exemple « Deux groupes (test t) » (table Un facteur) :

```
Wild type (A, n = 12) : 5.584 5.303 5.128 4.836 5.718 5.605 5.206 5.238 5.235 4.432 5.348 5.378
Knock-out (B, n = 10) : 6.222 7.028 6.113 6.26 5.928 7.277 6.778 7.058 7.034 5.578
```

Calcul à la main du test t non apparié (réglages par défaut) :

```
ȳ_A = 5,250917    s_A² = 0,122100        ȳ_B = 6,527600    s_B² = 0,334513
D   = 6,527600 − 5,250917 = 1,276683
s_p² = (11 × 0,122100 + 9 × 0,334513) / 20 = 0,217686
SE   = √[ 0,217686 × (1/12 + 1/10) ] = 0,199773
t    = 1,276683 / 0,199773 = 6,391         ddl = 20
t*(0,975 ; 20) = 2,0860  →  IC 95 % = 1,2767 ± 2,0860 × 0,1998 = [0,860 ; 1,693]
R² = 6,391² / (6,391² + 20) = 0,6713
F  = 0,334513 / 0,122100 = 2,740  (DFn = 9, DFd = 11)
```

Variance affiche (extrait de l'onglet « Résultats ») :

```
Unpaired t test
P value                                      <0.0001
Significance code                            ****
Difference significant at α = 0.05          Yes
P value tails                  Two-tailed
t                                            6.391
df                                           20
Mean of column A (Wild type)                 5.251
Mean of column B (Knock-out)                 6.528
Difference between means (B - A)             1.277
SEM of the difference                        0.1998
95% CI                                       0.86 to 1.693
R squared (eta squared)                      0.6713
F test of the variances
F                                            2.74
DFn                                          9
DFd                                          11
P value                                      0.1183
Difference significant at α = 0.05          No
```

Le P exact est 3,1 × 10⁻⁶. Les trois tests de normalité des 22 résidus sont non significatifs
(Shapiro-Wilk W = 0,968, P = 0,66).

Avec « Welch's correction » : q_A = 0,122100/12 = 0,010175 et q_B = 0,334513/10 = 0,033451,
SE = √0,043626 = 0,2089, t = 6,112, ddl = 0,043626² / (0,010175²/11 + 0,033451²/9) = 14,23,
P = 2,5 × 10⁻⁵, IC 95 % = [0,829 ; 1,724].

Avec « Non gaussienne : test non paramétrique » (Mann-Whitney) : les rangs de A sont 1 à 9 et 11 à 13, d'où
R_A = 81, R_B = 172, U_A = 81 − 12 × 13/2 = 3 (trois valeurs de A dépassent la plus petite
valeur de B), U = 3. Sans ex æquo, le P est exact : P = 2,2 × 10⁻⁵. Hodges-Lehmann : 1,363,
IC 95 % [0,765 ; 1,790]. Kolmogorov-Smirnov : D = 0,9, P = 7,8 × 10⁻⁵.

Données d'exemple « Données appariées (avant/après) » avec « Apparié » : les dix différences
After − Before valent −7,5 ; −9,8 ; −6,0 ; −7,8 ; −11,9 ; −7,1 ; −5,2 ; −8,6 ; −4,1 ; −5,1.

```
d̄ = −7,31     s_d = 2,3713     SE = 2,3713 / √10 = 0,74988
t = −7,31 / 0,74988 = −9,748     ddl = 9     P = 4,4 × 10⁻⁶
IC 95 % = −7,31 ± 2,2622 × 0,74988 = [−9,006 ; −5,614]
r (Before, After) = 0,921, P unilatéral = 7,8 × 10⁻⁵ : l'appariement est efficace
```

Avec le test de Wilcoxon, les dix différences sont négatives : W+ = 0, W− = 55, W = −55, et le
P exact vaut 2/2¹⁰ = 0,0020 ; médiane des différences −7,3, Hodges-Lehmann −7,3, IC 95 %
[−8,95 ; −5,60]. Le test apparié sur les rapports donne un rapport géométrique moyen
After/Before de 0,939 (IC 95 % 0,925 à 0,954), soit une baisse d'environ 6 %.

### Rédiger les résultats

- « Le taux mesuré était plus élevé chez les souris knock-out (6,53 ± 0,58, moyenne ± SD,
  n = 10) que chez les souris sauvages (5,25 ± 0,35, n = 12) ; différence 1,28 (IC 95 % 0,83 à
  1,72 ; test t de Welch, t = 6,11, ddl = 14,2, P < 0,0001, bilatéral). »
- « La valeur mesurée a diminué en moyenne de 7,31 après traitement (IC 95 % 5,61 à 9,01 ;
  test t apparié, t = 9,75, ddl = 9, P < 0,0001 bilatéral ; n = 10 sujets). »
- Non paramétrique : « médiane 5,27 contre 6,52 ; test de Mann-Whitney, U = 3, P exact
  < 0,0001 ; décalage de Hodges-Lehmann 1,36 (IC 95 % 0,77 à 1,79). »

Indiquez toujours le test (Student ou Welch, apparié ou non), le caractère uni- ou bilatéral,
les effectifs et la différence avec son IC, pas seulement le P.

### Pièges fréquents

- **Choisir le test après avoir vu les résultats** (Welch ou Student, uni- ou bilatéral,
  paramétrique ou non) : décidez avant l'analyse.
- **P unilatéral a posteriori** : si l'effet va dans le sens opposé à celui annoncé, le P
  unilatéral est grand (> 0,5) et l'effet ne peut pas être déclaré significatif.
- **Ignorer l'appariement** : un test non apparié sur des données appariées perd souvent
  beaucoup de puissance ; inversement, apparier des groupes indépendants est faux.
- **Pseudo-réplication** : plusieurs mesures d'un même animal ne sont pas n animaux ; utilisez
  la moyenne par animal ou le test t emboîté.
- **Conclure à l'absence d'effet** parce que P > 0,05 : regardez l'IC de la différence ; s'il
  est large, l'étude ne permet pas de conclure.
- **Confondre SD et SEM** : « SEM of the difference » n'est pas la dispersion des données.
- **Mann-Whitney n'est pas un test de médianes** quand les distributions n'ont pas la même
  forme ; et il ne corrige pas un problème d'indépendance.
- **Kolmogorov-Smirnov unilatéral** : Variance calcule toujours un P bilatéral pour ce test.
- **Données résumées** : seuls les tests t non appariés sont possibles, et l'onglet
  « Residuals » est alors vide.

---

## Tests sur un échantillon

Cette analyse compare chaque colonne d'une table **Un facteur** à une valeur théorique fixée à
l'avance (μ0) : test t sur un échantillon, test t sur les logarithmes (rapport de la moyenne
géométrique à la valeur théorique) ou test des rangs signés de Wilcoxon. Elle répond à des
questions comme « le rapport mesuré diffère-t-il de 1 ? », « le pourcentage du contrôle
diffère-t-il de 100 ? ». Chaque jeu de données analysé est testé séparément et occupe une
colonne des résultats.

### Quand l'utiliser

- La valeur de référence est une constante connue sans erreur (valeur théorique, norme,
  rapport attendu de 1, 100 % du contrôle), et non la moyenne d'un autre groupe mesuré : dans
  ce cas il faut un test à deux échantillons.
- Test t : valeurs compatibles avec une loi normale. Test sur les logarithmes : valeurs
  positives, asymétriques, effet multiplicatif (rapports, facteurs de variation). Wilcoxon :
  données non normales ou ordinales, distribution symétrique autour de sa médiane.
- Un test t apparié équivaut à un test t sur un échantillon des différences avec μ0 = 0.

### Hypothèses et vérifications

- Observations indépendantes (plan d'expérience).
- Test t : distribution normale de la population (ou effectif suffisant) ; vérifiez la forme
  des données avec **Analyse › Décrire et explorer › Tests de normalité** ou un graphe des valeurs individuelles.
- Test sur les logarithmes : toutes les valeurs et μ0 doivent être > 0.
- Wilcoxon : distribution continue et symétrique autour de la médiane ; le test porte alors
  sur la médiane.

> **Attention** : quand les données ont été normalisées par rapport à un contrôle de la même
> expérience (contrôle = 100 %), le contrôle a lui aussi une variabilité, perdue par la
> normalisation. Comparer les valeurs normalisées à 100 avec ce test peut alors surestimer la
> significativité ; il vaut mieux analyser les valeurs brutes appariées (test t sur les
> rapports).

### Pas à pas dans Variance

1. Table **Un facteur**, une colonne par échantillon, valeurs brutes (les données résumées
   moyenne/SD/N ne conviennent pas : chaque cellule de résultat affiche alors un message
   d'erreur).
2. **Analyse › Comparer des groupes › Tests sur un échantillon**.
3. Onglet « Options » :
   - « Test » : « Test t sur un échantillon », « Test t sur un échantillon, sur les logarithmes (rapport) » ou
     « Test des rangs signés de Wilcoxon » ;
   - « Valeur hypothétique » : μ0 (0 par défaut) ;
   - « Wilcoxon : les valeurs égales à la valeur hypothétique sont traitées par la méthode de Pratt » :
     traitement des valeurs égales à μ0 (sinon elles sont écartées) ;
   - « Valeur P » : « Bilatéral », « Unilatéral (second groupe supérieur) » (ici : l'échantillon
     est supérieur à μ0) ou « Unilatéral (second groupe inférieur) » (inférieur à μ0) ;
   - « Niveau de confiance (%) », « Seuil de signification (alpha) », chiffres et style des P.
4. Onglet « Jeux de données » : cochez les colonnes à tester, puis **OK**.

### Calculs

**Test t sur un échantillon** (n valeurs, moyenne ȳ, écart-type s) :

```
SE = s / √n
t  = (ȳ − μ0) / SE              ddl = n − 1
P bilatéral = 2 · Prob(T ≥ |t|) ;  « greater » : Prob(T ≥ t) ;  « smaller » : Prob(T ≤ t)
IC de l'écart (ȳ − μ0) :  (ȳ − μ0) ± t* · SE,   t* = quantile 1 − (1 − C)/2 de t(n − 1)
```

**Test t sur les logarithmes.** Avec u_i = log10(x_i) :

```
t = ( ū − log10 μ0 ) / ( s_u / √n )            ddl = n − 1
rapport = 10^ū / μ0  (moyenne géométrique / valeur théorique)
IC du rapport = 10^(bornes de l'IC de ū − log10 μ0)
```

La ligne « Actual mean / median » affiche toutefois la moyenne arithmétique des valeurs
brutes.

**Test de Wilcoxon.** d_i = x_i − μ0, puis exactement la même procédure que le test de
Wilcoxon apparié (section précédente) : rangs des |d_i|, W+ et W−, P exact (loi de W+) sans
ex æquo ni zéro et pour au plus 50 différences non nulles, sinon approximation normale avec
correction des ex æquo et sans correction de continuité ; les valeurs égales à μ0 sont écartées
ou traitées par la méthode de Pratt selon la case cochée. Variance affiche W = W+ − W−.

Pour ce test, « Discrepancy » vaut médiane − μ0, tandis que l'intervalle affiché (« 95% CI »)
est l'intervalle de confiance de la médiane estimée par Hodges-Lehmann (moyennes de Walsh des
x_i), exprimé **dans les unités des données** et non comme un écart à μ0 : pour obtenir l'IC de
l'écart, retranchez μ0 aux deux bornes.

### Lire les résultats

L'onglet « Résultats » a une colonne par jeu de données :

- « Theoretical value » (μ0), « Actual mean / median » (moyenne pour les tests t, médiane pour
  Wilcoxon), « Number of values » ;
- sous le titre du test : « t » et « df » (tests t) ou « W (signed rank sum) »
  (Wilcoxon), « P value », « Significance code », « Significant (alpha=0.05)? » ;
- « Size of the discrepancy » : « Discrepancy » (moyenne − μ0 ou médiane − μ0) ou
  « Ratio (geometric mean / theoretical) » (test sur les logarithmes), puis l'intervalle de
  confiance (voir la remarque ci-dessus pour Wilcoxon).

Un IC de l'écart qui contient 0 (ou un IC du rapport qui contient 1) correspond à un P
bilatéral ≥ 1 − C. Pour Wilcoxon, Variance n'indique pas ici si le P est exact.

Le dernier onglet, « Résumé des résultats », énonce le test de chaque colonne en phrases : l'écart entre la moyenne (la médiane pour Wilcoxon, la moyenne géométrique pour le test sur les logarithmes) et la valeur théorique, avec son intervalle de confiance, la valeur P, la probabilité d'un écart aussi grand si la population avait cette valeur, et la conclusion.

### Exemple travaillé

Données d'exemple « Deux groupes (test t) », μ0 = 5 (« Valeur hypothétique »), test t :

```
Wild type : n = 12   ȳ = 5,250917   s = 0,349428   SE = 0,349428 / √12 = 0,100871
t = (5,250917 − 5) / 0,100871 = 2,4875      ddl = 11      P = 0,0302
t*(0,975 ; 11) = 2,2010  →  IC 95 % de l'écart = 0,2509 ± 0,2220 = [0,0289 ; 0,4729]
Knock-out : écart 1,5276   t = 8,352   ddl = 9   P < 0,0001   IC 95 % [1,114 ; 1,941]
```

Test sur les logarithmes : moyenne géométrique / 5 = 1,048 pour Wild type (IC 95 % 1,003 à
1,095 ; t = 2,350, P = 0,0385).

Test de Wilcoxon pour Wild type : les écarts à 5 sont 0,584 ; 0,303 ; 0,128 ; −0,164 ; 0,718 ;
0,605 ; 0,206 ; 0,238 ; 0,235 ; −0,568 ; 0,348 ; 0,378. Rangés par valeur absolue, les deux
écarts négatifs ont les rangs 2 (−0,164) et 9 (−0,568) : W− = 11, W+ = 78 − 11 = 67,
W = 67 − 11 = 56. Sans ex æquo, le P est exact : 55 des 2¹² = 4 096 combinaisons de signes
donnent W+ ≤ 11, d'où P bilatéral = 2 × 55/4 096 = 0,0269. Variance affiche
« Discrepancy » = 5,2705 − 5 = 0,2705 et « 95% CI » = 5.036 to 5.466 (IC de la médiane, soit
0,036 à 0,466 pour l'écart à 5).

### Rédiger les résultats

« La valeur moyenne des souris sauvages (5,25 ± 0,35, moyenne ± SD, n = 12) était supérieure à
la valeur théorique de 5 (écart 0,25 ; IC 95 % 0,03 à 0,47 ; test t sur un échantillon,
t = 2,49, ddl = 11, P = 0,030, bilatéral). »

### Pièges fréquents

- Utiliser ce test pour comparer à la moyenne d'un autre groupe mesuré (il faut alors un test
  à deux échantillons).
- Comparer à 100 des valeurs normalisées au contrôle de la même expérience (voir l'encadré).
- Choisir μ0 après avoir regardé les données.
- Lire l'IC du test de Wilcoxon comme un IC de l'écart : c'est l'IC de la médiane.
- Tester plusieurs colonnes sans tenir compte de la multiplicité des tests.

---

## Tests d’équivalence et de non-infériorité

Cette analyse montre qu'un groupe **est équivalent** ou **n'est pas inférieur** à une référence,
à une marge près fixée d'avance. Le test t habituel ne sait pas le faire : il cherche une
différence, et un P élevé dit seulement qu'il n'en a pas trouvé. Ici, l'hypothèse à rejeter est
que l'effet atteint ou dépasse la marge. L'effet est la différence des moyennes ou le rapport
des moyennes géométriques, comme dans les études de bioéquivalence.

### Quand l'utiliser

- **Équivalence** : montrer qu'une nouvelle méthode, une nouvelle formulation ou un générique
  donne le même résultat que la référence, ni trop bas ni trop haut.
- **Non-infériorité** : montrer qu'un traitement plus simple, mieux toléré ou moins cher ne fait
  pas moins bien que le traitement de référence de plus d'une marge tolérée. Faire mieux n'est
  pas un problème : une seule marge suffit.
- **Supériorité d'au moins une marge** : le même test, avec une marge du côté favorable (par
  exemple une marge basse de +5 quand les valeurs hautes sont les meilleures).
- Pour chercher une différence, utilisez **Comparaisons de deux groupes**. Pour comparer deux méthodes
  de mesure sujet par sujet, voyez Bland-Altman (chapitre « Comparaison de méthodes et courbes
  ROC »).

### Choisir la marge

La marge est la plus grande différence qui resterait sans importance en pratique. Elle se
justifie par des arguments cliniques, biologiques ou réglementaires, et se fixe **avant** de voir
les données. En bioéquivalence, la règle est un rapport compris entre 0,80 et 1,25 pour l'aire
sous la courbe et la concentration maximale ; ce sont les valeurs par défaut du rapport. Pour
une différence, il n'y a pas de valeur par défaut raisonnable : Variance demande la marge.

### Hypothèses et vérifications

- Celles du test t correspondant : observations indépendantes, distribution à peu près normale
  des valeurs (des différences, pour des données appariées), ou de leurs logarithmes pour un
  rapport. L'onglet « Residuals » aide à en juger.
- Un rapport demande des valeurs toutes positives.
- L'étude doit être capable de montrer une différence s'il y en a une. Des mesures imprécises
  élargissent l'intervalle et empêchent de conclure ; des données de mauvaise qualité (patients
  qui n'ont pas pris le traitement, erreurs d'attribution) rapprochent les groupes et font
  conclure à tort à l'équivalence.

### Pas à pas dans Variance

1. Table **Un facteur**, une colonne par groupe. Pour des données appariées ou croisées, une
   ligne par sujet. Des moyennes saisies avec leur SD et leur effectif conviennent aussi, pour la
   différence entre groupes indépendants.
2. **Analyse › Comparer des groupes › Tests d'équivalence et de non-infériorité**.
3. Onglet « Plan expérimental » : « Groupes indépendants, contre un groupe de référence », « Données
   appariées ou croisées, contre un groupe de référence » ou « Chaque groupe contre une valeur de référence » ;
   puis le « Groupe de référence » ou la « Valeur de référence ». Pour des groupes indépendants,
   « Écarts types des groupes » : « Peuvent différer (Welch) » (par défaut) ou « Supposés
   égaux ».
4. Onglet « Marges » : « Ce que le test doit montrer » (équivalence, ou non-infériorité selon que
   les valeurs hautes ou basses sont les meilleures), « Comparer » (la différence des moyennes ou
   le rapport des moyennes géométriques) et les marges, pour **groupe − référence** ou
   **groupe / référence**. Une perte tolérée de 5 s'écrit −5 comme marge basse.
5. Onglet « Options » : « Seuil de signification (alpha) », le seuil de **chaque** test unilatéral.
   0,05 est l'usage en bioéquivalence ; les essais de non-infériorité prennent le plus souvent
   0,025, soit un intervalle de confiance à 95 %.

Avec plus de deux colonnes, chaque groupe est comparé à la référence, dans sa propre colonne de
résultats. Les P ne sont pas corrigés pour le nombre de groupes.

### Calculs

Soit D la différence groupe − référence, ES son erreur type et ν ses degrés de liberté : ceux du
test t non apparié (Welch ou variances égales), apparié ou à un échantillon, décrits dans les
sections précédentes. Avec les marges Δ₁ (basse) et Δ₂ (haute) :

```
H0 : D ≤ Δ₁   contre D > Δ₁ :   t₁ = (D − Δ₁) / ES      P₁ = Prob(T > t₁)
H0 : D ≥ Δ₂   contre D < Δ₂ :   t₂ = (D − Δ₂) / ES      P₂ = Prob(T < t₂)

Équivalence                              P = max(P₁ ; P₂)
Non-infériorité, valeurs hautes meilleures   P = P₁
Non-infériorité, valeurs basses meilleures   P = P₂
IC à 100(1 − 2α) % :  D ± t*(1 − α ; ν) · ES
```

Les deux tests de l'équivalence (TOST, Schuirmann, 1987) doivent être significatifs l'un et
l'autre ; c'est pourquoi le plus grand des deux P est celui de l'analyse, sans correction de
multiplicité. Conclure à partir de P revient à regarder l'intervalle à 100(1 − 2α) % : il y a
équivalence quand il est tout entier entre les marges, non-infériorité quand il ne franchit pas
la marge.

**Rapport.** Le calcul porte sur les logarithmes des valeurs et des marges ; l'effet et son
intervalle sont ensuite ramenés à l'échelle du rapport. La différence des moyennes des
logarithmes est le logarithme du rapport des moyennes géométriques.

### Lire les résultats

L'onglet « Equivalence results » a une colonne par groupe comparé à la référence :

- les moyennes (géométriques pour un rapport) et les effectifs ;
- « Size of the effect » : la différence ou le rapport, et son intervalle au niveau 1 − 2α. **À
  lire en premier**, en le comparant aux marges ;
- « Equivalence (two one-sided t tests) » ou « Non-inferiority (one-sided t test) » : les marges,
  les t et les P, puis la décision ;
- « Usual test of a difference (two-tailed t test) » : le test t habituel, pour situer les deux
  réponses l'une par rapport à l'autre.

| Test d'équivalence | Test habituel | Lecture |
|---|---|---|
| significatif | non significatif | équivalent |
| significatif | significatif | équivalent : une différence existe, mais trop petite pour compter |
| non significatif | significatif | différent, sans pouvoir exclure un écart supérieur à la marge |
| non significatif | non significatif | on ne peut rien conclure : l'étude est trop imprécise |

La table de sortie « Forest plot » représente les effets et leurs intervalles ; ajoutez-y deux
lignes verticales aux marges. L'onglet « Résumé des résultats » énonce la conclusion de chaque
comparaison en phrases.

### Exemple travaillé

Exemple intégré « Bioéquivalence de deux comprimés chez les mêmes volontaires (test d’équivalence) »
(table Un facteur) : l'aire sous la courbe des concentrations (ng·h/mL) de 14 volontaires qui ont
pris le comprimé de référence et le nouveau. Choisissez « Données appariées ou croisées, contre un
groupe de référence » et « Le rapport des moyennes géométriques », avec les marges 0,8 et 1,25.

```
Moyennes géométriques : 2103 (référence) et 1940 (nouveau)      rapport = 0,9223
Moyenne des ln(nouveau / référence) = −0,08084    s = 0,11139    ES = 0,11139 / √14 = 0,02977
t*(0,95 ; 13) = 1,7709  →  IC à 90 % = exp(−0,08084 ± 0,05272) = [0,875 ; 0,972]
t₁ = (−0,08084 − ln 0,8)  / 0,02977 =   4,780      P₁ = 0,0002
t₂ = (−0,08084 − ln 1,25) / 0,02977 = −10,21       P₂ < 0,0001      P = 0,0002
```

L'intervalle est tout entier entre 0,80 et 1,25 : les deux comprimés sont bioéquivalents. Le test
habituel trouve pourtant une différence (t = −2,715, P = 0,018) : l'exposition est bien un peu
plus basse avec le nouveau comprimé, d'environ 8 %, mais cet écart est sans importance au regard
des marges.

Analysées à tort comme deux groupes indépendants, les mêmes données donnent un IC à 90 % de 0,771
à 1,104 : il sort des marges, et on ne pourrait pas conclure. Le plan croisé compare chaque
volontaire à lui-même et élimine les différences entre personnes.

### Rédiger les résultats

« Le rapport des moyennes géométriques de l'AUC (nouveau comprimé / référence) était de 0,92
(IC à 90 % 0,87 à 0,97), compris entre les marges de bioéquivalence de 0,80 et 1,25 (deux tests t
appariés unilatéraux sur les logarithmes, t(13) = 4,78, P = 0,0002). »

Donnez toujours la marge, sa justification, le niveau de l'intervalle et le seuil α.

### Pièges fréquents

- Conclure à l'équivalence parce que le test t habituel donne P > 0,05.
- Choisir la marge après avoir vu les données, ou la prendre assez large pour conclure.
- Se tromper de sens : la différence est **groupe − référence**. Vérifiez quel groupe est la
  référence et si les valeurs hautes ou basses sont les meilleures.
- Lire l'intervalle à 95 % alors que α = 0,05 : celui qui correspond au test est à 90 %.
- Passer de la non-infériorité à l'équivalence, ou changer de marge, après coup. En revanche, une
  fois la non-infériorité montrée, tester ensuite la supériorité sur le même intervalle ne
  demande pas de correction.
- Analyser un essai croisé comme deux groupes indépendants. L'analyse appariée ne tient pas
  compte d'un effet de période ou de séquence, que les dossiers réglementaires demandent
  d'examiner à part.

---

## Tests t ligne par ligne

Cette analyse réalise un test de comparaison de deux groupes **par ligne** d'une table
**Deux facteurs** (par exemple un test par gène, par protéine ou par temps de mesure), puis corrige
la multiplicité des tests, soit en contrôlant le taux de fausses découvertes (FDR), soit en
contrôlant le risque de commettre au moins une erreur dans la famille de tests (FWER). Elle
produit un tableau d'un test par ligne et un « volcano plot ».

### Quand l'utiliser

- Vous avez beaucoup de variables mesurées dans les deux mêmes groupes (données omiques,
  panels de cytokines…) et chaque ligne pose une question distincte. Le contrôle du FDR
  (méthodes « FDR ») convient au criblage, où l'on accepte une petite proportion de fausses
  découvertes ; le contrôle du FWER (Holm-Šídák, Šídák, Bonferroni) convient quand une seule
  fausse conclusion serait grave.
- Si les lignes sont les niveaux d'un facteur expérimental (doses, temps) et que l'interaction
  vous intéresse, préférez l'ANOVA à deux facteurs, qui utilise toutes les données pour estimer
  la variance.

### Hypothèses et vérifications

- Celles du test choisi pour chaque ligne (indépendance, normalité ; égalité des écarts-types
  pour les tests de Student), voir la section des tests t.
- « Test t non apparié, même ET supposé pour toutes les lignes » suppose en plus que **toutes les lignes**
  ont le même écart-type : la variance est alors estimée sur l'ensemble de la table, avec
  beaucoup plus de degrés de liberté. C'est puissant si l'hypothèse est vraie, trompeur sinon
  (variables d'échelles différentes).
- Les procédures de Benjamini-Hochberg et à deux étapes supposent des P indépendants ou à
  dépendance positive ; Benjamini-Yekutieli reste valide sous toute forme de dépendance.
- Chaque ligne doit avoir au moins 2 valeurs dans chacun des deux groupes, sinon elle est
  ignorée.

### Pas à pas dans Variance

1. Table **Deux facteurs** : une ligne par variable (libellé de ligne = nom du gène, du temps…), un
   jeu de données par groupe, réplicats dans les sous-colonnes (« Réplicats côte à côte » dans la fenêtre Démarrer). En apparié, le réplicat i de A correspond au réplicat i de B.
2. **Analyse › Comparer des groupes › Tests t ligne par ligne**.
3. Onglet « Plan expérimental » :
   - « Premier jeu de données (A) », « Deuxième jeu de données (B) » : les deux groupes (différence B − A) ;
   - « Plan » : « Non apparié » ou « Apparié (les réplicats sont appariés) » ; en apparié, le test
     est toujours un test t apparié par ligne (le choix « Test » est ignoré) ;
   - « Test » : « Test t de Welch (variance propre à chaque ligne) » (par défaut), « Test t
     non apparié, même ET supposé pour toutes les lignes », « Test t non apparié par ligne (même ET dans
     les deux groupes) » ou « Test de Mann-Whitney (non paramétrique) ».
4. Onglet « Comparaisons multiples » :
   - « Comparaisons multiples » : « FDR, méthode en deux étapes de Benjamini, Krieger et Yekutieli »
     (par défaut), « FDR : Benjamini et Hochberg », « FDR : Benjamini et Yekutieli »,
     « Holm-Šídák », « Hochberg (ascendant) », « Šídák-Bonferroni », « Bonferroni-Dunn » ou
     « Aucune correction » ;
   - « FDR souhaité (Q, %) ou alpha (%) » : Q pour les méthodes FDR, α pour les autres, en
     pourcentage (**1 % par défaut**).
5. Onglet « Options » : chiffres significatifs et style des P (tous les P de cette analyse
   sont bilatéraux). **OK**.

### Calculs

Pour chaque ligne, avec les valeurs de A et de B de cette ligne :

- **Welch** : test t de Welch (variance propre à chaque groupe, ddl de Welch-Satterthwaite).
- **Student par ligne** : test t non apparié avec variance commune des deux groupes de la
  ligne, ddl = n_A + n_B − 2.
- **Écart-type commun à toutes les lignes** :

```
s²  = Σ (cellules ayant ≥ 2 valeurs) Σ (y − ȳ_cellule)²  /  Σ (n_cellule − 1)
ddl = Σ (n_cellule − 1)                      (même ddl pour toutes les lignes)
SE  = √[ s² · (1/n_A + 1/n_B) ]      t = (ȳ_B − ȳ_A) / SE
```

- **Apparié** : test t apparié sur les paires de la ligne, le réplicat i de A avec le réplicat i
  de B ; une paire dont une valeur manque est écartée (il faut au moins 2 paires complètes).
- **Mann-Whitney** : comme dans la section des tests t (P exact sans ex æquo, sinon
  approximation normale) ; la colonne « Difference » donne alors la différence des médianes
  (B − A), « t ratio / U » la statistique U, et SE et df restent vides.

Tous les P sont bilatéraux. Les m P obtenus (une ligne testée = un P) sont ensuite ajustés.
Avec p(1) ≤ p(2) ≤ … ≤ p(m) les P triés par ordre croissant :

```
Bonferroni-Dunn       p_aj = min(1 ; m · p)
Šídák-Bonferroni      p_aj = 1 − (1 − p)^m
Holm-Šídák            p_aj(i) = max sur j ≤ i de [ 1 − (1 − p(j))^(m − j + 1) ]   (descendant)
Hochberg              p_aj(i) = min sur j ≥ i de min(1 ; (m − j + 1) · p(j))         (ascendant)
Benjamini-Hochberg    q(i) = min sur j ≥ i de min(1 ; m · p(j) / j)
Benjamini-Yekutieli   q(i) = min sur j ≥ i de min(1 ; c(m) · m · p(j) / j)
                      avec c(m) = 1 + 1/2 + … + 1/m
```

**Méthode à deux étapes de Benjamini, Krieger et Yekutieli (BKY).** Au niveau Q :

```
1. q* = Q / (1 + Q)
2. r1 = nombre de rejets de la procédure de Benjamini-Hochberg au niveau q*
3. si r1 = 0 : aucun rejet ; si r1 = m : toutes les hypothèses sont rejetées
4. sinon m0 estimé = m − r1, puis procédure ascendante de seuils i · q* / m0
   (Benjamini-Hochberg au niveau q* · m / m0)
```

Le q value d'un P est le plus petit Q pour lequel la procédure rejette ce test. Variance le
calcule par dichotomie (60 itérations) sur le nombre de rejets. Comme la méthode estime le
nombre m0 d'hypothèses nulles vraies, un q value peut être **plus petit** que le P
correspondant : c'est une propriété normale des procédures adaptatives.

Décision : « Discovery? » (méthodes FDR) ou « Significant? » (autres méthodes) vaut **Yes**
si le q value (ou le P ajusté) est ≤ Q/100 (ou α/100).

### Lire les résultats

L'onglet « Multiple t tests » commence par « Correction: … » (nom de la méthode), puis une ligne
par ligne testée : « Discovery? » ou « Significant? », « P value » (non ajusté), « q value »
ou « Adjusted P », « Mean of … » pour A et pour B, « Difference » (B − A), « SE of
difference », « t ratio / U » et « df ».

Déclarer des découvertes au seuil Q = 1 % signifie qu'en moyenne, au plus 1 % environ des
découvertes déclarées devraient être fausses ; ce n'est pas le risque d'erreur de chaque ligne.

La table de sortie « Volcano plot » (graphe en points créé automatiquement) donne, pour chaque
ligne, la différence en X, et −log10(P) et −log10(P ajusté) en Y : les points les plus hauts et
les plus éloignés de 0 en X sont les différences à la fois grandes et nettes.

### Exemple travaillé

Données d'exemple de la table Deux facteurs (« ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) ») :
trois doses en lignes, Male (A) et Female (B), trois réplicats. Réglages par défaut (Welch,
BKY, Q = 1 %). Ligne Placebo : Male 20,96 ; 20,26 ; 19,82 et Female 22,09 ; 24,29 ; 24,01.

```
ȳ_A = 20,3467   s_A² = 0,33053   q_A = s_A²/3 = 0,11018
ȳ_B = 23,4633   s_B² = 1,43413   q_B = s_B²/3 = 0,47804
SE  = √(0,11018 + 0,47804) = 0,7670      t = 3,1167 / 0,7670 = 4,064
ddl = 0,58822² / (0,11018²/2 + 0,47804²/2) = 2,875      P = 0,0291
```

Variance donne :

| Ligne | P value | q value | Difference | t ratio / U | df | Discovery? |
|---|---|---|---|---|---|---|
| Placebo | 0.0291 | 0.0198 | 3.117 | 4.064 | 2.875 | No |
| Low dose | 0.0136 | 0.0138 | 6.563 | 8.462 | 2.004 | No |
| High dose | 0.0009 | 0.0028 | 11.07 | 9.997 | 3.613 | Yes |

Les q values se retrouvent à la main. Les P triés sont 0,000924 ; 0,013605 ; 0,029110 (m = 3).
Le premier rejet exige p(1) ≤ q*/3, soit q* = 0,002771 et Q = q*/(1 − q*) = 0,00278. Avec
r1 = 1, m0 estimé = 2 et la seconde étape rejette le deuxième test si p(2) ≤ 2q*/2, soit
q* = 0,013605 et Q = 0,01379. Le troisième est rejeté (toujours avec r1 = 1) si
p(3) ≤ 3q*/2, soit q* = 0,019407 et Q = 0,01979 : ce q value est inférieur au P de 0,0291.
Au seuil Q = 1 %, seule la dose forte est une découverte.

Avec « Test t non apparié, même ET supposé pour toutes les lignes », la variance commune est estimée sur
les six cellules (ddl = 12) : les P deviennent 0,0046, 9,3 × 10⁻⁶ et 3,5 × 10⁻⁸, et les trois
lignes sont des découvertes avec Benjamini-Hochberg à Q = 5 %. Le gain vient des degrés de
liberté (12 au lieu de 2 à 4), à condition que l'écart-type soit vraiment le même partout.

### Rédiger les résultats

« Les deux sexes ont été comparés à chaque dose par un test t de Welch ; le taux de fausses
découvertes a été contrôlé à Q = 1 % par la procédure à deux étapes de Benjamini, Krieger et
Yekutieli. Seule la dose forte présentait une différence (11,1 ; q = 0,003). »

### Pièges fréquents

- Oublier que le seuil par défaut est **Q = 1 %** et non 5 %.
- Présenter les P non ajustés comme résultats après avoir corrigé.
- Confondre FDR et FWER : un q value de 0,01 ne veut pas dire « 1 % de risque que cette ligne
  soit un faux positif ».
- Choisir « même ET supposé pour toutes les lignes » pour des variables d'unités ou d'ordres de grandeur
  différents.
- Avec 2 ou 3 réplicats par groupe, le test de Welch a très peu de degrés de liberté et peu de
  puissance ; le test de Mann-Whitney ne peut pas descendre sous P = 0,1 avec 3 valeurs contre 3.

---

## ANOVA à un facteur

L'analyse de variance à un facteur compare les moyennes de trois groupes ou plus (colonnes
d'une table **Un facteur**). Variance propose dans la même analyse : l'ANOVA ordinaire, les ANOVA
de Brown-Forsythe et de Welch (écarts-types inégaux), l'ANOVA sur les logarithmes, l'ANOVA à
mesures répétées avec correction de Geisser-Greenhouse, le modèle à effets mixtes (REML) pour
les mesures répétées incomplètes, les tests non paramétriques de Kruskal-Wallis et de Friedman,
les tests d'égalité des variances (Brown-Forsythe, Bartlett), le test de tendance linéaire et
douze méthodes de comparaisons multiples avec affichage compact par lettres.

### Quand l'utiliser

- Trois groupes ou plus définis par **un** facteur (traitements, génotypes, temps), variable
  quantitative. Avec deux groupes, l'ANOVA ordinaire équivaut au test t de Student (F = t²).
- Groupes indépendants : « Pas d’appariement (groupes indépendants) ». Mêmes sujets mesurés dans chaque
  condition, ou blocs appariés (une ligne = un sujet ou un bloc) : « Apparié ou mesures répétées (un sujet par ligne) ».
- Écarts-types très différents entre groupes : ANOVA de Welch ou de Brown-Forsythe, et
  comparaisons de Games-Howell ou Dunnett T3. Valeurs positives asymétriques : ANOVA sur les
  logarithmes. Données ordinales ou loin de la normalité : Kruskal-Wallis ou Friedman.
- Groupes ordonnés (doses croissantes) dont seule la tendance vous intéresse : test de tendance
  linéaire (paramétrique) ou test de Jonckheere-Terpstra (non paramétrique).

### Hypothèses et vérifications

1. **Indépendance** des observations (entre sujets ; entre lignes pour les mesures répétées).
2. **Normalité des résidus** : onglet « Residuals » (tests et QQ plot). L'ANOVA est assez
   robuste avec des groupes de tailles voisines et pas trop petits.
3. **Égalité des écarts-types** (ANOVA ordinaire et comparaisons qui utilisent la variance
   commune) : Variance affiche le test de Brown-Forsythe (robuste) et le test de Bartlett
   (sensible à la non-normalité). Comme pour le test F du test t, mieux vaut décider à
   l'avance ; si les écarts-types sont manifestement différents, choisissez « ET inégaux : ANOVA de Brown-Forsythe et de Welch ».
4. **Mesures répétées** : la **sphéricité** (variances égales de toutes les différences entre
   conditions) est rarement vérifiée ; la correction de Geisser-Greenhouse (par défaut) la rend
   inutile. Le modèle mixte à intercept aléatoire suppose une symétrie composée (même
   corrélation entre toutes les conditions).
5. **Kruskal-Wallis** : échantillons indépendants, distributions de même forme si l'on veut
   conclure sur les médianes. **Friedman** : lignes complètes et indépendantes.

### Pas à pas dans Variance

1. Table **Un facteur**, une colonne par groupe, valeurs brutes (les données résumées ne sont pas
   acceptées : message « one-way ANOVA needs raw replicate values »). Pour des mesures répétées,
   une ligne par sujet (« Valeurs appariées, un sujet par ligne »). Exemple : données « Trois groupes (ANOVA à un facteur) ».
2. **Analyse › Comparer des groupes › ANOVA à un facteur**.
3. Onglet « Plan expérimental » :
   - « Plan expérimental » : « Pas d’appariement (groupes indépendants) » ou « Apparié ou mesures répétées (un sujet par ligne) » ;
   - « Distribution des résidus » : « Gaussienne : ANOVA », « Log-normale :
     ANOVA sur les logarithmes » ou « Non gaussienne : test non paramétrique (Kruskal-Wallis / Friedman) » ;
   - « Test non paramétrique indépendant » : « Test de Kruskal-Wallis (toute différence) » ou
     « Test de Jonckheere-Terpstra (tendance ordonnée entre colonnes) » (avec l'option
     « Hypothèse alternative (Jonckheere-Terpstra) » : bilatérale, croissante ou décroissante) ;
   - « ET supposés égaux » : « ET égaux : ANOVA ordinaire » ou « ET inégaux : ANOVA de Brown-Forsythe et de Welch » (ajoute ces deux tests ; groupes indépendants seulement).
4. Onglet « Plan à mesures répétées » (mesures répétées) :
   - « Mesures répétées : méthode d’analyse » : « Modèle à effets mixtes si des
     valeurs manquent, sinon ANOVA à mesures répétées (recommandé) » (par défaut), « ANOVA à mesures répétées (GLM) :
     les sujets ayant des valeurs manquantes sont exclus » ou « Modèle à effets mixtes (REML) » ;
   - « Mesures répétées : supposer la sphéricité ? » : « Supposée : aucune correction » ou « Non supposée : correction de Geisser-Greenhouse » (par défaut).
5. Onglet « Comparaisons multiples » :
   - « Comparaisons multiples » : « Pas de comparaisons multiples », « Chaque paire de moyennes de colonnes » (par défaut), « Chaque moyenne de colonne contre une colonne témoin » ou « Tendance linéaire des moyennes d’une colonne à l’autre » ;
   - « Colonne témoin » : la colonne témoin (comparaisons au témoin) ;
   - « Test » (liste) : « Tukey (recommandé pour toutes les paires) », « Šídák », « Bonferroni »,
     « Holm-Šídák », « Hochberg (ascendant) », « Dunnett (comparaison au témoin) », « LSD
     de Fisher (sans correction) »,
     « Newman-Keuls (déconseillé) », « Games-Howell (ET inégaux) », « Dunnett T3 (ET
     inégaux) », « FDR, méthode en deux étapes de Benjamini, Krieger et Yekutieli », « FDR : Benjamini
     et Hochberg », « FDR : Benjamini et Yekutieli ». Avec la comparaison au témoin, Tukey est
     remplacé automatiquement par Dunnett ;
   - « Calculer l’affichage compact par lettres » (cochée par défaut).
6. Onglet « Options » : « Niveau de confiance (%) », « Seuil de signification (alpha) », chiffres
   et style des P. **OK**.

### Calculs

**ANOVA ordinaire.** k groupes, n_j valeurs y_ij dans le groupe j, moyennes ȳ_j, N = Σ n_j,
ȳ moyenne générale de toutes les valeurs :

```
SS_entre  = Σ_j n_j · (ȳ_j − ȳ)²              ddl = k − 1
SS_intra  = Σ_j Σ_i (y_ij − ȳ_j)²              ddl = N − k
SS_total  = SS_entre + SS_intra                ddl = N − 1
MS = SS / ddl        F = MS_entre / MS_intra
P = Prob( F(k − 1, N − k) ≥ F )                R² = SS_entre / SS_total
```

**Test de Brown-Forsythe (égalité des variances).** On calcule z_ij = |y_ij − médiane_j|
puis la statistique F de l'ANOVA à un facteur sur les z_ij, ddl (k − 1, N − k).

**Test de Bartlett** (groupes d'au moins 2 valeurs, variances s_j² non nulles) :

```
s_p² = Σ (n_j − 1)·s_j² / (N − k)
C    = 1 + [ Σ 1/(n_j − 1) − 1/(N − k) ] / [ 3(k − 1) ]
B    = [ (N − k)·ln s_p² − Σ (n_j − 1)·ln s_j² ] / C        P = Prob( χ²(k − 1) ≥ B )
```

**ANOVA de Welch** :

```
w_j = n_j / s_j²     W = Σ w_j     ȳ_w = Σ w_j·ȳ_j / W
A   = Σ w_j·(ȳ_j − ȳ_w)² / (k − 1)
Λ   = Σ (1 − w_j/W)² / (n_j − 1)
F_W = A / [ 1 + 2(k − 2)·Λ / (k² − 1) ]       ddl1 = k − 1     ddl2 = (k² − 1) / (3Λ)
```

**ANOVA de Brown-Forsythe** (statistique F*) :

```
F*   = Σ n_j·(ȳ_j − ȳ)² / Σ (1 − n_j/N)·s_j²
c_j  = (1 − n_j/N)·s_j² / Σ_i (1 − n_i/N)·s_i²
ddl1 = k − 1        ddl2 = 1 / Σ [ c_j² / (n_j − 1) ]          (Satterthwaite)
```

Avec des effectifs égaux, F* a la même valeur que F ; seul ddl2 change. L'ANOVA de Welch,
l'ANOVA de Brown-Forsythe et le test de Bartlett n'utilisent que les groupes d'au moins deux
valeurs (une valeur seule n'a pas de variance).

**Test de tendance linéaire** (ANOVA ordinaire, au moins 3 groupes ; les groupes reçoivent les
scores x_j = 1, 2, …, k dans l'ordre des colonnes) :

```
x̄_w = Σ n_j·x_j / N
S_xy = Σ n_j·(x_j − x̄_w)·(ȳ_j − ȳ)        S_xx = Σ n_j·(x_j − x̄_w)²
pente = S_xy / S_xx          SS_tendance = S_xy² / S_xx
F = SS_tendance / MS_intra,  ddl (1, N − k)          R² = SS_tendance / SS_total
```

**Option lognormale.** Toutes les valeurs (> 0) sont remplacées par leur log10 avant
l'analyse : moyennes, différences et IC des résultats sont alors en unités log10 (une
différence d de logarithmes correspond à un rapport 10^d).

**ANOVA à mesures répétées** (lignes complètes seulement ; n sujets × k conditions) :

```
SS_total   = Σ_i Σ_j (y_ij − ȳ)²               ddl = nk − 1
SS_traitement = n · Σ_j (ȳ_.j − ȳ)²            ddl = k − 1
SS_sujets  = k · Σ_i (ȳ_i. − ȳ)²               ddl = n − 1
SS_résidu  = SS_total − SS_traitement − SS_sujets     ddl = (n − 1)(k − 1)
F = MS_traitement / MS_résidu          F_appariement = MS_sujets / MS_résidu
R² = SS_traitement / (SS_traitement + SS_résidu)
```

**Correction de Geisser-Greenhouse.** S est la matrice k × k des covariances entre colonnes
(dénominateur n − 1), s̄_d la moyenne de sa diagonale, s̄ la moyenne de tous ses éléments et
s̄_i. la moyenne de la ligne i :

```
ε = k²·(s̄_d − s̄)² / [ (k − 1)·( Σ_ij s_ij² − 2k·Σ_i s̄_i.² + k²·s̄² ) ]     borné à [1/(k − 1) ; 1]
P corrigé = Prob( F(ε·(k − 1), ε·(n − 1)(k − 1)) ≥ F )
```

Le F n'est pas modifié ; seuls ses degrés de liberté sont multipliés par ε. Variance calcule ε
à partir de la matrice doublement centrée (c_ij = s_ij − s̄_i. − s̄_.j + s̄) : même valeur, sans
la perte de chiffres du dénominateur développé. Si cette matrice est nulle (données additives en
sujets et conditions), ε = 1.

**Modèle à effets mixtes (REML).** Toutes les valeurs présentes sont utilisées, y compris
celles des sujets incomplets :

```
y_ij = μ + τ_j + u_i + e_ij       u_i ~ N(0, σ²_s) (sujet)      e_ij ~ N(0, σ²)
```

Les effets fixes sont codés par une constante et k − 1 indicatrices (la première colonne sert
de référence). Avec λ = σ²_s/σ², σ² est « profilé » et la vraisemblance restreinte (REML) est
maximisée sur λ ≥ 0 : grille sur ln λ de −12 à 8 par pas de 0,5, prolongée au-delà de 8 tant
que la vraisemblance augmente (variance résiduelle très petite), affinage par section dorée, puis
recherche du point où la pente de la vraisemblance s'annule (méthode de Brent), qui situe le
maximum à la précision des calculs, et comparaison avec λ = 0, conservé sauf si le maximum
augmente la vraisemblance de plus de 10⁻¹² en valeur relative. Si les valeurs sont exactement additives en sujets et conditions, la
variance résiduelle est nulle et la vraisemblance restreinte n'a pas de maximum : le modèle est
refusé (« no residual variance »). Le test des conditions est un test de Wald :

```
F = β̂' · [Cov(β̂)]⁻¹ · β̂ / (k − 1)     (β̂ = les k − 1 effets des conditions)
ddl1 = k − 1        ddl2 = N_valeurs − N_sujets − (k − 1)
```

Avec des données complètes, ce F est celui de l'ANOVA à mesures répétées sans correction. Le
modèle suppose une symétrie composée et n'applique pas de correction de Geisser-Greenhouse.
L'efficacité de l'appariement est testée par le rapport de vraisemblance
χ² = 2·(ℓ_REML − ℓ_REML avec σ²_s = 0), avec P = ½·Prob(χ²(1) ≥ χ²) (la valeur 0 est à la
frontière de l'espace des paramètres). ℓ_REML est la log-vraisemblance restreinte complète,
constante −(N − p)/2·ln 2π comprise (p = nombre d'effets fixes) : c'est la valeur que donnent lme4
ou SAS. Les ddl2 ci-dessus ne sont pas les approximations de Satterthwaite ou de Kenward-Roger
d'autres logiciels (lmerTest dans R, SAS) : la statistique F est la même, son P peut différer.

**Kruskal-Wallis** (toutes les valeurs rangées ensemble, rangs moyens pour les ex æquo ; R_j
somme des rangs du groupe j) :

```
H = [ 12 / (N(N + 1)) ] · Σ ( R_j − n_j(N + 1)/2 )² / n_j
  = [ 12 / (N(N + 1)) ] · Σ R_j² / n_j − 3(N + 1)
H corrigé = H / [ 1 − Σ(t³ − t) / (N³ − N) ]          P = Prob( χ²(k − 1) ≥ H )
```

Variance calcule la première forme : elle vaut exactement 0 quand les rangs moyens sont
égaux, alors que la seconde laisse un bruit d'arrondi qui éloigne le P de 1.

Si toutes les valeurs sont égales, les rangs n'apportent aucune information et le test n'est
pas calculé.

**Friedman** (rangs à l'intérieur de chaque ligne ; n lignes complètes, k colonnes, R_j somme
des rangs de la colonne j) :

```
Fr = [ 12·Σ R_j² − 3·n²·k·(k + 1)² ] / [ n·k·(k + 1) − Σ(t³ − t) / (k − 1) ]
P  = Prob( χ²(k − 1) ≥ Fr )
```

Ces deux P viennent de l'approximation par la loi du χ² (Variance affiche « Approximate »).

**Jonckheere-Terpstra** (groupes indépendants ordonnés selon l'ordre des colonnes, 1 < 2 < … < k) :

```
J      = Σ_{i < j} U_{ij}      où U_{ij} compte les paires (x dans i, y dans j) avec y > x (+1) ou y = x (+0,5)
E[J]   = (N² − Σ n_i²) / 4
Var[J] = [ N(N − 1)(2N + 5) − Σ n_i(n_i − 1)(2n_i + 5) − Σ t_m(t_m − 1)(2t_m + 5) ] / 72
       + [ Σ n_i(n_i − 1)(n_i − 2) · Σ t_m(t_m − 1)(t_m − 2) ] / [ 36 N(N − 1)(N − 2) ]
       + [ Σ n_i(n_i − 1) · Σ t_m(t_m − 1) ] / [ 8 N(N − 1) ]
z      = (J − E[J]) / √Var[J]
```

Sans ex æquo et pour N ≤ 100, Variance calcule la loi nulle **exacte** par convolution des lois
exactes de Mann-Whitney (Harding, 1984) ; sinon elle utilise l'approximation normale avec la
variance corrigée des ex æquo ci-dessus. Par exemple, sur trois groupes ordonnés
`{1,1 ; 2,3 ; 3,0}`, `{2,8 ; 4,1 ; 5,2}` et `{4,9 ; 6,3 ; 7,5}` (sans ex æquo, N = 9), J = 25
(sur 27), P exact bilatéral = 0,00952 (tendance croissante exacte P = 0,00476).

**Test de Dunn** (après Kruskal-Wallis, Jonckheere-Terpstra ou Friedman), pour chaque paire :

```
Kruskal-Wallis : SE = √{ [ N(N + 1)/12 − Σ(t³ − t) / (12(N − 1)) ] · (1/n_i + 1/n_j) }
Friedman       : SE = √[ k(k + 1) / (6n) ]        (rangs moyens = R_j / n)
z = (rang moyen_i − rang moyen_j) / SE           P = 2·Prob(Z ≥ |z|)
```

Les P sont ajustés par la méthode choisie quand elle s'applique à des P quelconques : Šídák,
Holm-Šídák, Hochberg, les méthodes FDR (q values) ou aucune correction avec « LSD de Fisher
(sans correction) ». Les méthodes propres aux moyennes (Tukey, Dunnett, Newman-Keuls, Games-Howell,
Dunnett T3) et Bonferroni donnent la correction de Bonferroni (× nombre de comparaisons),
l'usage pour le test de Dunn. Comme dans les autres tableaux de comparaisons multiples,
« Significant? » vaut **Yes** si le P ajusté est ≤ α.

**Comparaisons multiples après ANOVA.** Pour la paire (i, j), avec MSE et ddl_erreur tirés de
l'ANOVA (MS_intra et N − k ; MS_résidu et (n − 1)(k − 1) en mesures répétées ; σ² et ddl2 du
modèle mixte) :

```
différence = ȳ_i − ȳ_j      SE = √[ MSE · (1/n_i + 1/n_j) ]      t = différence / SE
P non ajusté = 2·Prob( T(ddl_erreur) ≥ |t| )
```

| Test | P ajusté | Intervalle de confiance |
|---|---|---|
| Tukey (Tukey-Kramer si n inégaux) | Prob(Q(k, ddl) ≥ q), q = √2·abs(t) | différence ± q*(k, ddl)/√2 · SE |
| Šídák | 1 − (1 − p)^m | t à 1 − α_S/2, α_S = 1 − C^(1/m) |
| Bonferroni | min(1, m·p) | t à 1 − (1 − C)/(2m) |
| Holm-Šídák | pas à pas descendant (section précédente) | aucun (SE affiché) |
| Hochberg | pas à pas ascendant (section précédente) | aucun (SE affiché) |
| Dunnett | 1 − Prob(max abs(T_j) ≤ abs(t)) | différence ± c·SE |
| LSD de Fisher | p (aucun ajustement) | t à 1 − (1 − C)/2 |
| Newman-Keuls | Prob(Q(r, ddl) ≥ q) | aucun |
| Games-Howell | Prob(Q(k, ddl_ij) ≥ q), SE de Welch | différence ± q*(k, ddl_ij)/√2 · SE |
| Dunnett T3 | module maximum studentisé (m, ddl_ij) | différence ± c_SMM·SE |
| FDR (BKY, BH, BY) | q values (section précédente) | aucun |

Précisions :

- m est le nombre de comparaisons de la famille ; Q(k, ddl) est l'étendue studentisée de
  k moyennes. Variance calcule ses probabilités et quantiles par intégration numérique
  (Gauss-Legendre) et dichotomie, sans table.
- **Dunnett** : les statistiques T_j des m comparaisons au témoin suivent une loi t
  multivariée de corrélations ρ_jl = λ_j·λ_l, λ_j = √(n_j / (n_j + n_0)), où n_0 est
  l'effectif du témoin ; le P et la valeur critique bilatérale c (telle que
  Prob(max abs(T_j) ≤ c) = C) sont obtenus par intégration numérique, ce qui reste exact avec des
  effectifs inégaux. Dunnett n'a de sens qu'avec la comparaison au témoin.
- **Newman-Keuls** : r est le nombre de moyennes couvertes par la paire dans la liste ordonnée
  des moyennes ; chaque paire est jugée sur son propre P, sans la règle d'arrêt séquentielle de
  la méthode classique. Cette méthode ne contrôle pas le risque d'erreur de la famille.
- **Games-Howell et Dunnett T3** n'utilisent pas MSE : SE = √(s_i²/n_i + s_j²/n_j) et ddl_ij
  de Welch-Satterthwaite pour chaque paire ; Dunnett T3 utilise la loi du module maximum
  studentisé de m comparaisons indépendantes (valeur critique c_SMM).
- « Significant? » (ou « Discovery? ») vaut **Yes** si le P ajusté (ou q) est ≤ α. Les IC
  utilisent le « Niveau de confiance (%) » : décision et IC ne concordent que si C = 1 − α.

**Affichage compact par lettres.** Quand toutes les paires sont comparées et que la case est
cochée, Variance construit les lettres par l'algorithme « insérer et absorber » de Piepho
(2004) à partir des paires significatives : deux groupes qui partagent une lettre ne sont pas
significativement différents. Les lettres (minuscules) sont attribuées dans l'ordre des
colonnes.

### Lire les résultats

ANOVA ordinaire, onglet « ANOVA results » :

- « ANOVA summary » : « F », « P value », « Significance code », « Means differ significantly at α = 0.05 », « R squared » ;
- avec l’option « ET inégaux : ANOVA de Brown-Forsythe et de Welch » : « Brown-Forsythe ANOVA test » (« F* », « DFn »,
  « DFd », « P value ») et « Welch's ANOVA test » (« W », « DFn », « DFd », « P value ») ;
- « Brown-Forsythe test (equal variances) » : « F », « DFn », « DFd », « P value », « SDs differ significantly at α = 0.05 » (avec le α choisi à la place de 0,05) ;
- « Bartlett's test » : « Bartlett's statistic (corrected) », « DF », « P value ».

Onglet « ANOVA table » : « SS », « DF », « MS », « F », « DFd » (ddl du dénominateur de F,
ceux du numérateur étant dans « DF »), « P value » pour
« Between groups », « Within groups (residual) » et « Total ». Onglet « Test
for linear trend » (si demandé) : « Slope » (variation de la moyenne d'une colonne à la
suivante), « R squared », « F (1, DFd) », « P value », « Is there a linear trend
(P < 0.05)? ».

Mesures répétées (ANOVA) : « Repeated measures ANOVA » avec « Sphericity assumed (equal variances of the differences) », « F », « P value » (corrigé par Geisser-Greenhouse si la
correction est demandée), « Geisser-Greenhouse's epsilon », « R squared » ; puis « Effectiveness of the matching » (« F », « P value », « Significant matching at α »).
L'onglet « ANOVA table » a les lignes « Between groups », « Between subjects (rows) », « Residual » et « Total » ; ses F et P sont ceux du test **sans** correction.

Modèle mixte : « Mixed-effects model (REML) » (« F », « DFn », « DFd », « P value »…), « Random
effects » (« SD of subjects », « Variance of subjects », « SD of the residual », « Variance of
the residual »), « Effectiveness of the matching » (« Chi-square (likelihood ratio) »,
« P value »), « Data summary » (« Subjects (rows) », « Number of values analysed »,
« Missing values », « Restricted log-likelihood »).

Non paramétrique : « Kruskal-Wallis test » ou « Friedman test » (« P value », « P value method », « Medians differ significantly at α = 0.05 », « Number of groups »,
statistique), « Data summary » (« Mean rank of … ») ; onglet « Comparaisons multiples » avec
« Dunn's multiple comparisons test (…) », colonnes « Difference of mean ranks », « Significant? »,
« Summary », « Adjusted P Value ».

Comparaisons multiples (ANOVA) : onglet « Comparaisons multiples » (« Mean Diff. », IC ou « SE of difference », « Significant? » ou « Discovery? », « Summary », « Adjusted P Value » ou « q
value ») ; onglet « Multiple comparisons (details) » (« Mean Diff. », « SE of difference », « t or
q » (q pour Tukey, Games-Howell et Newman-Keuls, t sinon), « DF », « Unadjusted P » ; les
colonnes « Mean 1 » et « Mean 2 » sont laissées vides) ; onglet « Lettres de groupes ».

Autres sorties : onglets « Residuals » et « Statistiques descriptives » (pas d'onglet Residuals
pour les tests non paramétriques), tables « Forest plot: multiple comparisons (95% CI) »,
« Residuals: QQ plot » et « Forest plot: data set means (95% CI) » (chaque moyenne avec son IC
t, ȳ ± t*(n − 1)·SEM).

Interprétation : un P global petit indique que toutes les moyennes ne sont pas égales, sans dire
lesquelles diffèrent ; ce sont les comparaisons multiples (ou le test de tendance) qui
répondent à cette question. Inversement, des comparaisons peuvent être significatives avec un
F global non significatif, ou l'inverse : les deux approches ne testent pas la même hypothèse.

Le dernier onglet, « Résumé des résultats », énonce le test en phrases : la part de la variance due aux différences entre groupes (R²), la valeur P, la probabilité d'observer des différences aussi grandes si tous les groupes avaient la même moyenne (la même distribution pour Kruskal-Wallis et Friedman), la conclusion et, en mesures répétées, l'efficacité de l'appariement.

### Exemple travaillé

Données d'exemple « Trois groupes (ANOVA à un facteur) » (8 valeurs par groupe) :

```
Control   : 36.4  34.64 33.55 31.72 37.23 36.53 34.04 34.23
Treated A : 42.22 37.2  42.92 43.11 41.01 45.49 40.41 41.22
Treated B : 48.38 55.87 53.1  54.66 54.52 46.43 52.28 55.34
```

Calcul à la main :

```
ȳ_1 = 34,7925   ȳ_2 = 41,6975   ȳ_3 = 52,5725   ȳ = 43,0208
s² = 3,3478 ; 5,8188 ; 11,7649
SS_entre = 8 × [ (−8,2283)² + (−1,3233)² + 9,5517² ] = 1285,53      ddl = 2
SS_intra = 7 × (3,3478 + 5,8188 + 11,7649)          = 146,52       ddl = 21
F = (1285,53/2) / (146,52/21) = 642,76 / 6,9772 = 92,12         P = 4,0 × 10⁻¹¹
R² = 1285,53 / 1432,05 = 0,8977
```

Comparaisons de Tukey : SE = √(6,9772 × (1/8 + 1/8)) = 1,3207. Pour Control vs. Treated A,
différence −6,905, t = −5,228, q = √2 × 5,228 = 7,394 ; la valeur critique q*(0,95 ; 3 ; 21)
vaut 3,5646, d'où une demi-largeur d'IC de 3,5646/√2 × 1,3207 = 3,329. Variance affiche :

```
Tukey multiple comparisons test
                          Mean Diff.  95% CI              Significant?  Summary  Adjusted P Value
Control vs. Treated A     -6.905      -10.23 to -3.576    Yes           ***      0.0001
Control vs. Treated B     -17.78      -21.11 to -14.45    Yes           ****     <0.0001
Treated A vs. Treated B   -10.88      -14.2 to -7.546    Yes           ****     <0.0001
```

et les lettres a, b, c (les trois groupes diffèrent deux à deux). Les variances ne diffèrent
pas nettement (Brown-Forsythe F(2, 21) = 0,805, P = 0,46 ; Bartlett 2,59, P = 0,27). Avec
« ET inégaux : ANOVA de Brown-Forsythe et de Welch » : Welch W(2 ; 13,26) = 83,64, P = 3,0 × 10⁻⁸ ;
Brown-Forsythe F*(2 ; 16,72) = 92,12 (égal à F, effectifs égaux). Comparaison au témoin
(Dunnett) : valeur critique c = 2,370, P ajustés 6,8 × 10⁻⁵ et 1,7 × 10⁻¹¹. Test de tendance :
pente 8,89 par colonne, F(1, 21) = 181,2, P < 0,0001.

Kruskal-Wallis sur les mêmes données : sommes des rangs 37, 99 et 164 (rangs moyens 4,625 ;
12,375 ; 20,5), H = 12/(24 × 25) × (37² + 99² + 164²)/8 − 3 × 25 = 20,165, P = 4,2 × 10⁻⁵.
Dunn : SE = √(24 × 25/12 × 2/8) = 3,536 ; Control vs. Treated A : z = −7,75/3,536 = −2,19,
P = 0,0284, ajusté × 3 = 0,085 (non significatif), alors que Tukey le déclarait significatif :
les tests sur les rangs perdent de la puissance avec de petits groupes.

Mesures répétées : tapez ce tableau (6 sujets en lignes, 3 conditions T1, T2, T3) et choisissez
« Apparié ou mesures répétées (un sujet par ligne) » :

```
T1: 45 42 36 39 51 44      T2: 50 42 41 35 55 49      T3: 55 45 43 40 59 56
```

```
SS_total = 858,94   SS_traitement = 143,44   SS_sujets = 658,28   SS_résidu = 57,22
F = (143,44/2) / (57,22/10) = 71,72 / 5,722 = 12,53     ddl (2, 10)    P sans correction = 0,0019
ε = 0,638  →  ddl corrigés (1,28 ; 6,38)  →  P (Geisser-Greenhouse) = 0,0090
Appariement : F = 131,66 / 5,722 = 23,01 (5, 10), P < 0,0001      R² = 0,715
```

Tukey (MSE = 5,722, ddl = 10) : T1 vs. T2 P = 0,22 ; T1 vs. T3 P = 0,0015 ; T2 vs. T3
P = 0,026 ; lettres a, a, b. Le modèle mixte forcé donne le même F (12,53 ; ddl 2 et 10),
σ²_s = 41,98, σ² = 5,722, χ² d'appariement 16,1 (P < 0,0001). Si vous effacez la valeur de T3
du 4e sujet, le réglage par défaut passe au modèle mixte : F(2, 9) = 12,76, P = 0,0024, avec 17
valeurs. Le test de Friedman donne Fr = 10,17 (correction pour l'ex æquo du 2e sujet),
P = 0,0062.

### Rédiger les résultats

« Les trois groupes différaient (ANOVA à un facteur, F(2, 21) = 92,1, P < 0,0001, R² = 0,90).
Les comparaisons de Tukey montraient que chaque traitement augmentait la valeur par rapport au
témoin (Treated A : +6,9, IC 95 % 3,6 à 10,2 ; Treated B : +17,8, IC 95 % 14,5 à 21,1) et que B
dépassait A (+10,9, IC 95 % 7,5 à 14,2) ; P ajustés : 0,0001 pour Treated A contre le témoin,
< 0,0001 pour les deux autres comparaisons. »

En mesures répétées : « ANOVA à mesures répétées avec correction de Geisser-Greenhouse
(ε = 0,64) : F(1,28 ; 6,38) = 12,5, P = 0,009. »

### Pièges fréquents

- **Enchaîner des tests t** entre toutes les paires au lieu d'une ANOVA suivie de comparaisons
  multiples corrigées.
- **Choisir la méthode de comparaison après avoir vu les résultats** ; LSD de Fisher et
  Newman-Keuls ne protègent pas contre les faux positifs de la famille.
- **Tukey pour comparer au témoin** : utilisez la comparaison au témoin (Dunnett), plus
  puissante ; inversement, Dunnett avec « Chaque paire de moyennes de colonnes » n'a pas de sens.
- **Écarts-types inégaux** : cocher « ET inégaux : ANOVA de Brown-Forsythe et de Welch » ne
  change pas le test de comparaisons multiples ; choisissez vous-même Games-Howell ou Dunnett
  T3.
- **Ignorer l'appariement** de mesures répétées, ou traiter des réplicats techniques comme des
  sujets (voir l'ANOVA emboîtée).
- **Valeurs manquantes en mesures répétées** : avec « Repeated measures ANOVA (GLM) », les
  sujets incomplets sont exclus de l'ANOVA mais les moyennes utilisées par les comparaisons
  multiples incluent toutes les valeurs ; gardez le réglage par défaut (modèle mixte).
- **Lire l'onglet « ANOVA table » des mesures répétées** : son P n'est pas corrigé ; le P
  corrigé est dans « ANOVA results ».
- **Option lognormale avec appariement** : l'onglet « Residuals » est alors calculé sur les
  valeurs non transformées ; examinez plutôt les résidus des logarithmes vous-même.
- **Test de tendance** : il suppose des scores 1, 2, 3… également espacés dans l'ordre des
  colonnes ; il ne tient pas compte de doses réelles inégalement espacées.

---

## ANOVA à deux facteurs

L'ANOVA à deux facteurs analyse une table **Deux facteurs** : un facteur définit les lignes (doses,
temps…), l'autre les jeux de données (sexe, génotype…), et les réplicats sont dans les
sous-colonnes. Elle teste l'effet de chaque facteur et leur **interaction** (l'effet d'un
facteur dépend-il du niveau de l'autre ?), puis compare les moyennes des cellules. Variance
traite le plan ordinaire (sommes des carrés de type III, valables avec des effectifs
inégaux), les mesures répétées sur le facteur ligne ou sur les deux facteurs (ANOVA à mesures
répétées pour un plan équilibré complet) et le modèle à effets mixtes (REML) quand des valeurs
manquent.

### Quand l'utiliser

- Deux facteurs croisés, chaque combinaison (cellule) étant observée, avec une variable
  quantitative : par exemple trois doses × deux sexes.
- Sans appariement : « Pas d’appariement : ANOVA à deux facteurs ordinaire ». Chaque sujet d'une colonne
  mesuré à toutes les lignes (suivi dans le temps, plusieurs doses chez le même animal) :
  « Chaque colonne représente un groupe de sujets mesuré à chaque ligne (MR selon le facteur des lignes) ». Chaque
  sujet mesuré dans toutes les cellules : « Les deux facteurs sont à mesures répétées ».
- Pour comparer deux groupes à chaque ligne en traitant chaque ligne comme une question
  séparée (criblage), voir plutôt les tests t multiples.

### Hypothèses et vérifications

1. Indépendance des observations (ou des sujets en mesures répétées).
2. Normalité des résidus et égalité des variances dans toutes les cellules : la variance
   résiduelle est commune à toutes les cellules. Cette analyse n'a pas d'onglet « Residuals » ;
   vérifiez visuellement la dispersion de chaque cellule (graphe des réplicats) ou analysez les
   résidus avec d'autres outils.
3. Mesures répétées : sphéricité pour le facteur répété. Variance affiche l'ε de
   Geisser-Greenhouse du facteur répété mais **n'applique pas** de correction aux P de l'ANOVA
   à deux facteurs ; un ε nettement inférieur à 1 signale des P trop optimistes.
4. Modèle mixte : intercept aléatoire par sujet (symétrie composée).

### Pas à pas dans Variance

1. Créez une table **Deux facteurs** avec des réplicats (« Réplicats côte à côte » dans la fenêtre Démarrer) ; libellés de lignes = niveaux du facteur ligne, un jeu de données par niveau du
   facteur colonne. En mesures répétées, chaque sous-colonne est un sujet : avec « MR selon le
   facteur des lignes », la sous-colonne 1 du jeu A et la sous-colonne 1 du jeu B sont deux sujets
   différents ; avec « Les deux facteurs sont à mesures répétées », la sous-colonne 1 est le même
   sujet dans tous les jeux. Exemple : « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) ».
2. **Analyse › Comparer des groupes › ANOVA à deux facteurs**.
3. Onglet « Plan à mesures répétées » :
   - « Mesures répétées » : « Pas d’appariement : ANOVA à deux facteurs ordinaire » (par défaut), « Chaque
     colonne représente un groupe de sujets mesuré à chaque ligne (MR selon le facteur des lignes) » ou « Les
     deux facteurs sont à mesures répétées » ;
   - « Mesures répétées : méthode d’analyse » : « Modèle à effets mixtes si des
     valeurs manquent, sinon ANOVA à mesures répétées (recommandé) » (le modèle mixte est utilisé dès que les cellules n'ont pas
     toutes le même nombre de valeurs), « ANOVA à mesures répétées (GLM) : les
     sujets ayant des valeurs manquantes sont exclus » ou « Modèle à effets mixtes (REML) ».
4. Onglet « Modèle » : « Ajuster le modèle complet (avec interaction) » (cochée par défaut ; décochée,
   le modèle est additif, sans interaction).
5. Onglet « Noms des facteurs » : « Nom du facteur des lignes » et « Nom du facteur des colonnes »
   (noms utilisés dans la table d'ANOVA).
6. Onglet « Comparaisons multiples » :
   - « Comparaisons multiples » : « Aucun », « Paires de cellules dans chaque ligne » (par défaut), « Paires de cellules dans chaque colonne », « Moyennes des colonnes (effet principal des colonnes) » ou « Moyennes des lignes (effet principal des lignes) » ;
   - « Test » : « Tukey », « Šídák » (par défaut), « Bonferroni », « Holm-Šídák », « Hochberg
     (ascendant) », « LSD de Fisher », « FDR, méthode en deux étapes (BKY) » ou « FDR : Benjamini
     et Hochberg » ;
   - « Famille » : « Une famille par ligne (ou par colonne) » (par défaut) ou « Une seule famille de comparaisons ».
7. Onglet « Options » : « Niveau de confiance (%) », « Seuil de signification (alpha) », chiffres
   et style des P. **OK**.

### Calculs

**Plan ordinaire : sommes des carrés de type III.** Chaque facteur est codé par des contrastes
« somme nulle » (codage d'effet : le niveau j < dernier reçoit 1 dans sa colonne, le dernier
niveau reçoit −1 partout) ; l'interaction est codée par les produits de ces colonnes. Le modèle
complet est ajusté par moindres carrés ; la somme des carrés d'un terme est l'augmentation de
la somme des carrés résiduelle quand on retire les colonnes de ce terme du modèle complet :

```
SS_terme  = SCR(modèle sans le terme) − SCR(modèle complet)
ddl_terme = rang(complet) − rang(sans le terme)
ddl_résidu = N − rang(complet)          MS_résidu = SCR(complet) / ddl_résidu
F = (SS_terme / ddl_terme) / MS_résidu         P = Prob( F(ddl_terme, ddl_résidu) ≥ F )
Share of the total variation (%) = 100 · SS_terme / SS_total
```

Avec des effectifs égaux dans toutes les cellules (a lignes, b colonnes, n réplicats), on
retrouve les formules classiques :

```
SS_lignes      = b·n · Σ_i (ȳ_i.. − ȳ)²                          ddl = a − 1
SS_colonnes    = a·n · Σ_j (ȳ_.j. − ȳ)²                          ddl = b − 1
SS_interaction = n · Σ_i Σ_j (ȳ_ij. − ȳ_i.. − ȳ_.j. + ȳ)²         ddl = (a − 1)(b − 1)
SS_résidu      = Σ_i Σ_j Σ_k (y_ijk − ȳ_ij.)²                    ddl = a·b·(n − 1)
```

Avec des effectifs inégaux, les SS de type III ne s'additionnent pas : leur somme et celle des
« Share of the total variation (%) » peuvent différer de SS_total et de 100 %.

Les sommes de carrés qui ne dépassent pas le bruit d'arrondi du calcul, (64ε)²·Σy²
(ε = 2,2·10⁻¹⁶), sont considérées comme nulles : avec des réplicats identiques dans chaque
cellule, F est alors infini (indéfini si l'effet est nul lui aussi) plutôt qu'un rapport
d'erreurs d'arrondi. La même règle s'applique à l'ANOVA à un facteur et aux mesures répétées.

**Mesures répétées, plan équilibré (GLM).** Notons A le facteur colonne (a niveaux), B le
facteur ligne (b niveaux) et s le nombre de sujets par colonne (sous-colonnes) ; Variance
utilise les s premières valeurs de chaque cellule, s étant le plus petit effectif de cellule.
Le modèle complet est toujours ajusté : le choix du modèle additif ne concerne que le plan
ordinaire et le modèle mixte. Les sommes de carrés sont calculées sur les valeurs diminuées de
la première (soustraction exacte pour des valeurs proches), le résidu directement.

« MR selon le facteur des lignes » (sujets emboîtés dans les niveaux de A, mesurés à tous les niveaux de B) :

```
SS_A, SS_B, SS_AB comme ci-dessus (n = s)
SS_sujets  = b · Σ_i Σ_k (ȳ_sujet ik − ȳ_i)²                 ddl = a·(s − 1)
SS_résidu  = SS_total − SS_A − SS_B − SS_AB − SS_sujets       ddl = a·(s − 1)·(b − 1)
F_A = MS_A / MS_sujets       F_B = MS_B / MS_résidu       F_AB = MS_AB / MS_résidu
F_sujets = MS_sujets / MS_résidu
```

« Les deux facteurs sont à mesures répétées » (les mêmes s sujets dans toutes les cellules) :

```
SS_S   = a·b · Σ_k (ȳ_k − ȳ)²                                ddl = s − 1
SS_A×S = b · Σ_i Σ_k (ȳ_ik − ȳ_i − ȳ_k + ȳ)²                 ddl = (a − 1)(s − 1)
SS_B×S = a · Σ_j Σ_k (ȳ_jk − ȳ_j − ȳ_k + ȳ)²                 ddl = (b − 1)(s − 1)
SS_résidu = SS_total − SS_A − SS_B − SS_AB − SS_S − SS_A×S − SS_B×S
                                                             ddl = (a − 1)(b − 1)(s − 1)
F_A = MS_A / MS_A×S     F_B = MS_B / MS_B×S     F_AB = MS_AB / MS_résidu     F_S = MS_S / MS_résidu
```

La ligne « Geisser-Greenhouse's epsilon (RM factor) » donne l'ε du facteur ligne (formule de
la section précédente), calculé sur la matrice de covariance intra-groupe regroupée (« MR selon
le facteur des lignes ») ou sur les moyennes sujet × niveau de B (« Les deux facteurs sont à mesures répétées »). Les P ne sont pas
corrigés.

**Modèle mixte (REML).** Même codage d'effet, intercept aléatoire par sujet, ajustement REML
comme pour l'ANOVA à un facteur ; chaque terme est testé par un F de Wald
(F = β̂'·Cov(β̂)⁻¹·β̂ / q pour les q coefficients du terme). Degrés de liberté du dénominateur
(N valeurs, S sujets, p effets fixes) :

```
« RM by row factor » : interaction et facteur ligne : N − [S + (b − 1) + (a − 1)(b − 1)]
                       facteur colonne : S − a
« Both factors »     : tous les termes : N − (S + p − 1)
```

Ce modèle n'a qu'un effet aléatoire (le sujet) : avec « Les deux facteurs sont à mesures répétées », il ne modélise pas les
interactions sujet × facteur que l'ANOVA à mesures répétées utilise comme termes d'erreur, et
ses résultats peuvent donc différer de ceux de l'ANOVA.

**Comparaisons multiples.** Chaque comparaison utilise la moyenne et l'effectif de chaque
cellule (ou de chaque colonne ou ligne entière pour les effets principaux, moyenne brute de
toutes ses valeurs), et une variance d'erreur commune : MS_résidu de l'ANOVA ordinaire, σ²
et son ddl pour le modèle mixte, MS du terme d'erreur intra-sujet (« Residual ») en mesures
répétées. SE = √[MSE·(1/n_i + 1/n_j)], t = différence/SE, puis l'ajustement choisi (voir
l'ANOVA à un facteur ; pour Tukey, k est le nombre de moyennes comparées dans la famille).
Avec « Une famille par ligne (ou par colonne) », chaque ligne (ou colonne) forme une famille ; avec
« Une seule famille de comparaisons », tous les P non ajustés sont réajustés ensemble par la
méthode correspondante (Šídák pour Tukey et Šídák, Bonferroni, Holm-Šídák, aucune pour Fisher,
FDR choisie), et les intervalles de confiance gardent la largeur calculée famille par famille.
En mesures répétées, Variance utilise le terme d'erreur intra-sujet même pour les
comparaisons entre niveaux du facteur non répété (simplification). Avec le modèle sans
interaction, ces moyennes brutes des cellules diffèrent des moyennes ajustées par le modèle que
comparent d'autres logiciels (emmeans dans R).

### Lire les résultats

Onglet « ANOVA table », colonnes « SS », « DF », « MS », « F », « DFd », « P value »,
« Summary », « Share of the total variation (%) » ; lignes « Interaction », facteur ligne, facteur colonne
(avec les noms choisis), « Residual », « Total ». En mesures répétées s'ajoutent « Subject »,
les termes « … × Subject » (deux facteurs répétés) et « Geisser-Greenhouse's epsilon (RM
factor) » ; avec le modèle mixte, seuls DF, F, P et Summary sont remplis, et une dernière
ligne « Mixed-effects model (REML) » indique le nombre de sujets et de valeurs.

Interprétez d'abord l'**interaction** : si elle est importante, l'effet d'un facteur dépend
de l'autre, et les effets principaux (moyennés sur l'autre facteur) sont difficiles à
interpréter seuls ; regardez alors les comparaisons à l'intérieur des lignes ou des colonnes.

Onglet « Cell means » : moyenne de chaque cellule. Onglet « Comparaisons multiples » : titre du
test, puis, pour chaque ligne (ou colonne, ou « Main effect »), les comparaisons « X vs. Y »
avec « Mean Diff. », IC, « Significant? », « Summary » et « Adjusted P Value » (l'IC est
vide pour Holm-Šídák et les méthodes FDR). Seules les comparaisons à l'intérieur des lignes
sont mémorisées pour annoter un graphe.

Le dernier onglet, « Résumé des résultats », reprend en phrases chaque ligne testée de la table d'ANOVA : « Is there an effect of Dose? Dose explains 80.8% of the total variance. P < 0.0001. If Dose has no overall effect, the probability of observing an effect at least this large by chance alone in an experiment of this size would be less than 0.01%. The effect is highly significant (P < 0.001). » Quand l'interaction est significative, il rappelle que les valeurs P des effets principaux sont difficiles à interpréter ; quand le modèle est ajusté sans interaction, il rappelle ce que suppose ce choix ; en mesures répétées, il dit si l'appariement a été efficace.

### Exemple travaillé

Données « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) » ; noms des facteurs « Dose » et
« Sex » :

```
              Male                    Female
Placebo       20.96 20.26 19.82       22.09 24.29 24.01
Low dose      28.02 28.09 28.09       33.08 35.37 35.44
High dose     35.61 37.4  35.36       46.69 45.95 48.95
```

Moyenne générale ȳ = 31,6378 ; moyennes des doses 21,905 ; 31,348 ; 41,660 ; moyennes des
sexes 28,179 et 35,097 ; moyennes des cellules : Placebo 20,347 et 23,463, Low dose 28,067 et
34,630, High dose 36,123 et 47,197.

```
SS_Dose = 6 × [ (21,905 − 31,638)² + (31,348 − 31,638)² + (41,660 − 31,638)² ] = 1171,53   ddl 2
SS_Sex  = 9 × [ (28,179 − 31,638)² + (35,097 − 31,638)² ]                       =  215,35   ddl 1
SS_interaction = 3 × Σ (ȳ_ij − ȳ_i − ȳ_j + ȳ)²                                  =   47,76   ddl 2
SS_résidu = Σ des carrés des écarts aux moyennes de cellule                    =   14,50   ddl 12
MS_résidu = 14,50 / 12 = 1,2083
F_interaction = (47,76/2) / 1,2083 = 19,76     P = 0,00016
F_Dose = 585,77 / 1,2083 = 484,8               P < 0,0001
F_Sex  = 215,35 / 1,2083 = 178,2               P < 0,0001
```

Les doses expliquent 80,8 % de la variation totale, le sexe 14,9 % et l'interaction 3,3 %.
L'interaction est significative : l'écart entre sexes grandit avec la dose. Comparaisons de
Šídák à l'intérieur de chaque ligne (une comparaison par ligne, donc pas d'ajustement) :
SE = √(1,2083 × (1/3 + 1/3)) = 0,8975, ddl = 12 ; Placebo : Male − Female = −3,117,
t = −3,473, P = 0,0046, IC 95 % −3,117 ± 2,1788 × 0,8975 = [−5,07 ; −1,16] ; Low dose :
−6,563, P < 0,0001 ; High dose : −11,07, P < 0,0001. Avec « Une seule famille de comparaisons »,
le P du Placebo devient 1 − (1 − 0,00461)³ = 0,0138.

Si les trois réplicats de chaque sexe étaient trois animaux suivis aux trois doses (« MR selon le
facteur des lignes »), le sexe serait testé contre la variabilité entre animaux : F(1, 4) = 105,0,
P = 0,0005 ; Dose F(2, 8) = 744,6 et interaction F(2, 8) = 30,4, P = 0,0002 ; ε = 0,568
(affiché, non appliqué).

### Rédiger les résultats

« Une ANOVA à deux facteurs (dose × sexe, n = 3 par cellule) a montré une interaction
significative (F(2, 12) = 19,8, P = 0,0002) ; la dose (F(2, 12) = 484,8) et le sexe
(F(1, 12) = 178,2) avaient aussi des effets principaux (P < 0,0001). Les femelles avaient des
valeurs plus élevées à chaque dose (comparaisons de Šídák ; différence au placebo 3,1, IC 95 %
1,2 à 5,1, P = 0,005). »

### Pièges fréquents

- Interpréter les effets principaux en présence d'une interaction forte.
- Oublier l'appariement : des mesures répétées analysées comme indépendantes donnent des P
  faux pour le facteur entre sujets et pour le facteur répété.
- Lire les P des mesures répétées comme corrigés : l'ε de Geisser-Greenhouse est seulement
  affiché.
- Additionner les « Share of the total variation (%) » d'un plan déséquilibré (SS de type III).
- Avec « Repeated measures ANOVA (GLM) » et des cellules incomplètes, Variance ne garde que
  les premières valeurs de chaque cellule : préférez le modèle mixte (réglage par défaut).
- Multiplier les familles de comparaisons sans le dire : précisez si chaque ligne est une
  famille ou si toutes les comparaisons forment une seule famille.

---

## ANOVA à trois facteurs

L'ANOVA à trois facteurs analyse une table **Deux facteurs** dont les lignes sont les niveaux du
facteur A et dont les jeux de données croisent deux autres facteurs, B et C. Elle teste les
trois effets principaux, les trois interactions d'ordre deux et l'interaction d'ordre trois,
avec des sommes des carrés de type III (valables pour des effectifs inégaux). Quand les mêmes
sujets (ou blocs) sont mesurés à plusieurs niveaux d'un, deux ou trois facteurs, elle ajuste un
modèle mixte. Elle propose sept schémas de comparaisons multiples et peut préparer une table
consolidée pour une ANOVA à deux facteurs, quand l'un des facteurs des jeux de données compte
peu.

### Quand l'utiliser

- Trois facteurs croisés, toutes les combinaisons observées avec des réplicats indépendants :
  par exemple traitement (A) × sexe (B) × génotype (C).
- Mesures répétées : le même sujet est mesuré dans plusieurs lignes, ou dans plusieurs jeux
  de données (onglet « Plan à mesures répétées »).
- Si une interaction d'ordre trois est présente, l'interaction de deux facteurs dépend du
  niveau du troisième : analysez alors les sous-tableaux (ANOVA à deux facteurs pour chaque
  niveau d'un facteur).

### Hypothèses et vérifications

- Observations indépendantes, sauf l'appariement déclaré dans l'onglet « Plan à mesures répétées » : les
  valeurs d'un même sujet partagent alors un effet aléatoire, ce qui suppose la même
  corrélation entre toutes les mesures d'un sujet (sphéricité).
- Normalité des résidus et variance commune à toutes les cellules (pas d'onglet
  « Residuals » : examinez la dispersion de chaque cellule).
- Au moins une valeur par cellule et assez de réplicats pour estimer la variance résiduelle
  (ddl_résidu = N − nombre de paramètres du modèle).

### Pas à pas dans Variance

1. Table **Deux facteurs** avec réplicats. Lignes = niveaux de A. Les jeux de données sont rangés par
   niveaux de B emboîtés dans les niveaux de C : B1C1, B2C1, B1C2, B2C2… (avec 2 niveaux de B
   et 2 de C, quatre jeux dans cet ordre). Le nombre de jeux doit être un multiple du nombre de
   niveaux de B, et au moins le double.
2. **Analyse › Comparer des groupes › ANOVA à trois facteurs**.
3. Onglet « Modèle » : « Nombre de niveaux du facteur B (jeux de données) » (2 par défaut ; l'info-bulle
   rappelle l'ordre B1C1, B2C1, B1C2, B2C2…) et « Ajuster le modèle complet (toutes les interactions) »
   (cochée par défaut ; décochée, le modèle ne contient **que les trois effets principaux**,
   sans aucune interaction).
4. Onglet « Plan à mesures répétées » (rien de coché par défaut) : « Chaque sujet est mesuré à chaque niveau
   du facteur B (même ligne et même sous-colonne) », « Chaque sujet est mesuré à chaque niveau du facteur
   C (même ligne et même sous-colonne) » et « Chaque sujet est mesuré dans chaque ligne (facteur A) ». Un
   sujet est repéré par sa sous-colonne et par les niveaux des facteurs non appariés : avec A
   apparié, la sous-colonne 2 du jeu B1C1 est le même sujet dans toutes les lignes ; avec B
   apparié, la sous-colonne 2 de la ligne 1 est le même sujet dans B1C1 et B2C1, mais un autre
   dans B1C2 et B2C2.
5. Onglet « Noms des facteurs » : « Facteur A (lignes) », « Facteur B », « Facteur C » et « Nom de l’ensemble
   apparié (sujet, bloc) » (« Subject » par défaut).
6. Onglet « Comparaisons multiples » : « Nombre de comparaisons » propose « Pas de comparaisons multiples » (par défaut), « Chaque paire de cellules », « Comparer la
   moyenne de la cellule témoin (première ligne, premier jeu de données) aux autres moyennes de cellules », « Paires de cellules ne différant que par un facteur », « Chaque cellule de la ligne 1 contre la cellule au-dessous », « Chaque paire de moyennes de lignes » et « Chaque moyenne de ligne contre une ligne témoin » (avec « Ligne témoin », 1 par défaut). « Test » :
   Tukey (par défaut), Šídák, Bonferroni, Holm-Šídák, Hochberg (ascendant), Dunnett (seulement
   pour les comparaisons avec un contrôle ; Šídák sinon), LSD de Fisher, FDR en deux étapes ou de
   Benjamini et Hochberg.
7. Onglet « Regroupement » : « Ne pas créer de table regroupée » (par défaut), « Regrouper les
   niveaux du facteur B (lignes × facteur C) » ou « Regrouper les niveaux du facteur C (lignes × facteur
   B) ».
8. Onglet « Options » : niveau de confiance, seuil α, chiffres et style des P. **OK**.

### Calculs

Même méthode que l'ANOVA à deux facteurs ordinaire : codage d'effet (somme nulle) de chaque
facteur, colonnes d'interaction = produits des colonnes des facteurs concernés, ajustement par
moindres carrés du modèle complet (constante + 7 termes), et pour chaque terme :

```
SS_terme  = SCR(modèle sans les colonnes du terme) − SCR(modèle complet)
ddl_terme = produit des (nombre de niveaux − 1) des facteurs du terme
F = MS_terme / MS_résidu          ddl (ddl_terme, N − rang du modèle complet)
P = Prob( F(ddl_terme, ddl_résidu) ≥ F )        Share of the total variation (%) = 100 · SS_terme / SS_total
```

Pour un facteur à deux niveaux dans un plan équilibré, SS = N · (différence des deux moyennes
marginales)² / 4.

**Appariement.** Avec un facteur apparié, Variance ajuste un modèle mixte par REML : les mêmes
effets fixes, plus un effet aléatoire par sujet (une constante, de variance σ²_sujet). Chaque
terme est testé par un F de Wald. Ses ddl au dénominateur sont ceux des effets intra-sujets
(N − nombre de sujets − nombre de colonnes des termes qui contiennent un facteur apparié) si le
terme contient un facteur apparié, ceux des effets inter-sujets (nombre de sujets − 1 − nombre
de colonnes des autres termes) sinon. Sur des données complètes et équilibrées avec un seul
facteur apparié, ces F sont ceux de l'ANOVA classique en parcelles divisées (effets du facteur
apparié testés contre son interaction avec les sujets, les autres contre les sujets), tant que
la variance des sujets estimée n'est pas nulle. « Effectiveness of the matching » est le test du
rapport de vraisemblance de σ²_sujet = 0 (P = moitié de la queue d'un χ² à 1 ddl, la valeur 0
étant au bord de l'espace des paramètres).

**Comparaisons multiples.** Sans appariement, chaque comparaison de deux moyennes de cellule
(ou de ligne, calculée sur toutes les valeurs de la ligne) utilise MS_résidu et ses ddl, comme
l'ANOVA à deux facteurs. Avec appariement, la différence et son erreur type sont celles du
contraste des moyennes estimées par le modèle mixte, avec les ddl intra-sujets quand les deux
cellules ne diffèrent que par des facteurs appariés, les ddl inter-sujets sinon ; Dunnett y
est remplacé par Šídák. Toutes les comparaisons forment une seule famille ; pour Tukey, k est le
nombre de moyennes qui figurent dans ses comparaisons (avec « Chaque cellule de la ligne 1 contre la
cellule au-dessous », les cellules des deux premières lignes, et non toutes celles de la table).

**Table consolidée.** Combiner les niveaux de B réunit, dans chaque ligne, toutes les valeurs
des jeux de même niveau de C en un seul jeu, titré par les titres des jeux combinés séparés
par « + » (de même pour C). La table de sortie « Combined data » est une table Deux facteurs
(lignes × niveaux restants) qui s'analyse et se représente comme les autres tables de sortie
(chapitre 5), par exemple par une ANOVA à deux facteurs.

### Lire les résultats

L'onglet « ANOVA table » liste, de haut en bas : l'interaction A × B × C, puis B × C, A × C,
A × B, puis C, B, A (avec les noms choisis), « Residual » et « Total », avec les colonnes
« SS », « DF », « MS », « F », « DFd », « P value », « Summary » et « Share of the total variation (%) ». Lisez de haut en bas : une interaction d'ordre élevé importante rend les termes
d'ordre inférieur difficiles à interpréter seuls. L'onglet « Cell means » donne la moyenne de
chaque cellule (lignes × jeux de données).

Avec appariement, les colonnes « SS », « MS » et « Share of the total variation (%) » restent vides (le
modèle mixte ne partage pas la variance totale), « DFd » donne les ddl intra- ou
inter-sujets, et le tableau se termine par « Mixed-effects model (REML) » (nombre de sujets et
de valeurs), « Random effects » (« SD of Subject », avec le nom choisi, et « SD of the
residual ») et « Effectiveness of the matching » (« Chi-square (likelihood ratio) », « P
value »).

L'onglet « Comparaisons multiples » donne, pour chaque paire (« ligne:jeu vs. ligne:jeu », ou
les libellés de ligne), « Mean Diff. », l'intervalle de confiance, « Significant? », « Summary »
et « Adjusted P Value » ; avec appariement, la ligne « Standard errors from the mixed model »
le rappelle. Les comparaisons entre cellules d'une même ligne s'ajoutent aux annotations des
graphes groupés. La table consolidée apparaît sous ⊞ « Combined data », et le dernier
onglet, « Résumé des résultats », énonce chaque terme en phrases : les interactions, puis les
effets principaux, puis l'appariement.

### Exemple travaillé

Tapez cette table Deux facteurs (2 lignes A1, A2 ; jeux « B1 C1 », « B2 C1 », « B1 C2 », « B2 C2 » ;
3 réplicats) et gardez 2 niveaux pour B :

```
        B1 C1             B2 C1             B1 C2             B2 C2
A1      10.1 11.3 9.8     12.4 13.0 12.1    11.0 10.4 11.9    15.2 14.6 15.9
A2      13.2 12.5 13.9    15.1 16.0 14.8    14.3 13.5 14.0    19.8 20.4 18.9
```

Moyennes marginales de A : A1 = (10,4 + 12,5 + 11,1 + 15,233)/4 = 12,308 et A2 = 15,533, d'où
SS_A = 24 × (15,533 − 12,308)²/4 = 6 × 3,225² = 62,40. Variance donne :

| Source | SS | DF | F | DFd | P value |
|---|---|---|---|---|---|
| A × B × C | 1 | 1 | 2.322 | 16 | 0.1471 |
| B × C | 12.18 | 1 | 28.28 | 16 | <0.0001 |
| A × C | 1.084 | 1 | 2.515 | 16 | 0.1323 |
| A × B | 1 | 1 | 2.322 | 16 | 0.1471 |
| C | 27.52 | 1 | 63.88 | 16 | <0.0001 |
| B | 74.55 | 1 | 173 | 16 | <0.0001 |
| A | 62.4 | 1 | 144.8 | 16 | <0.0001 |
| Residual | 6.893 | 16 | | | |
| Total | 186.6 | 23 | | | |

(MS_résidu = 6,893/16 = 0,4308.) Seule l'interaction B × C est nette : l'effet de B (B2 − B1)
vaut 2,1 au niveau C1 et 4,95 au niveau C2.

Si les trois réplicats de chaque jeu étaient les trois mêmes sujets mesurés en A1 et en A2
(« Chaque sujet est mesuré dans chaque ligne (facteur A) », soit 12 sujets), les F seraient
inchangés mais calculés sur 8 ddl au lieu de 16 : P = 0,1661 pour A × B × C et 0,0007 pour
B × C. La variance des sujets estimée est nulle (« SD of Subject » = 0 ; « Effectiveness of the matching » : P = 0,5000) : ces données ne montrent aucun effet sujet, et l'appariement ne
fait que coûter des degrés de liberté. Avec « Chaque cellule de la ligne 1 contre la cellule au-dessous » (Tukey), A1 − A2 vaut −2,8 dans B1 C1 et dans B2 C1 (P ajusté = 0,0107),
−2,833 dans B1 C2 (0,0100) et −4,467 dans B2 C2 (0,0005).

### Rédiger les résultats

« Une ANOVA à trois facteurs (A × B × C, n = 3 par cellule, sommes des carrés de type III) a
montré des effets principaux de A, B et C (P < 0,0001) et une interaction B × C
(F(1, 16) = 28,3, P < 0,0001) ; les autres interactions n'étaient pas significatives
(P ≥ 0,13). »

### Pièges fréquents

- Ranger les jeux de données dans le mauvais ordre (B doit varier le plus vite : B1C1, B2C1,
  B1C2, B2C2…) : les facteurs B et C seraient mélangés.
- Oublier de déclarer l'appariement (onglet « Plan à mesures répétées ») quand les mêmes sujets sont
  mesurés plusieurs fois : leurs mesures seraient traitées comme indépendantes.
- Ranger les sujets de façon incohérente : un même sujet doit occuper la même sous-colonne
  dans toutes les cellules où il est mesuré.
- Décocher « Ajuster le modèle complet (toutes les interactions) » en pensant retirer seulement
  l'interaction d'ordre trois : toutes les interactions sont retirées.
- Conclure sur un effet principal alors qu'une interaction qui le contient est forte.

---

## Analyse de covariance (ANCOVA)

L'analyse de covariance compare les moyennes de plusieurs groupes **après ajustement** sur une
variable quantitative mesurée chez chaque sujet, la **covariable** : la valeur avant traitement,
l'âge, le poids. Elle ajuste une droite par groupe, avec la même pente pour tous, et compare les
hauteurs de ces droites parallèles. L'ajustement corrige les écarts de covariable entre les
groupes et retire de la variabilité résiduelle ce que la covariable explique, ce qui rend le
test plus puissant. Variance donne les moyennes ajustées, leurs comparaisons multiples et le
test de l'hypothèse des droites parallèles.

### Quand l'utiliser

- Essai avec une mesure avant et une mesure après traitement : le groupe est comparé sur la
  valeur finale, ajustée sur la valeur initiale. C'est plus puissant que de comparer les
  valeurs finales seules ou les différences après − avant (Vickers et Altman, 2001).
- Expérience où une caractéristique mesurée avant le traitement (poids, âge, taille de la
  tumeur) influence fortement la réponse.
- Comparaison de droites quand la question porte sur leur hauteur. Pour comparer seulement les
  pentes et les ordonnées à l'origine, l'option de comparaison de **Régression linéaire simple**
  suffit (chapitre 16) : le test des groupes est le même que celui des ordonnées à l'origine.

### Hypothèses et vérifications

- **Droites parallèles** : la covariable a le même effet dans tous les groupes. La section
  « Parallel lines (equal slopes) » teste cette hypothèse. Si les pentes diffèrent, l'écart entre
  les groupes dépend de la covariable et une seule différence ajustée ne le résume plus.
- **Covariable indépendante du traitement** : elle est mesurée avant le traitement, ou ne peut
  pas en dépendre. Ajuster sur une variable que le traitement modifie efface une partie de son
  effet.
- **Relation linéaire** entre la covariable et la réponse dans chaque groupe : regardez le
  graphe.
- **Observations indépendantes**, une par sujet ; résidus à peu près normaux et de même
  variance dans tous les groupes (onglet « Residuals »).
- **Groupes comparables** : si les groupes ont des covariables qui ne se recouvrent presque
  pas, les moyennes ajustées sont lues là où certains groupes n'ont pas de données. L'ajustement
  ne remplace pas la randomisation (Miller et Chapman, 2001).

### Pas à pas dans Variance

1. Table **XY** : la covariable dans la colonne X, un **jeu de données par groupe**, une ligne
   par sujet. Chaque ligne ne remplit que la colonne de son groupe. L'exemple intégré « Pression
   artérielle avant et après trois traitements (ANCOVA) » montre cette disposition.
2. **Analyse › Comparer des groupes › Analyse de covariance (ANCOVA)**.
3. Onglet « Options » : « Réplicats » (« Chaque réplicat comme un point distinct » par défaut, ou
   « Seulement la moyenne des réplicats » quand une ligne répète la mesure d'un même sujet) ;
   « Moyennes ajustées calculées à » : « La moyenne de la covariable sur tous les groupes » (par
   défaut) ou « La valeur de X ci-dessous » ; niveau de confiance, seuil α, chiffres et style des P.
4. Onglet « Comparaisons multiples » : « Pas de comparaisons multiples », « Chaque paire de moyennes
   ajustées » (par défaut) ou « Chaque moyenne ajustée contre un groupe témoin », avec le choix du
   « Groupe témoin » ; « Test » : Tukey (par défaut), Šídák, Bonferroni, Holm-Šídák, Hochberg
   (ascendant), LSD de Fisher ou une méthode FDR ; « Calculer l’affichage compact par lettres ».
5. **OK**. Les droites parallèles s'ajoutent au graphe de la table, chacune sur l'étendue des X
   de son groupe.

Chaque groupe doit avoir au moins deux points, et la covariable doit varier dans au moins un
groupe.

### Calculs

Pour les groupes i = 1 à k, avec n_i points et N points en tout, le modèle est

```
y = a_i + b·x + erreur
```

soit une hauteur a_i par groupe et une pente commune b. À l'intérieur de chaque groupe :

```
Sxx_i = Σ (x − x̄_i)²        Sxy_i = Σ (x − x̄_i)(y − ȳ_i)
Sxx = Σ Sxx_i               b = Σ Sxy_i / Sxx
SS_résidu     = Σ_i Σ [y − ȳ_i − b(x − x̄_i)]²                 ddl = N − k − 1
SS_covariable = (Σ Sxy_i)² / Sxx                               ddl = 1
SS_groupes    = SCR(une seule droite pour tous) − SS_résidu    ddl = k − 1
F = MS_effet / MS_résidu          Êta² partiel = SS_effet / (SS_effet + SS_résidu)
```

Chaque effet est ajusté sur l'autre : ce sont les sommes des carrés de type II, égales ici à
celles de type III puisque le modèle n'a pas d'interaction (`car::Anova` dans R). Leur total ne
fait donc pas SS_total quand les moyennes de X diffèrent entre les groupes. L'erreur standard de
la pente vaut √(MS_résidu / Sxx).

**Moyennes ajustées.** Ce sont les hauteurs des droites à une même valeur x0 de la covariable
(`emmeans` dans R) :

```
moyenne ajustée_i = ȳ_i − b(x̄_i − x0)      SE = √[MS_résidu · (1/n_i + (x̄_i − x0)² / Sxx)]
```

Par défaut, x0 est la moyenne de X sur tous les points.

**Comparaisons multiples.** La différence entre deux moyennes ajustées ne dépend pas de x0 :

```
différence = (ȳ_i − ȳ_j) − b(x̄_i − x̄_j)
SE = √[MS_résidu · (1/n_i + 1/n_j + (x̄_i − x̄_j)² / Sxx)]        ddl = N − k − 1
```

Le test choisi s'applique ensuite comme pour l'ANOVA à un facteur. Deux particularités : le test
de Tukey vaut pour toutes les paires, et contre un témoin Variance le remplace par celui de
Šídák ; le test de Dunnett n'est pas proposé, car ses tables supposent des moyennes non ajustées.
Quand les moyennes de X diffèrent, le test de Tukey est une approximation (celle de Tukey-Kramer),
en général prudente.

**Droites parallèles.** Une pente b_i = Sxy_i / Sxx_i par groupe contre la pente commune, pour
les k' groupes dont la covariable varie :

```
F = [Σ Sxx_i (b_i − b)² / (k' − 1)] / [SCR(une droite par groupe) / (N − k − k')]
```

Cette section indique « Not enough points to compare the slopes » quand il reste moins d'un ddl
ou que moins de deux groupes ont une pente.

Comme pour l'ANOVA, une somme des carrés au niveau du bruit d'arrondi, (64ε)²·Σy², où ε est la
précision relative des nombres, vaut 0 ; la même règle s'applique à chaque différence entre deux
moyennes ajustées.

### Lire les résultats

- Onglet « ANCOVA results », section « Groups, adjusted for the covariate » : la réponse à la
  question principale (F, P, êta² partiel).
- Section « Covariate » : la pente commune, son IC et son test. Une covariable sans effet
  n'apporte rien à l'analyse, mais ne la fausse pas.
- Section « Parallel lines (equal slopes) » : **à lire en premier**. Un petit P remet en cause
  les moyennes ajustées.
- Onglet « ANCOVA table » : la table d'ANOVA. Onglet « Adjusted means » : effectif, moyenne de X
  et de Y, moyenne ajustée avec son erreur standard et son IC, et la pente de chaque groupe pris
  seul.
- Onglets « Comparaisons multiples », « Multiple comparisons (details) » (ici « Mean 1 » et
  « Mean 2 » sont les moyennes ajustées) et « Lettres de groupes ».
- Onglets « Residuals » et « Résumé des résultats ». Les tables « Forest plot » se représentent
  comme les autres tables de sortie.

### Exemple travaillé

Exemple intégré « Pression artérielle avant et après trois traitements (ANCOVA) » (table XY) : la
pression systolique de 30 patients avant (X) et après (Y) douze semaines de placebo, de
médicament A ou de médicament B.

| Groupe | n | Moyenne de X | Moyenne de Y | Moyenne ajustée | IC à 95 % |
|---|---|---|---|---|---|
| Placebo | 10 | 148,7 | 147,5 | 150,5 | 146,7 à 154,2 |
| Drug A | 10 | 153,7 | 145,6 | 145,4 | 141,8 à 149,0 |
| Drug B | 10 | 157,6 | 141,6 | 138,9 | 135,1 à 142,6 |

Par hasard, les patients sous B partaient de 9 mmHg plus haut que ceux sous placebo. Une ANOVA à
un facteur sur les seules pressions finales ne montre rien : F(2, 27) = 1,52, P = 0,237.
L'analyse de covariance donne une tout autre lecture :

- droites parallèles : F(2, 24) = 0,45, P = 0,644, rien ne s'oppose à l'ajustement ;
- pente commune : 0,640 (IC à 95 % 0,387 à 0,893), F(1, 26) = 27,0, P < 0,0001 ;
- groupes ajustés : F(2, 26) = 9,30, P = 0,0009, êta² partiel = 0,417.

À la main, pour B : 141,6 − 0,640 × (157,6 − 153,33) = 138,9. Comparaisons de Tukey :

| Comparaison | Différence | IC à 95 % | P ajusté |
|---|---|---|---|
| Placebo vs. Drug A | 5,10 | −1,22 à 11,4 | 0,131 |
| Placebo vs. Drug B | 11,6 | 4,89 à 18,3 | 0,0006 |
| Drug A vs. Drug B | 6,50 | 0,25 à 12,7 | 0,040 |

Le MS résiduel passe de 59,7 (ANOVA) à 30,4 : la pression initiale expliquait la moitié de la
variabilité entre patients.

### Rédiger les résultats

« Les pressions finales ont été comparées par une analyse de covariance ajustée sur la pression
initiale, dont l'effet ne différait pas entre les groupes (P = 0,64). Les moyennes ajustées
différaient (F(2, 26) = 9,30, P = 0,0009) : la pression était plus basse de 11,6 mmHg sous B que
sous placebo (IC à 95 % 4,9 à 18,3 ; P = 0,0006, test de Tukey). »

### Pièges fréquents

- Interpréter les moyennes ajustées sans regarder le test des droites parallèles ni le graphe.
- Conclure que les droites sont parallèles parce que P > 0,05 avec très peu de points : ce test a
  peu de puissance dans les petits groupes.
- Ajuster sur une variable mesurée après le traitement et que celui-ci modifie.
- Choisir la covariable après coup, parmi plusieurs, parce qu'elle donne le plus petit P.
- Mettre chaque groupe sur les mêmes lignes alors que les sujets n'ont pas la même covariable :
  chaque ligne porte une seule valeur de X.
- Attendre de l'ajustement qu'il corrige des groupes formés de façon non comparable.

---

## Test t emboîté

Le test t emboîté compare deux groupes quand chaque groupe contient plusieurs **unités
expérimentales** (animaux, cultures, patients) et que chaque unité a été mesurée plusieurs fois
(réplicats techniques). Il tient compte des deux sources de variabilité, entre unités et entre
réplicats d'une même unité, et évite ainsi la pseudo-réplication : c'est le nombre d'unités, et
non le nombre total de mesures, qui fixe la précision de la comparaison. Variance l'ajuste
par un modèle à effets mixtes (REML) et estime les composantes de la variance.

### Quand l'utiliser

- Plan hiérarchique : groupe → unités → réplicats, par exemple 2 traitements × 3 animaux ×
  4 mesures par animal. Le traitement a été attribué aux unités, pas aux mesures.
- Si vous n'avez qu'une valeur par unité, utilisez un test t ordinaire. Si les réplicats d'une
  unité sont des conditions différentes (avant/après), il s'agit de mesures répétées, pas d'un
  plan emboîté.
- Plus de deux groupes : ANOVA emboîtée (section suivante ; Variance choisit d'ailleurs le
  test d'après le nombre de groupes analysés, quel que soit le menu utilisé).

### Hypothèses et vérifications

- Unités indépendantes entre elles ; réplicats indépendants à l'intérieur d'une unité.
- Effets des unités et erreurs de mesure distribués normalement, variance résiduelle identique
  dans toutes les unités, variance entre unités identique dans les deux groupes.
- Assez d'unités : avec 3 unités par groupe, le test n'a que 4 degrés de liberté, quel que soit
  le nombre de réplicats.

### Pas à pas dans Variance

1. Table **Imbriqué** : un jeu de données par groupe, une sous-colonne par unité expérimentale,
   les réplicats techniques d'une unité les uns sous les autres dans sa sous-colonne (fenêtre
   d'accueil, type « Imbriqué », « Unités / groupe »). Exemple : « Plan emboîté
   (2 traitements × 3 animaux × 4 mesures) ».
2. **Analyse › Comparer des groupes › Test t emboîté**.
3. Onglet « Options » :
   - « Quand la variance entre sous-colonnes est estimée nulle ou négative » : « Garder le
     terme aléatoire (modèle mixte, REML ; recommandé) » (par défaut), « Retirer le terme aléatoire et
     regrouper les réplicats » ou « Autoriser une variance négative (NOBOUND, comme SAS) : analyse des
     moyennes des sous-colonnes » ;
   - « Valeur P » (bilatéral ou unilatéral), « Niveau de confiance (%) », « Seuil de
     signification (alpha) », chiffres et style des P.
4. L'onglet « Comparaisons multiples » ne sert qu'à l'ANOVA emboîtée (plus de deux groupes).
5. **OK**.

### Calculs

**Modèle mixte (option par défaut).** Pour la valeur y d'un réplicat de l'unité u du groupe g :

```
y = μ + β·[g = B] + a_u + e        a_u ~ N(0, σ²_unités)      e ~ N(0, σ²_réplicats)
```

β est la différence B − A ; le modèle est ajusté par maximum de vraisemblance restreinte
(REML), comme le modèle mixte de l'ANOVA à un facteur (optimisation de λ = σ²_unités/σ² ≥ 0).

```
t = β̂ / SE(β̂)         ddl = nombre d'unités − nombre de groupes
P = 2·Prob( T ≥ |t| )  (toujours bilatéral dans ce cas)
IC de β : β̂ ± t*·SE(β̂),  t* = quantile 1 − (1 − C)/2 de t(ddl)
coefficient de corrélation intraclasse  CCI = σ²_unités / (σ²_unités + σ²_réplicats)
test du terme aléatoire : χ² = 2·(ℓ_REML − ℓ_REML sans le terme), P = ½·Prob( χ²(1) ≥ χ² )
```

Avec le même nombre de réplicats dans chaque unité et une variance entre unités estimée
positive, ce test est identique au test t de Student sur les moyennes des unités. Dans ce mode,
l'option « Valeur P » n'est pas utilisée : le P est bilatéral.

**« Retirer le terme aléatoire et regrouper les réplicats ».** Si la variance entre unités est estimée
nulle (σ²_unités ≤ 10⁻¹⁰·σ²), le terme aléatoire est retiré et Variance calcule un test t non
apparié de Student sur tous les réplicats regroupés (ddl = N − 2, P selon l'option « Valeur
P ») ; sinon, le résultat est celui du modèle mixte.

**« Autoriser une variance négative (NOBOUND, comme SAS) ».** Test t de Student non apparié sur les
moyennes des unités (ddl = unités − 2, P selon l'option « Valeur P »), et composantes de la
variance par la méthode des moments, non bornées (elles peuvent être négatives) :

```
σ²_réplicats = Σ_unités Σ (y − ȳ_unité)² / Σ_unités (n_unité − 1)
n̄ = N / nombre d'unités
MS_unités = n̄ · [ Σ_groupes Σ (ȳ_unité − moyenne des ȳ_unité du groupe)² / Σ (unités du groupe − 1) ]
σ²_unités = (MS_unités − σ²_réplicats) / n̄
```

**Modèle mixte non estimable.** Quand les réplicats ne varient pas à l'intérieur des unités (un
seul réplicat par unité, ou des réplicats identiques), la vraisemblance restreinte n'a pas de
maximum : Variance fait alors l'analyse des moyennes des unités, comme avec NOBOUND, et la
ligne qui rappelle cette analyse s'affiche. Le test t sur les moyennes exige au moins deux
unités avec des données dans chaque groupe (la règle du test t non apparié).

### Lire les résultats

Onglet « Nested results » : « Input table », puis « Nested t test (mixed model, REML) » :
« t », « df », « P value », « Significance code », « Difference significant at α = 0.05 »,
« Difference between means (B - A) » et son IC ; « Variance components (REML) » : « Variance
between subcolumns (units) », « Variance within subcolumns (replicates) », « Intraclass
correlation », « Likelihood ratio χ² (variance between subcolumns) » et « P value (variance
between subcolumns) » (le test du terme aléatoire, en cellules numériques), et « Number of
experimental units ». Avec NOBOUND, une ligne rappelle
l'analyse des moyennes des sous-colonnes et les composantes sont celles de la méthode des
moments ; avec le retrait du terme aléatoire, une ligne l'indique.

Un CCI élevé signifie que les réplicats d'une même unité se ressemblent : ajouter des réplicats
apporte alors peu d'information, ajouter des unités en apporte beaucoup. Un test non
significatif du terme aléatoire ne justifie pas de le retirer pour « gagner » des degrés de
liberté.

### Exemple travaillé

Données « Plan emboîté (2 traitements × 3 animaux × 4 mesures) » :

```
Control : animal 1  10.44 10.35 10.2  10.64     Treated : animal 1  12.17 12.77 12.54 12.67
          animal 2  10.41 10.42 10.42 10.02               animal 2  12.7  13.17 13.41 12.85
          animal 3  10.24 10.07 10.43 10.02               animal 3  12.65 13.25 12.67 12.8
```

Moyennes des animaux : Control 10,4075 ; 10,3175 ; 10,19 (moyenne 10,305) ; Treated
12,5375 ; 13,0325 ; 12,8425 (moyenne 12,8042). Les données sont équilibrées, donc le test du
modèle mixte est celui des moyennes des animaux :

```
variance des moyennes, regroupée = (0,0238875 + 0,1247167) / 4 = 0,037151
SE = √(0,037151 × (1/3 + 1/3)) = 0,15738        différence = 2,4992
t = 2,4992 / 0,15738 = 15,88        ddl = 6 unités − 2 groupes = 4        P = 9,2 × 10⁻⁵
IC 95 % = 2,4992 ± 2,7764 × 0,15738 = [2,062 ; 2,936]
σ²_réplicats = 0,059421        MS_unités = 4 × 0,037151 = 0,148604
σ²_unités = (0,148604 − 0,059421) / 4 = 0,022296        CCI = 0,2728
```

Le test du terme aléatoire donne χ² = 1,642, P = 0,10. Un test t ordinaire sur les 24 mesures,
traitées à tort comme indépendantes, donnerait t = 22,3 avec 22 ddl : la pseudo-réplication
exagère la précision.

### Rédiger les résultats

« Les valeurs étaient plus élevées dans le groupe traité (différence 2,50 ; IC 95 % 2,06 à
2,94 ; test t emboîté, modèle mixte REML, t = 15,9, ddl = 4, P < 0,0001 ; 3 animaux par
groupe, 4 mesures par animal ; corrélation intraclasse 0,27). »

### Pièges fréquents

- Saisir chaque mesure comme une unité (une seule sous-colonne par groupe) : c'est la
  pseudo-réplication que ce test doit éviter.
- Croire que multiplier les réplicats techniques augmente la puissance autant que d'ajouter des
  unités.
- Retirer le terme aléatoire parce que son test n'est pas significatif.
- Demander un P unilatéral avec le modèle mixte : il reste bilatéral.

---

## ANOVA emboîtée à un facteur

L'ANOVA emboîtée à un facteur étend le test t emboîté à trois groupes ou plus : chaque groupe
contient plusieurs unités expérimentales, chacune mesurée plusieurs fois. Variance teste
l'effet du groupe avec un modèle à effets mixtes (REML), estime les composantes de la variance
et, avec l'option NOBOUND, fournit des comparaisons multiples sur les moyennes des unités.

### Quand l'utiliser

- Plan hiérarchique avec au moins trois groupes (par exemple 3 doses × 3 cultures × 3 puits).
- Avec deux groupes, Variance calcule le test t emboîté (même analyse).

### Hypothèses et vérifications

Les mêmes que pour le test t emboîté : unités indépendantes, normalité des effets d'unité et des
erreurs, variances identiques dans tous les groupes, nombre suffisant d'unités par groupe.

### Pas à pas dans Variance

1. Table **Imbriqué** : un jeu de données par groupe, une sous-colonne par unité, les réplicats
   dans la sous-colonne.
2. **Analyse › Comparer des groupes › ANOVA emboîtée à un facteur**.
3. Onglet « Options » : « Quand la variance entre sous-colonnes est estimée nulle ou
   négative » (mêmes trois choix que pour le test t emboîté), « Valeur P », « Niveau de
   confiance (%) », « Seuil de signification (alpha) », chiffres et style des P.
4. Onglet « Comparaisons multiples » : « Comparaisons multiples », « Colonne témoin », « Test »
   et « Calculer l’affichage compact par lettres » (mêmes choix que pour l'ANOVA à un facteur). Ces
   comparaisons ne sont calculées qu'avec l'option NOBOUND (voir les calculs).
5. **OK**.

### Calculs

**Modèle mixte (par défaut).** y = μ + τ_g + a_u + e, effets de groupe fixes (constante et g − 1
indicatrices), effet aléatoire de l'unité, ajustement REML. L'effet des groupes est testé par
un F de Wald :

```
F = β̂' · Cov(β̂)⁻¹ · β̂ / (g − 1)        ddl1 = g − 1        ddl2 = unités − groupes
```

Les composantes de la variance, le CCI et le test du rapport de vraisemblance du terme aléatoire
sont calculés comme pour le test t emboîté. Aucune comparaison multiple n'est calculée dans ce
mode.

**Retrait du terme aléatoire.** Si la variance entre unités est estimée nulle, ANOVA à un
facteur ordinaire sur tous les réplicats regroupés ; sinon, modèle mixte.

**NOBOUND.** ANOVA à un facteur ordinaire sur les moyennes des unités (ddl = g − 1 et
unités − g), puis comparaisons multiples avec MSE et ddl de cette ANOVA (méthodes de l'ANOVA à
un facteur), affichage compact par lettres, et composantes de la variance par la méthode des
moments (non bornées). Dans cette analyse, la comparaison au témoin prend toujours le premier
jeu de données comme témoin, et le choix « Tendance linéaire des moyennes d’une colonne à l’autre » ne calcule pas de test de tendance : il donne les comparaisons de toutes les
paires.

### Lire les résultats

Onglet « Nested results » : « Nested one-way ANOVA (mixed model, REML) » avec « F »,
« DFn », « DFd », « P value », « Significance code », « Significant (P < α)? », puis « Variance
components (REML) » (comme pour le test t emboîté). Avec NOBOUND : « Nested one-way ANOVA »
(F et P de l'ANOVA des moyennes d'unités), « Variance components (method of moments,
unbounded) », et les onglets « Comparaisons multiples », « Multiple comparisons (details) » et
« Lettres de groupes » décrits dans la section de l'ANOVA à un facteur.

### Exemple travaillé

Tapez cette table Imbriqué (3 groupes, 3 unités par groupe, 3 réplicats) :

```
Control : 5.1 5.4 4.9 | 6.0 5.7 6.2 | 5.5 5.2 5.6
Low     : 6.8 7.1 6.5 | 6.1 6.4 6.6 | 7.3 7.0 7.5
High    : 8.2 7.9 8.4 | 7.6 7.2 7.7 | 8.8 9.1 8.6
```

Moyennes des unités : Control 5,133 ; 5,967 ; 5,433 (moyenne 5,511) ; Low 6,800 ; 6,367 ;
7,267 (6,811) ; High 8,167 ; 7,500 ; 8,833 (8,167). Plan équilibré : le F du modèle mixte est
celui de l'ANOVA des moyennes d'unités :

```
moyenne générale = 6,8296
MS_entre = 3 × [ (5,511 − 6,830)² + (6,811 − 6,830)² + (8,167 − 6,830)² ] / 2 = 5,2898
MS_intra (entre unités d'un même groupe) = 0,27506         ddl = 9 − 3 = 6
F = 5,2898 / 0,27506 = 19,23        ddl (2, 6)        P = 0,0025
```

Composantes REML : σ²_unités = 0,2535, σ²_réplicats = 0,0648, CCI = 0,80 (χ² = 17,6,
P < 0,0001). Avec NOBOUND et Tukey (SE = √(0,27506 × 2/3) = 0,4282, ddl = 6) : Control vs. Low
−1,300 (IC 95 % −2,614 à 0,014, P = 0,052), Control vs. High −2,656 (P = 0,0020), Low vs. High
−1,356 (P = 0,044) ; lettres a, a, b.

### Rédiger les résultats

« L'effet de la dose était significatif (ANOVA emboîtée, modèle mixte REML, F(2, 6) = 19,2,
P = 0,0025 ; 3 cultures par dose, 3 puits par culture ; corrélation intraclasse 0,80). »

### Pièges fréquents

- Attendre des comparaisons multiples avec l'option par défaut : elles ne sont calculées
  qu'avec NOBOUND.
- Compter les réplicats comme des unités (ddl gonflés).
- Choisir le témoin dans « Colonne témoin » : dans cette analyse, le témoin est toujours le
  premier jeu de données.

---

## Références

Ouvrages :

- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.
- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Sokal RR, Rohlf FJ. *Biometry*, 4e éd. W. H. Freeman, 2012.
- Maxwell SE, Delaney HD. *Designing Experiments and Analyzing Data*, 2e éd. Lawrence
  Erlbaum, 2004.
- Hsu JC. *Multiple Comparisons: Theory and Methods*. Chapman & Hall, 1996.
- Huitema BE. *The Analysis of Covariance and Alternatives*, 2e éd. Wiley, 2011.
- Pinheiro JC, Bates DM. *Mixed-Effects Models in S and S-PLUS*. Springer, 2000.
- D'Agostino RB, Stephens MA (dir.). *Goodness-of-Fit Techniques*. Marcel Dekker, 1986.

Articles :

- Welch BL. The generalization of "Student's" problem when several different population
  variances are involved. *Biometrika* 1947;34:28-35.
- Welch BL. On the comparison of several mean values: an alternative approach. *Biometrika*
  1951;38:330-336.
- Satterthwaite FE. An approximate distribution of estimates of variance components.
  *Biometrics Bulletin* 1946;2:110-114.
- Brown MB, Forsythe AB. Robust tests for the equality of variances. *Journal of the American
  Statistical Association* 1974;69:364-367.
- Brown MB, Forsythe AB. The small sample behavior of some statistics which test the equality
  of several means. *Technometrics* 1974;16:129-132.
- Bartlett MS. Properties of sufficiency and statistical tests. *Proceedings of the Royal
  Society of London A* 1937;160:268-282.
- Greenhouse SW, Geisser S. On methods in the analysis of profile data. *Psychometrika*
  1959;24:95-112.
- Mann HB, Whitney DR. On a test of whether one of two random variables is stochastically
  larger than the other. *Annals of Mathematical Statistics* 1947;18:50-60.
- Wilcoxon F. Individual comparisons by ranking methods. *Biometrics Bulletin* 1945;1:80-83.
- Pratt JW. Remarks on zeros and ties in the Wilcoxon signed rank procedures. *Journal of the
  American Statistical Association* 1959;54:655-667.
- Hodges JL, Lehmann EL. Estimates of location based on rank tests. *Annals of Mathematical
  Statistics* 1963;34:598-611.
- Stephens MA. Use of the Kolmogorov-Smirnov, Cramér-von Mises and related statistics without
  extensive tables. *Journal of the Royal Statistical Society B* 1970;32:115-122.
- Kruskal WH, Wallis WA. Use of ranks in one-criterion variance analysis. *Journal of the
  American Statistical Association* 1952;47:583-621.
- Friedman M. The use of ranks to avoid the assumption of normality implicit in the analysis
  of variance. *Journal of the American Statistical Association* 1937;32:675-701.
- Dunn OJ. Multiple comparisons using rank sums. *Technometrics* 1964;6:241-252.
- Jonckheere AR. A distribution-free k-sample test against ordered alternatives. *Biometrika*
  1954;41:133-145.
- Terpstra TJ. The asymptotic normality and consistency of Kendall's test against trend, when
  ties are present in one ranking. *Indagationes Mathematicae* 1952;14:327-333.
- Harding EF. An efficient, minimal-storage procedure for calculating the Mann-Whitney U,
  generalized U and similar distributions. *Applied Statistics* 1984;33:1-6.
- Kramer CY. Extension of multiple range tests to group means with unequal numbers of
  replications. *Biometrics* 1956;12:307-310.
- Dunnett CW. A multiple comparison procedure for comparing several treatments with a control.
  *Journal of the American Statistical Association* 1955;50:1096-1121.
- Dunnett CW. Pairwise multiple comparisons in the unequal variance case. *Journal of the
  American Statistical Association* 1980;75:796-800.
- Games PA, Howell JF. Pairwise multiple comparison procedures with unequal n's and/or
  variances: a Monte Carlo study. *Journal of Educational Statistics* 1976;1:113-125.
- Šidák Z. Rectangular confidence regions for the means of multivariate normal
  distributions. *Journal of the American Statistical Association* 1967;62:626-633.
- Holm S. A simple sequentially rejective multiple test procedure. *Scandinavian Journal of
  Statistics* 1979;6:65-70.
- Benjamini Y, Hochberg Y. Controlling the false discovery rate: a practical and powerful
  approach to multiple testing. *Journal of the Royal Statistical Society B* 1995;57:289-300.
- Benjamini Y, Yekutieli D. The control of the false discovery rate in multiple testing under
  dependency. *Annals of Statistics* 2001;29:1165-1188.
- Benjamini Y, Krieger AM, Yekutieli D. Adaptive linear step-up procedures that control the
  false discovery rate. *Biometrika* 2006;93:491-507.
- Piepho HP. An algorithm for a letter-based representation of all-pairwise comparisons.
  *Journal of Computational and Graphical Statistics* 2004;13:456-466.
- Royston P. Remark AS R94: a remark on algorithm AS 181: the W-test for normality. *Applied
  Statistics* 1995;44:547-551.
- D'Agostino RB, Belanger A, D'Agostino RB Jr. A suggestion for using powerful and
  informative tests of normality. *The American Statistician* 1990;44:316-321.
- Patterson HD, Thompson R. Recovery of inter-block information when block sizes are unequal.
  *Biometrika* 1971;58:545-554.
- Self SG, Liang KY. Asymptotic properties of maximum likelihood estimators and likelihood
  ratio tests under nonstandard conditions. *Journal of the American Statistical Association*
  1987;82:605-610.
- Lazic SE. The problem of pseudoreplication in neuroscientific studies: is it affecting your
  analysis? *BMC Neuroscience* 2010;11:5.
- Cohen J. *Statistical Power Analysis for the Behavioral Sciences*, 2e éd. Lawrence Erlbaum,
  1988.
- Hedges LV, Olkin I. *Statistical Methods for Meta-Analysis*. Academic Press, 1985.
- Searle SR, Speed FM, Milliken GA. Population marginal means in the linear model: an
  alternative to least squares means. *The American Statistician* 1980;34:216-221.
- Vickers AJ, Altman DG. Analysing controlled trials with baseline and follow up
  measurements. *BMJ* 2001;323:1123-1124.
- Miller GA, Chapman JP. Misunderstanding analysis of covariance. *Journal of Abnormal
  Psychology* 2001;110:40-48.
- Piaggio G, Elbourne DR, Pocock SJ, Evans SJW, Altman DG. Reporting of noninferiority and
  equivalence randomized trials: extension of the CONSORT 2010 statement. *JAMA*
  2012;308:2594-2604.
- Schuirmann DJ. A comparison of the two one-sided tests procedure and the power approach for
  assessing the equivalence of average bioavailability. *Journal of Pharmacokinetics and
  Biopharmaceutics* 1987;15:657-680.
