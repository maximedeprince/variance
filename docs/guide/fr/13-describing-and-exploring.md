# Décrire et explorer

Ce chapitre présente les analyses de la famille **Analyse › Décrire et explorer** qui décrivent un échantillon ou une courbe : les statistiques descriptives (**Statistiques descriptives**), les tests de normalité et de lognormalité (**Tests de normalité**), les distributions de fréquences (**Distribution de fréquences**), les statistiques par ligne (**Résumé par ligne**), l'aire sous la courbe (**Aire sous la courbe**), la comparaison d'une répartition observée à une répartition attendue (**Fréquences observées et attendues**), l'analyse d'une pile de P (**Valeurs P multiples (FDR)**) et le lissage, la dérivation et l'intégration d'une courbe (**Lissage, dérivée et intégrale d’une courbe**). Les deux autres analyses de la famille sont traitées ailleurs : la corrélation au chapitre 16, l'analyse en composantes principales au chapitre 20. Les notions générales (SD et SEM, intervalles de confiance, valeur P, comparaisons multiples, styles de P) sont expliquées au chapitre 10, auquel ce chapitre renvoie.

**Décrire avant de tester.** C'est l'étape que l'on saute le plus souvent, et celle qui évite le plus d'erreurs. Le nombre de valeurs, le minimum et le maximum révèlent une erreur de saisie ou d'unité ; la comparaison de la moyenne et de la médiane, l'asymétrie, l'histogramme et le graphe QQ montrent la forme de la distribution ; les écarts-types de plusieurs groupes disent si l'égalité des variances est plausible. Un test choisi après ce regard porte sur des données comprises ; un test lancé à l'aveugle peut répondre très précisément à une question mal posée.

Les exemples utilisent les données d'exemple de la fenêtre Démarrer (« Exemple ») : table Un facteur « Deux groupes (test t) », table Deux facteurs « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) », table Variables multiples « Étude clinique (variables continues, catégorielles et issue) », tables XY « Décroissance exponentielle (cinétique) » et « Dose-réponse (log de la dose, réplicats) », table Proportions « Répartition de catégories ».

## Principes communs

- **Les données ne sont jamais modifiées.** Chaque analyse crée une feuille de résultats. Quatre analyses produisent aussi une **table de sortie** (onglet précédé de ⊞) et en tracent aussitôt le graphe : Distribution de fréquences (histogramme en barres), Tests de normalité (graphe QQ en points), Lissage, dérivée et intégrale d’une courbe (courbe en lignes) et Valeurs P multiples (FDR) (P classés, en points). Résumé par ligne (option « Statistiques de toute la ligne (tous les jeux de données) ») produit une table de sortie sans graphe : le bouton **Tracer ces résultats** de son onglet la trace, **Analyser ces résultats** l'analyse.
- **Les résultats suivent les données.** Corriger une valeur recalcule l'analyse (sauf si la case « Verrouiller les résultats (sans recalcul) » est cochée), et **Format › Paramètres d’analyse…** (Ctrl+Maj+A) rouvre ses options.
- **Seules les valeurs numériques présentes comptent.** Cellules vides, textes et valeurs exclues (**Édition › Exclure ou inclure des valeurs**, Ctrl+Maj+D) sont ignorés. Vérifiez toujours la ligne qui donne le nombre de valeurs.
- **Valeurs individuelles ou résumés.** Statistiques descriptives, Tests de normalité et Distribution de fréquences demandent des valeurs individuelles : un jeu de données saisi sous forme de moyenne, SD (ou SEM) et N est ignoré. Aire sous la courbe et Lissage, dérivée et intégrale d’une courbe utilisent la moyenne de chaque ligne (moyenne des réplicats, ou moyenne saisie).
- **Onglets communs.** L'onglet « Jeux de données » choisit les jeux de données analysés ; l'onglet « Options » contient les options propres à l'analyse, puis « Chiffres significatifs » (4 par défaut) et « Format des valeurs p » (chapitre 10).

## Statistiques descriptives

L'analyse Statistiques descriptives résume chaque jeu de données par une trentaine de grandeurs : effectif, position, dispersion, précision (SEM, intervalles de confiance), forme, moyennes géométrique, harmonique et quadratique. Elle ne fait aucun test. Les définitions et un exemple calculé à la main (colonne « Wild type ») sont au chapitre 10, section « Statistiques descriptives » ; cette section décrit l'analyse et donne un exemple sur une table Variables multiples.

### Quand l'utiliser

- **Toujours, en premier**, sur chaque jeu de données qui sera analysé : « Number of values » confirme que toutes les valeurs ont été lues, le minimum et le maximum signalent une erreur de saisie ou d'unité, la moyenne comparée à la médiane et l'asymétrie disent si les données sont à peu près symétriques.
- **Pour choisir le résumé à publier** : moyenne et SD (données symétriques), médiane et quartiles (données asymétriques ou bornées), moyenne géométrique et son facteur (données lognormales : concentrations, titres, durées).
- **Pour préparer un test** (n et SD de chaque groupe, forme) et **donner la précision d'une estimation** (IC de la moyenne, de la médiane ou de la moyenne géométrique).

### Hypothèses et vérifications

Les résumés eux-mêmes ne supposent rien. Les **intervalles de confiance** supposent des valeurs **indépendantes** tirées d'une même population : des réplicats techniques, plusieurs mesures d'un même animal ou les cellules d'une même boîte ne le sont pas, décrivez alors une valeur par unité expérimentale (par exemple la moyenne des réplicats, avec **Résumé par ligne**). L'IC de la moyenne suppose en outre une loi normale ou un n assez grand (quelques dizaines de valeurs si l'asymétrie est modérée) ; celui de la moyenne géométrique, une loi lognormale ; celui de la médiane, seulement une loi continue (il est non paramétrique). Pour vérifier la forme, regardez les valeurs individuelles, un histogramme (**Distribution de fréquences**) ou un graphe QQ (**Tests de normalité**).

### Pas à pas dans Variance

1. Affichez une table Un facteur, XY, Deux facteurs, Imbriqué ou Variables multiples et choisissez **Analyse › Décrire et explorer › Statistiques descriptives** (ou le bouton **Analyser** du ruban, puis « Statistiques descriptives » dans la fenêtre « Choisir une analyse »).
2. Onglet **Options** :
  - « Statistiques de base (min, max, quartiles, moyenne, ET, ESM) » (cochée), avec en plus l'étendue ;
  - « Intervalles de confiance » (cochée) : IC de la moyenne et de la médiane ;
  - « Avancées (CV, asymétrie, aplatissement, moyennes géométrique, harmonique et quadratique) » (cochée), avec les IC de ces moyennes et la MAD ;
  - « 10e et 90e centiles » (décochée), affichés seulement si « Statistiques de base » est cochée ;
  - « Niveau de confiance (%) » : niveau de tous les intervalles (95 par défaut, de 50 à 99,99).
3. Onglet **Jeux de données** : cochez les jeux à décrire, puis **OK**.

Ce que Variance appelle un jeu de données dépend du type de table :

| Table | Une colonne de résultats pour | Valeurs réunies |
|---|---|---|
| Un facteur | chaque colonne | toutes les lignes |
| XY | chaque jeu de données Y | toutes les lignes et tous les réplicats ; X est ignoré |
| Deux facteurs | chaque jeu de données (groupe de colonnes) | toutes les lignes et tous les réplicats |
| Imbriqué | chaque jeu de données (traitement) | toutes les sous-colonnes et toutes les lignes |
| Variables multiples | chaque variable numérique | toutes les lignes ; les variables catégorielles sont ignorées |

Si aucun jeu ne contient de valeurs individuelles (tous saisis en moyenne/SD/N, par exemple), l'analyse s'arrête sur le message « no values to describe ».

### Calculs

Les formules sont celles du chapitre 10. En résumé, avec x₍₁₎ ≤ … ≤ x₍ₙ₎ les n valeurs triées, m la moyenne, s l'écart-type et t le quantile 1 − α/2 de la loi de Student à n − 1 degrés de liberté :

```
Percentile p        h = (n + 1)·p ; x₍₁₎ si h ≤ 1 ; x₍ₙ₎ si h ≥ n ;
                    sinon x₍k₎ + (h − k)·(x₍k+1₎ − x₍k₎), k = partie entière de h
                    (type 6 de Hyndman et Fan) ; la médiane est la valeur centrale
                    ou la moyenne des deux valeurs centrales
SD, SEM             s = √( Σ(xᵢ − m)² / (n − 1) )          SEM = s / √n
IC de la moyenne    m ± t·SEM
IC de la médiane    [x₍l₎ ; x₍n−l+1₎], l = plus grand rang tel que P(B ≤ l − 1) ≤ α/2,
                    B ~ Binomiale(n ; 1/2) ; niveau réel = 1 − 2·P(B ≤ l − 1)
CV (%)              100 · s / m
Asymétrie G1        n / ((n − 1)(n − 2)) · Σ zᵢ³                    zᵢ = (xᵢ − m) / s
Aplatissement G2    n(n + 1) / ((n − 1)(n − 2)(n − 3)) · Σ zᵢ⁴ − 3(n − 1)² / ((n − 2)(n − 3))
Moy. géométrique    GM = exp(moyenne des ln xᵢ)      facteur GSD = exp(SD des ln xᵢ)
                    IC = exp(bornes de l'IC t de la moyenne des ln xᵢ)
Moy. harmonique     H = 1 / (moyenne des 1/xᵢ) ; IC = inverses des bornes de l'IC t de la
                    moyenne des 1/xᵢ (cellule vide si sa borne basse est ≤ 0)
Moy. quadratique    Q = √(moyenne des xᵢ²) ; IC = racines des bornes de l'IC t de la
                    moyenne des xᵢ² (borne basse ramenée à 0 si elle est négative)
MAD                 médiane des |xᵢ − médiane| (non multipliée par 1,4826)
```

Particularités de Variance :

- **Percentiles.** Le 10ᵉ percentile est le minimum et le 90ᵉ le maximum tant que n ≤ 9, les quartiles le sont pour n ≤ 3. Un tableur (type 7) donne d'autres valeurs sur de petits échantillons.
- **Nombre minimal de valeurs.** SD, SEM et IC demandent 2 valeurs, l'asymétrie 3, l'aplatissement 4 ; les moyennes géométrique et harmonique, des valeurs toutes strictement positives. Une grandeur non calculable laisse sa cellule vide (pour n = 1, le niveau réel de l'IC de la médiane affiche 0).
- **IC de la médiane.** À 95 %, aucun rang ne convient pour n ≤ 5 : l'intervalle est l'étendue et son niveau réel, 1 − 2 × 0,5ⁿ, est inférieur au niveau demandé (93,75 % pour n = 5). Lisez toujours « Actual confidence level of median CI (%) ».
- **CV.** Il est négatif si la moyenne l'est (pas de valeur absolue).

### Lire les résultats

L'onglet « Statistiques descriptives » a une colonne par jeu de données et les lignes suivantes, dans cet ordre (chaque groupe de lignes dépend de la case correspondante) :

| Ligne | Contenu |
|---|---|
| « Number of values » | n |
| « Minimum », « 10% Percentile », « 25% Percentile », « Median », « 75% Percentile », « 90% Percentile », « Maximum », « Range » | position ; « Range » = maximum − minimum |
| « Mean », « Std. Deviation », « Standard error of the mean » | moyenne, SD, SEM |
| « Lower 95% CI of mean », « Upper 95% CI of mean » | IC de la moyenne (le libellé suit le niveau choisi) |
| « Lower CI of median », « Upper CI of median », « Actual confidence level of median CI (%) » | IC de la médiane et son niveau réel |
| « Coefficient of variation (%) », « Skewness », « Kurtosis » | CV, G1, G2 (0 pour une loi normale) |
| « Geometric mean », « Geometric SD factor », « 95% CI of geometric mean » | GM, GSD, IC de GM |
| « Harmonic mean », « 95% CI of harmonic mean » | H et son IC |
| « Quadratic mean », « 95% CI of quadratic mean » | Q et son IC |
| « Median absolute deviation » | MAD non mise à l'échelle |
| « Sum » | somme des valeurs (toujours affichée) |

Les IC des trois moyennes particulières s'affichent sous la forme « borne basse to borne haute ». L'analyse ne crée ni table de sortie ni graphe. Une moyenne nettement supérieure à la médiane, avec une asymétrie positive, signale une queue droite. Le **facteur d'écart-type géométrique** se multiplie et se divise : pour une loi lognormale, environ 68 % des valeurs sont entre GM/GSD et GM × GSD, et l'IC de GM, symétrique sur l'échelle logarithmique, ne l'est pas autour de GM.

### Exemple travaillé

Données : exemple Variables multiples « Étude clinique (variables continues, catégorielles et issue) », 40 patients et 7 variables. Lancez Statistiques descriptives avec les options par défaut. Les résultats ont six colonnes, Age, Weight, Height, Response, Time et Event : la variable Sex (M/F) est catégorielle et n'est pas décrite.

Valeurs triées de la variable Time (une durée de suivi, supposée ici en jours) :

```
38 38 39 39 39 39 43 43 44 44   44 45 47 48 49 49 49 50 51 52
52 53 53 55 56 57 58 59 60 61   61 62 63 65 66 67 69 71 72 85
```

Calcul à la main :

```
n = 40     Σx = 2135     m = 53,375     s = 11,0725     SEM = 11,0725 / √40 = 1,7507
Q1 : h = 41 × 0,25 = 10,25  →  x₍₁₀₎ + 0,25 × (x₍₁₁₎ − x₍₁₀₎) = 44 + 0,25 × 0 = 44
Médiane = (x₍₂₀₎ + x₍₂₁₎) / 2 = (52 + 52) / 2 = 52
Q3 : h = 41 × 0,75 = 30,75  →  x₍₃₀₎ + 0,75 × (x₍₃₁₎ − x₍₃₀₎) = 61
IC 95 % de la moyenne : t(0,975 ; 39) = 2,0227
  53,375 ± 2,0227 × 1,7507 = 49,83 à 56,92
IC de la médiane : P(B ≤ 13) = 0,0192 ≤ 0,025 mais P(B ≤ 14) = 0,0403  →  l = 14
  [x₍₁₄₎ ; x₍₂₇₎] = [48 ; 58], niveau réel 1 − 2 × 0,0192 = 96,15 %
Logarithmes : moyenne 3,95699, SD 0,203344
  GM = e^3,95699 = 52,30          GSD = e^0,203344 = 1,2255
  IC de GM = exp(3,95699 ± 2,0227 × 0,203344 / √40) = 49,01 à 55,81
MAD = médiane des |x − 52| = 8
```

Variance affiche les mêmes valeurs : « Mean » 53.38, « Std. Deviation » 11.07, « 25% Percentile » 44, « Median » 52, « 75% Percentile » 61, « Lower 95% CI of mean » 49.83, « Upper 95% CI of mean » 56.92, « Lower CI of median » 48, « Upper CI of median » 58, « Actual confidence level of median CI (%) » 96.15, « Skewness » 0.624, « Kurtosis » 0.171, « Geometric mean » 52.3, « Geometric SD factor » 1.225, « 95% CI of geometric mean » 49.01 to 55.81, « Median absolute deviation » 8.

La moyenne dépasse un peu la médiane et l'asymétrie est positive, sous l'effet d'un délai de 85 jours ; l'écart reste modéré et les deux résumés sont défendables. Si les délais suivaient une loi lognormale, environ 68 % d'entre eux seraient compris entre 52,30/1,2255 = 42,7 et 52,30 × 1,2255 = 64,1 jours.

La variable Response est codée 0/1 : sa « Mean » (0.3) est la **proportion** de répondeurs (« Sum » = 12 sur 40) et son « Std. Deviation » (0.4641 = √(0,3 × 0,7 × 40/39)) n'apporte rien de plus ; quartiles, asymétrie et moyenne géométrique n'ont pas de sens pour une variable binaire. Résumez-la par l'effectif et le pourcentage, avec l'IC d'une proportion (chapitre 10).

### Rédiger les résultats

« Le délai médian était de 52 jours (écart interquartile 44 à 61 ; extrêmes 38 à 85 ; n = 40). » Pour des données symétriques : « moyenne 53,4 jours (SD 11,1 ; n = 40) ; IC à 95 % de la moyenne 49,8 à 56,9 jours ». Indiquez toujours n, et si le nombre qui suit ± est un SD ou un SEM.

### Pièges fréquents

- **Présenter le SEM comme une dispersion** (chapitre 10), ou compter des réplicats techniques comme des sujets : SEM et IC deviennent faussement étroits.
- **Décrire une table Two factors colonne par colonne** : les valeurs de toutes les lignes sont réunies (dans l'exemple Deux facteurs, « Male » mélange placebo, faible et forte dose). Pour décrire chaque cellule, utilisez **Résumé par ligne** avec « Statistiques de chaque jeu de données (réplicats) ».
- **Comparer des quartiles d'un logiciel à l'autre** sans vérifier la convention (type 6 ici, type 7 dans la plupart des tableurs).
- **Interpréter un CV** sur une échelle sans zéro naturel (température en °C, score centré).
- **Surinterpréter l'asymétrie et l'aplatissement** de petits échantillons : avec 12 valeurs, une seule valeur basse suffit à donner une asymétrie de −1,1 (colonne « Wild type », chapitre 10).

## Tests de normalité

Cette analyse teste, pour chaque colonne d'une table Un facteur, l'hypothèse que les valeurs proviennent d'une loi normale et, si on le demande, d'une loi lognormale, avec quatre tests au choix ; elle compare aussi la vraisemblance des deux modèles et produit un graphe QQ. Le rôle de la normalité dans les tests paramétriques est expliqué au chapitre 10 (section « Normalité »).

### Quand l'utiliser

- Pour **examiner la forme** d'un échantillon avant de choisir un résumé ou une transformation : le graphe QQ est le résultat le plus informatif.
- Pour **choisir entre une loi normale et une loi lognormale** (concentrations, titres, durées).
- Pour **vérifier l'hypothèse de normalité** d'un test paramétrique : ce sont les résidus qui doivent être normaux, et les comparaisons de groupes (chapitre 14) et la régression non linéaire (chapitre 17) testent directement les leurs ; ici, testez chaque groupe séparément.

Un test de normalité ne peut pas **prouver** la normalité. Avec moins de 15 à 20 valeurs, il n'a presque aucune puissance : un « Yes » ne dit presque rien. Avec des centaines de valeurs, il rejette des écarts minimes, sans conséquence pour un test t ou une ANOVA. Ce que l'on sait de la variable (une concentration est positive et souvent asymétrique à droite) compte souvent davantage que le P d'un petit échantillon.

### Hypothèses et vérifications

H0 est « les valeurs sont un échantillon d'une loi normale », de moyenne et d'écart-type quelconques, estimés sur les données. Les tests supposent des valeurs individuelles **indépendantes**, issues d'une **même population** (une colonne qui réunit deux groupes de moyennes différentes peut paraître non normale alors que chaque groupe l'est), et une variable **continue** : des valeurs très arrondies ou des comptages de petits nombres font rejeter la normalité pour une raison sans rapport avec l'analyse prévue.

### Pas à pas dans Variance

1. Saisissez une colonne par groupe dans une table **Un facteur** (seul type accepté) et choisissez **Analyse › Décrire et explorer › Tests de normalité**.
2. Onglet **Options** :
  - « Tester la loi normale (gaussienne) » (cochée) : tests sur les valeurs elles-mêmes ;
  - « Loi log-normale » (décochée) : les mêmes tests sur les logarithmes népériens ;
  - « Calculer la vraisemblance relative des lois normale et log-normale » (décochée) ;
  - « Test de D’Agostino-Pearson », « Test d’Anderson-Darling », « Test de Shapiro-Wilk » et « Test de Kolmogorov-Smirnov (valeur P de Lilliefors) » (toutes cochées) : tests effectués ;
  - « Seuil de signification (alpha) » : seuil de la ligne « Passed » (0,05 par défaut).
3. Onglet **Jeux de données** : cochez les colonnes, puis **OK**. Variance affiche les résultats et trace le graphe QQ.

> **Conseil** : choisissez **un** test avant de regarder les résultats : Shapiro-Wilk, puissant contre la plupart des écarts, ou D'Agostino-Pearson, construit sur l'asymétrie et l'aplatissement. Lancer les quatre et retenir celui qui arrange est une forme de multiplicité. Kolmogorov-Smirnov est en général moins puissant que Shapiro-Wilk et Anderson-Darling (Razali et Wah, 2011).

### Calculs

Les valeurs sont triées, x₍₁₎ ≤ … ≤ x₍ₙ₎ ; m est la moyenne, s l'écart-type (dénominateur n − 1), Φ la fonction de répartition de la loi normale centrée réduite. Nombre minimal de valeurs : 3 pour Shapiro-Wilk (5000 au plus), 5 pour Kolmogorov-Smirnov, 8 pour D'Agostino-Pearson et Anderson-Darling. En dessous, la ligne de la statistique affiche « Too few values » ; si toutes les valeurs sont égales, « All values identical » ; au-delà de 5000 valeurs pour Shapiro-Wilk, « More than 5000 values ».

**Shapiro-Wilk** (Shapiro et Wilk, 1965 ; coefficients et P par l'algorithme AS R94 de Royston, 1995). W compare une combinaison linéaire des valeurs triées, proche de la pente du graphe QQ, à la somme des carrés des écarts :

```
W = ( Σ aᵢ · (x₍ₙ₊₁₋ᵢ₎ − x₍ᵢ₎) )² / Σ (xⱼ − m)²            i = 1 … partie entière de n/2
mᵢ = Φ⁻¹( (i − 0,375) / (n + 0,25) )    u = 1/√n    M = 2 · Σ mᵢ²  (mêmes i)
a₁ = −m₁/√M + 0,221157u − 0,147981u² − 2,071190u³ + 4,434685u⁴ − 2,706056u⁵
a₂ = −m₂/√M + 0,042981u − 0,293762u² − 1,752461u³ + 5,682633u⁴ − 3,582633u⁵   (n > 5)
autres rangs : aᵢ = −mᵢ / √ε,  ε = (M − 2m₁² − 2m₂²) / (1 − 2a₁² − 2a₂²)
               (n = 4 ou 5 : seul a₁ est corrigé et ε = (M − 2m₁²) / (1 − 2a₁²))
n = 3 : a₁ = 1/√2

P :
n = 3          P = (6/π) · ( arcsin √W − arcsin √(3/4) )                    (exact)
4 ≤ n ≤ 11     γ = −2,273 + 0,459n        w = −ln( γ − ln(1 − W) )
               μ = 0,5440 − 0,39978n + 0,025054n² − 0,0006714n³
               σ = exp( 1,3822 − 0,77857n + 0,062767n² − 0,0020322n³ )
n ≥ 12         w = ln(1 − W)        L = ln n
               μ = −1,5861 − 0,31082L − 0,083751L² + 0,0038915L³
               σ = exp( −0,4803 − 0,082676L + 0,0030302L² )
P = 1 − Φ( (w − μ) / σ )        (pour n ≤ 11, si ln(1 − W) ≥ γ, P est pratiquement nul)
```

**D'Agostino-Pearson** (test omnibus K² de D'Agostino et Pearson, 1973 ; transformation de l'asymétrie de D'Agostino, 1970, et de l'aplatissement d'Anscombe et Glynn, 1983). Avec les moments centrés mₖ = Σ(xᵢ − m)ᵏ / n :

```
√b₁ = m₃ / m₂^(3/2)          b₂ = m₄ / m₂²
Asymétrie :
  Y  = √b₁ · √( (n + 1)(n + 3) / (6(n − 2)) )
  β₂ = 3(n² + 27n − 70)(n + 1)(n + 3) / ( (n − 2)(n + 5)(n + 7)(n + 9) )
  ω² = −1 + √( 2(β₂ − 1) )      δ = 1 / √(ln ω)      c = √( 2 / (ω² − 1) )
  Z₁ = δ · ln( Y/c + √( (Y/c)² + 1 ) )
Aplatissement :
  E  = 3(n − 1) / (n + 1)       V = 24n(n − 2)(n − 3) / ( (n + 1)²(n + 3)(n + 5) )
  x  = (b₂ − E) / √V
  √β₁ = 6(n² − 5n + 2) / ((n + 7)(n + 9)) · √( 6(n + 3)(n + 5) / (n(n − 2)(n − 3)) )
  A  = 6 + (8/√β₁) · ( 2/√β₁ + √(1 + 4/β₁) )
  Z₂ = [ 1 − 2/(9A) − ∛( (1 − 2/A) / (1 + x · √(2/(A − 4))) ) ] / √( 2/(9A) )
       (racine cubique réelle, négative si son argument l'est)
K² = Z₁² + Z₂²            P = P(χ² à 2 ddl > K²) = exp(−K²/2)
```

Z₁ est positif pour une queue droite, Z₂ pour des queues épaisses ; seul K² est affiché. D'Agostino, Belanger et D'Agostino (1990) recommandent au moins 20 valeurs pour la composante d'aplatissement : entre 8 et 20 valeurs, le P de K² est approximatif.

**Anderson-Darling** (moyenne et SD estimés ; formules de D'Agostino et Stephens, 1986). Ce test donne plus de poids aux queues de la distribution que Kolmogorov-Smirnov :

```
zᵢ = (x₍ᵢ₎ − m) / s
A²  = −n − (1/n) · Σ (2i − 1) · [ ln Φ(zᵢ) + ln(1 − Φ(z₍ₙ₊₁₋ᵢ₎)) ]
A²* = A² · (1 + 0,75/n + 2,25/n²)                         (statistique affichée)
A²* ≥ 0,6           P = exp(1,2937 − 5,709·A²* + 0,0186·A²*²)
0,34 ≤ A²* < 0,6    P = exp(0,9177 − 4,279·A²* − 1,38·A²*²)
0,2 ≤ A²* < 0,34    P = 1 − exp(−8,318 + 42,796·A²* − 59,938·A²*²)
A²* < 0,2           P = 1 − exp(−13,436 + 101,14·A²* − 223,73·A²*²)
```

Variance affiche la statistique corrigée `A²*` ; certains logiciels affichent A² non corrigé, avec le même P.

**Kolmogorov-Smirnov** dans sa version de Lilliefors (1967), où la moyenne et le SD sont estimés sur les données, ce qui interdit d'utiliser la table de Kolmogorov classique :

```
D = max sur i de  max( i/n − Φ(zᵢ) ; Φ(zᵢ) − (i − 1)/n )
si n > 100 : D est remplacé par D · (n/100)^0,49 et n par 100 dans la formule suivante
P = exp( −7,01256 · D² · (n + 2,78019) + 2,99587 · D · √(n + 2,78019)
         − 0,122119 + 0,974598/√n + 1,67997/n )               (Dallal et Wilkinson, 1986)
si P > 0,10 : affiché « >0.1000 »
```

L'approximation de Dallal et Wilkinson n'est précise que pour les petits P : au-delà de 0,10, Variance n'en donne qu'une borne. La décision reste possible tant que α ≤ 0,10 (P > 0,10 ≥ α : « Yes ») ; avec un α plus grand, « Passed normality test » affiche « Undetermined (P > 0.10) ».

**Lognormalité.** Les mêmes tests sont appliqués aux ln xᵢ. Une loi lognormale ne prend que des valeurs positives : si un jeu contient une valeur nulle ou négative, ses tests de lognormalité ne sont pas calculés, la ligne de la statistique affiche « Values <= 0 » et « Passed normality test » vaut « No ».

**Comparaison des vraisemblances.** Chaque modèle a deux paramètres estimés par maximum de vraisemblance ; chaque probabilité est e^ℓ du modèle divisé par la somme des deux (formules au chapitre 10). Elles ne sont calculées que si n ≥ 3 et si toutes les valeurs sont strictement positives.

**Graphe QQ.** Pour la valeur de rang i, quantile théorique zᵢ = Φ⁻¹((i − 0,375)/(n + 0,25)) (positions de Blom) ; valeur prédite = m + s · zᵢ.

### Lire les résultats

L'onglet « Normality tests » a une colonne par jeu de données. Sous l'en-tête « Normal distribution », chaque test coché donne trois lignes :

- sa statistique : « D'Agostino-Pearson test: statistic » (K²), « Anderson-Darling test: statistic » (`A²*`), « Shapiro-Wilk test: statistic » (W) ou « Kolmogorov-Smirnov test: statistic » (D) ; « Too few values » si le test n'est pas calculable ;
- « P value » ;
- « Consistent with normality at α = 0.05 » : « Yes » si P > α, « No » sinon (« Undetermined (P > 0.10) » quand le P de Kolmogorov-Smirnov n'est connu que comme supérieur à 0,10 et que α dépasse 0,10).

L'en-tête « Lognormal distribution » répète ces lignes pour les logarithmes ; « Likelihood comparison » donne « Probability of normal » et « Probability of lognormal » ; « Number of values » termine l'onglet.

La table de sortie « QQ plot » a pour colonne X « Actual » (valeurs observées triées) et une colonne « nom (predicted) » par jeu de données ; le graphe en points est créé automatiquement. Les points d'un échantillon normal s'alignent autour de la droite Y = X ; une courbure régulière signale une asymétrie (pour une queue droite, les points du haut passent sous la droite), une forme en S des queues trop épaisses ou trop fines, un point isolé une valeur extrême.

Un P faible (« No ») indique un écart probablement réel, dont le graphe QQ, l'asymétrie et l'aplatissement disent la nature ; « Yes » signifie seulement que l'écart n'est pas détecté avec ce nombre de valeurs. « Probability of normal » = 0,8 donne au modèle normal un poids relatif de 80 % face au seul modèle lognormal : ce n'est pas la probabilité que les données soient normales.

### Exemple travaillé

Données : exemple Un facteur « Deux groupes (test t) », colonnes « Wild type » (12 valeurs) et « Knock-out » (10 valeurs), avec toutes les options cochées. Résultats du test de normalité :

| Ligne | Wild type | Knock-out |
|---|---|---|
| D'Agostino-Pearson test: statistic | 5.097 | 1.665 |
| P value | 0.0782 | 0.4349 |
| Anderson-Darling test: statistic | 0.5034 | 0.4534 |
| P value | 0.2048 | 0.2709 |
| Shapiro-Wilk test: statistic | 0.9115 | 0.9193 |
| P value | 0.2229 | 0.3511 |
| Kolmogorov-Smirnov test: statistic | 0.1989 | 0.2065 |
| P value | >0.1000 | >0.1000 |

Les lignes « Consistent with normality at α = 0.05 » valent « Yes » partout. Calcul à la main pour « Wild type » (valeurs triées au chapitre 10) :

```
m = 5,250917    moments (dénominateur n) : m₂ = 0,111925   m₃ = −0,036351   m₄ = 0,046299
√b₁ = −0,036351 / 0,111925^1,5 = −0,97079          b₂ = 0,046299 / 0,111925² = 3,69588

D'Agostino-Pearson
  asymétrie     : Y = −1,75012  β₂ = 3,43255  ω² = 1,20570  δ = 3,26984  c = 3,11817
                  Z₁ = −1,75043
  aplatissement : E = 2,53846  V = 0,601462  x = 1,49240  √β₁ = 1,53926  A = 21,2745
                  Z₂ = 1,42575
  K² = 1,75043² + 1,42575² = 5,0968          P = exp(−5,0968 / 2) = 0,0782

Kolmogorov-Smirnov (s = 0,349428) : l'écart maximal est au 4ᵉ rang
  z₍₄₎ = (5,206 − 5,250917) / 0,349428 = −0,1285       Φ(−0,1285) = 0,4489
  D = 0,4489 − 3/12 = 0,1989 ; formule de Dallal et Wilkinson : P = 0,221 > 0,10

Anderson-Darling
  A² = 0,46690        A²* = 0,46690 × (1 + 0,75/12 + 2,25/144) = 0,50338
  0,34 ≤ A²* < 0,6 :  P = exp(0,9177 − 4,279 × 0,50338 − 1,38 × 0,50338²) = 0,2048

Shapiro-Wilk
  a₁ … a₆ = 0,5474  0,3326  0,2345  0,1589  0,0924  0,0304
  Σ aᵢ (x₍₁₃₋ᵢ₎ − x₍ᵢ₎) = 1,10644     Σ(x − m)² = 1,34310     W = 1,10644² / 1,34310 = 0,91149
  L = ln 12 = 2,48491    μ = −2,81589    σ = 0,51323
  z = (ln(1 − 0,91149) − μ) / σ = (−2,42459 + 2,81589) / 0,51323 = 0,7624
  P = 1 − Φ(0,7624) = 0,2229
```

Les quatre tests « passent », alors que « Wild type » est nettement asymétrique (G1 = −1,12, sous l'effet de la valeur 4,432) : avec 12 valeurs, ils manquent de puissance. Le plus proche du rejet est D'Agostino-Pearson, dont la composante d'asymétrie (Z₁ = −1,75) domine. Les logarithmes aggravent une asymétrie à gauche : sur les ln, D'Agostino-Pearson rejette (« P value » 0.0313, « No ») et la comparaison des vraisemblances ne tranche pas (« Probability of normal » 0.6024). Rien ne justifie ici une transformation logarithmique ; la valeur 4,432 mérite en revanche une vérification (chapitre 12, **Détection des valeurs aberrantes**).

Les tests ne voient pas tous les mêmes écarts. Copiez la variable Age de l'exemple Variables multiples « Étude clinique » (40 âges répartis presque uniformément de 31 à 67 ans, aplatissement −1,14) dans une table Un facteur : D'Agostino-Pearson (P = 0,0251) et Shapiro-Wilk (P = 0,0469) rejettent la normalité, Anderson-Darling (P = 0,0844) et Kolmogorov-Smirnov (P = 0,0967) non. La variable Time passe les quatre tests (Shapiro-Wilk : P = 0,1112), mais « Probability of lognormal » vaut 0.8338 : les données penchent vers le modèle lognormal sans l'imposer.

### Rédiger les résultats

« La distribution de chaque groupe a été examinée par un graphe QQ et par le test de Shapiro-Wilk, choisi a priori (Wild type : W = 0,912, P = 0,22, n = 12 ; Knock-out : W = 0,919, P = 0,35, n = 10). Avec de tels effectifs, ce test est peu puissant ; il ne met pas en évidence d'écart à la normalité. » Indiquez le test, la statistique, P et n, mais n'écrivez jamais « les données sont normales ».

### Pièges fréquents

- **Conclure à la normalité** sur un « Yes » obtenu avec 10 valeurs, ou renoncer à un test paramétrique pour un « No » sur 500 valeurs à peine asymétriques.
- **Utiliser le test comme aiguillage automatique** entre test t et test de Mann-Whitney : cette procédure en deux temps modifie les risques d'erreur du test final (Rochon et al., 2012). Décidez d'après la nature de la variable et les données antérieures.
- **Oublier les zéros** dans un test de lognormalité : une variable qui contient des zéros (ou des valeurs négatives) n'est pas lognormale ; Variance l'indique par « Values <= 0 ».
- **Lire « >0.1000 » comme une valeur.** Le P de Kolmogorov-Smirnov n'est pas calculé au-delà de 0,10 ; avec un α de 0,10 ou plus, la ligne « Passed » de ce test affiche « No » alors que P dépasse 0,10 : lisez la ligne « P value ».

## Distribution de fréquences

L'analyse Distribution de fréquences compte les valeurs de chaque jeu de données dans des classes (« bins ») de même largeur, ou par valeur distincte, et produit l'histogramme correspondant, ou la distribution cumulée. C'est l'outil de base pour voir la forme d'une distribution : symétrie, nombre de modes, valeurs isolées, effets plancher ou plafond, valeurs impossibles.

### Quand l'utiliser

- **Voir la forme** d'un échantillon de quelques dizaines de valeurs ou plus. Avec moins de 20 à 30 valeurs, un graphe des points individuels (nuage de points par colonne) montre mieux les données : un histogramme de 10 valeurs reflète surtout le hasard de l'échantillonnage.
- **Comparer la forme de plusieurs groupes** : Variance utilise les mêmes classes pour tous les jeux de données analysés ensemble.
- **Tabuler une variable discrète** (score, nombre d'événements par sujet) avec « Sans classes : chaque valeur distincte ».
- **Obtenir la distribution cumulée** : proportion des valeurs inférieures à un seuil, lecture approximative d'un percentile, comparaison de deux distributions entières.

### Hypothèses et vérifications

L'analyse ne fait aucun test, mais deux choix changent l'image : la **largeur** des classes et leur **position**. Trop larges, elles cachent la structure (deux modes fusionnent) ; trop étroites, elles montrent surtout le bruit. Deux règles classiques guident le choix :

- règle de **Sturges** (1926) : environ log₂ n + 1 classes, adaptée à des données à peu près normales et à de petits n, trop peu de classes pour de grands échantillons ;
- règle de **Freedman et Diaconis** (1981) : largeur 2 × IQR / ∛n, robuste aux valeurs extrêmes car fondée sur l'écart interquartile.

Vérifiez que vos conclusions résistent à une autre largeur (moitié ou double) et à un décalage des limites d'une demi-classe. Fixez les limites d'après la résolution de la mesure et la question posée, jamais pour obtenir une forme qui « paraît normale ».

### Pas à pas dans Variance

1. Affichez une table Un facteur, XY ou Deux facteurs et choisissez **Analyse › Décrire et explorer › Distribution de fréquences**. Chaque jeu de données donne une colonne : chaque colonne d'une table Un facteur ; toutes les valeurs Y d'un jeu d'une table XY (X est ignoré) ; toutes les lignes et tous les réplicats d'un jeu d'une table Deux facteurs.
2. Onglet **Options** :
  - « Afficher » : « Nombre de valeurs » (effectifs, par défaut), « Fréquences relatives (fractions) » ou « Fréquences relatives (pourcentages) » ;
  - « Créer la distribution cumulée » (décochée) : effectifs ou fréquences cumulés ;
  - « Classes » : « Largeur de classe automatique » (par défaut), « Largeur de classe ci-dessous » ou « Sans classes : chaque valeur distincte » ;
  - « Largeur des classes » : largeur des classes (1 par défaut), utilisée seulement avec « Largeur de classe ci-dessous » ;
  - « Centre de la première classe (vide = automatique) » : centre de la première classe (vide par défaut ; la virgule décimale est acceptée).
3. Onglet **Jeux de données** : cochez les jeux, puis **OK**. Variance crée la table de sortie et son histogramme.

### Calculs

```
Largeur automatique, calculée sur les valeurs de tous les jeux cochés réunies (n ≥ 2) :
  w₀ = 2 · IQR / ∛n          (Freedman et Diaconis ; IQR = Q3 − Q1, quartiles « type 6 »)
  si IQR = 0 :  w₀ = étendue / (log₂ n + 1)                         (Sturges)
  w = w₀ arrondie à une valeur « ronde » : on écrit w₀ = f × 10ᵏ (1 ≤ f < 10) et
      f < 1,5 → 1 ;  f < 2,25 → 2 ;  f < 3,5 → 2,5 ;  f < 7,5 → 5 ;  sinon 10
Centre de la première classe : c₁ = valeur saisie, sinon arrondi(minimum / w) × w
Classe j (j = 0, 1, 2…) : [c₁ − w/2 + j·w ; c₁ + w/2 + j·w)
  limite basse incluse, limite haute exclue ; la dernière classe contient le maximum
Fréquence relative = effectif / nombre de valeurs comptées dans le jeu (× 100 en %)
Distribution cumulée = somme des effectifs des classes jusqu'à la classe courante
```

Précisions :

- **Mêmes classes pour tous les jeux** : la largeur et le centre de la première classe sont calculés sur les valeurs réunies, et les classes vides sont gardées (effectif 0).
- **« Sans classes : chaque valeur distincte »** : une ligne par valeur distincte rencontrée dans l'ensemble des jeux.
- **Valeurs non comptées.** Une valeur inférieure à la limite basse de la première classe n'est comptée dans aucune classe ; un avertissement en haut des résultats donne leur nombre. Cela n'arrive que si vous saisissez un centre de première classe supérieur au minimum + w/2 ; les fréquences relatives sont alors calculées sur les seules valeurs comptées.
- **Valeurs sur une limite.** Une valeur égale à une limite va dans la classe dont c'est la limite basse, même quand le calcul en virgule flottante binaire la placerait juste en dessous (0,3 avec des limites tous les 0,1 : 0,3/0,1 vaut 2,9999… en binaire) : Variance ramène sur la limite toute position qui n'en diffère que d'une erreur d'arrondi (10⁻⁹ en largeurs de classe).

### Lire les résultats

L'onglet « Frequency distribution » a une ligne par classe, désignée par son **centre** (six chiffres significatifs), et une colonne par jeu de données : effectifs, fractions ou pourcentages, cumulés ou non selon les options. Les limites d'une classe sont centre ± w/2. La table de sortie « Histogram » est une table XY (colonne X « Bin center », un jeu de données par colonne) ; Variance en trace un histogramme en barres. Les fractions d'une distribution cumulée finissent à 1, les pourcentages à 100.

### Exemple travaillé

Données : exemple Un facteur « Deux groupes (test t) », options par défaut. Les 22 valeurs réunies donnent la largeur automatique :

```
Q1 (h = 23 × 0,25 = 5,75) = 5,23725      Q3 (h = 17,25) = 6,3895      IQR = 1,15225
w₀ = 2 × 1,15225 / ∛22 = 2,3045 / 2,80204 = 0,8224  →  f = 8,224 ≥ 7,5  →  w = 1
c₁ = arrondi(4,432 / 1) × 1 = 4  →  classes [3,5 ; 4,5), [4,5 ; 5,5), [5,5 ; 6,5), [6,5 ; 7,5)
```

| Bin center | Wild type | Knock-out |
|---|---|---|
| 4 | 1 | 0 |
| 5 | 8 | 0 |
| 6 | 3 | 5 |
| 7 | 0 | 5 |

Quatre classes pour 22 valeurs, c'est peu (la règle de Sturges en donnerait log₂ 22 + 1 = 5,5). Avec « Classes » = « Largeur de classe ci-dessous », « Largeur des classes » = 0.5 et « Centre de la première classe (vide = automatique) » = 4.5 :

| Bin center | Wild type | Knock-out |
|---|---|---|
| 4.5 | 1 | 0 |
| 5 | 5 | 0 |
| 5.5 | 6 | 1 |
| 6 | 0 | 3 |
| 6.5 | 0 | 1 |
| 7 | 0 | 4 |
| 7.5 | 0 | 1 |

La valeur 4,432 est seule dans sa classe, et la distribution de « Knock-out » paraît irrégulière : avec 10 valeurs, ces irrégularités ne veulent rien dire. Avec les classes automatiques et « Créer la distribution cumulée » en pourcentages, « Wild type » donne 8.333, 75, 100 et 100, « Knock-out » 0, 0, 50 et 100 : toutes les valeurs « Wild type » et la moitié des valeurs « Knock-out » sont inférieures à 6,5.

Enfin, saisissez 5.5 comme centre de la première classe (largeur 0.5) : la première limite devient 5,25, et les six valeurs « Wild type » inférieures à 5,25 disparaissent du tableau, qui ne compte plus que 6 valeurs sur 12 dans cette colonne ; un avertissement signale les valeurs non comptées.

### Rédiger les résultats

« Histogramme des valeurs de chaque groupe (classes de largeur 0,5 centrées de 4,5 à 7,5 ; n = 12 et 10). » Donnez la largeur et les limites (ou les centres) des classes, dites s'il s'agit d'effectifs ou de pourcentages et rappelez n.

### Pièges fréquents

- **Tracer un histogramme de trop peu de valeurs** et lui prêter une forme.
- **Choisir la largeur jusqu'à obtenir la forme espérée**, ou ne pas dire quelle largeur a été utilisée.
- **Saisir un centre de première classe trop grand** : les valeurs inférieures ne sont pas comptées (l'avertissement en donne le nombre) ; comparez le total des effectifs au nombre de valeurs.
- **Comparer des groupes d'effectifs différents** en effectifs bruts : les pourcentages comparent les formes, les effectifs comparent des nombres. Dites lequel vous montrez.
- **Réunir des groupes de moyennes différentes** dans un seul histogramme : la bimodalité obtenue est un artefact du mélange.
- **Confondre histogramme et diagramme en barres** : les barres d'un histogramme représentent des intervalles contigus d'une variable continue.

## Résumé par ligne

L'analyse Résumé par ligne calcule des statistiques **ligne par ligne** : soit sur toutes les valeurs de la ligne, jeux de données et réplicats réunis, soit pour chaque jeu de données séparément. Elle sert surtout à résumer des expériences répétées par une moyenne et une erreur à chaque ligne, par exemple pour tracer une courbe moyenne avec ses barres d'erreur.

### Quand l'utiliser

- Les jeux de données d'une table XY sont des **répétitions de la même expérience** (une courbe par expérience indépendante) : « Statistiques de toute la ligne (tous les jeux de données) » donne, pour chaque X, moyenne, SD, SEM, N et IC, et une table de sortie à tracer.
- Dans une table **Deux facteurs**, décrire chaque cellule (ligne × jeu de données) : « Statistiques de chaque jeu de données (réplicats) ».
- Dans une table **Un facteur** dont chaque ligne est un sujet et chaque colonne une mesure répétée : moyenne par sujet.

### Hypothèses et vérifications

Réunir les valeurs d'une ligne n'a de sens que si elles mesurent la même grandeur dans la même condition. Si les jeux de données sont des conditions différentes (deux sexes, deux traitements), le SD de la ligne mélange l'écart entre conditions et la variabilité à l'intérieur de chacune. SD, SEM et IC supposent des valeurs indépendantes : des réplicats techniques d'un même échantillon mesurent la précision de la mesure, pas la variabilité biologique. L'IC t suppose une loi normale ; avec N = 2 ou 3, il est très large (t(0,975 ; 2) = 4,30), ce qui est une information et non un défaut.

### Pas à pas dans Variance

1. Affichez une table XY, Deux facteurs ou Un facteur et choisissez **Analyse › Décrire et explorer › Résumé par ligne**.
2. Onglet **Options** : « Calculer » vaut « Statistiques de toute la ligne (tous les jeux de données) » (par défaut) ou « Statistiques de chaque jeu de données (réplicats) » ; « Niveau de confiance (%) » (95 par défaut) ne sert qu'au premier choix.
3. Onglet **Jeux de données** : cochez les jeux à prendre en compte (seuls les jeux cochés sont réunis), puis **OK**.

### Calculs

```
Ligne entière : pour la ligne r, toutes les valeurs (tous les réplicats) des jeux cochés
  N = nombre de valeurs        m = moyenne        s = SD (dénominateur N − 1)
  SEM = s / √N                 Sum = Σ valeurs
  IC = m ± t(1 − α/2 ; N − 1) · SEM
Chaque jeu : moyenne, SD et n des réplicats du jeu sur la ligne
             (moyenne, SD et N saisis, pour une table de moyennes et d'erreurs)
```

Les lignes sans valeur sont omises ; avec N = 1, SD, SEM et IC restent vides.

> **Attention** : sur une table saisie en moyenne, SD (ou SEM) et N, « Statistiques de toute la ligne (tous les jeux de données) » réunit les valeurs des jeux à partir de leurs résumés : N = Σ nᵢ, moyenne = Σ nᵢ·mᵢ / N, SD² = [Σ (nᵢ − 1)·sᵢ² + Σ nᵢ·(mᵢ − moyenne)²] / (N − 1), exactement comme si les valeurs individuelles étaient connues. Sans N (moyenne et SD, SEM ou CV seuls), chaque jeu compte pour une seule valeur, sa moyenne ; une ligne « Note » précise le cas.

### Lire les résultats

Avec « Statistiques de toute la ligne », l'onglet « Row statistics » a une ligne par ligne de la table (désignée par son titre, sa valeur de X ou « Row n ») et les colonnes « Mean », « SD », « SEM », « N », « Sum » et « 95% CI » (« borne basse to borne haute »). La table de sortie « Row means » (table XY si la table d'origine a des X, Deux facteurs sinon) contient un jeu « Row mean » au format moyenne, SD et N : **Tracer ces résultats** trace la courbe ou les barres moyennes avec leurs barres d'erreur.

Avec « Statistiques de chaque jeu de données », l'onglet a une colonne par jeu de données ; chaque cellule est un texte « moyenne ± SD (n=N) », avec le nombre de chiffres significatifs choisi (« Chiffres significatifs »). Il n'y a pas de table de sortie.

### Exemple travaillé

Données : exemple Deux facteurs « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) » (lignes Placebo, Low dose et High dose ; jeux Male et Female ; trois réplicats). Avec les options par défaut, la ligne Placebo réunit 20,96 ; 20,26 ; 19,82 (Male) et 22,09 ; 24,29 ; 24,01 (Female) :

```
N = 6     Σ = 131,43     m = 21,905     s = 1,9026     SEM = 1,9026 / √6 = 0,77674
t(0,975 ; 5) = 2,5706  →  IC 95 % = 21,905 ± 2,5706 × 0,77674 = 19,91 à 23,90
```

Variance affiche « Mean » 21.9, « SD » 1.903, « SEM » 0.7767, « N » 6, « Sum » 131.4 et « 95% CI » 19.91 to 23.9 ; les lignes Low dose et High dose donnent des moyennes de 31.35 et 41.66, avec des SD de 3.694 et 6.185.

Avec « Statistiques de chaque jeu de données (réplicats) », la ligne Placebo donne « 20.35 ± 0.575 (n=3) » pour Male et « 23.46 ± 1.2 (n=3) » pour Female. Le SD de la ligne entière (1,90) dépasse nettement ceux de chaque sexe (0,575 et 1,2), parce qu'il contient l'écart entre les sexes (20,35 contre 23,46). Ici, les jeux de données sont des groupes différents : la bonne description est celle de chaque jeu, et leur comparaison relève de l'ANOVA à deux facteurs (chapitre 14). La moyenne de la ligne entière n'aurait de sens que si Male et Female étaient deux répétitions d'une même condition.

### Rédiger les résultats

« Chaque point représente la moyenne ± SD de trois expériences indépendantes (n = 3 par concentration). » Dites ce que représente N (expériences, animaux, puits) et quelle est la barre d'erreur.

### Pièges fréquents

- **Réunir des conditions différentes** dans une même ligne : le SD n'a plus de sens.
- **Prendre des réplicats techniques pour des répétitions indépendantes** : SEM et IC deviennent trompeurs.
- **Ignorer un N variable** : une valeur manquante réduit N sur certaines lignes ; regardez la colonne « N ».
- **Utiliser la ligne entière sur une table de moyennes et d'erreurs** (encadré ci-dessus).

## Aire sous la courbe

L'analyse Aire sous la courbe calcule, pour chaque jeu de données d'une table XY, l'aire comprise entre la courbe (les points reliés par des segments) et une ligne de base horizontale, par la méthode des trapèzes. Elle sépare l'aire située au-dessus de la ligne de base et celle située au-dessous, et repère les pics, portions de courbe situées d'un même côté de la ligne de base.

### Quand l'utiliser

- **Résumer une courbe par un nombre** : exposition à un médicament (aire sous la courbe des concentrations), réponse d'un test de tolérance au glucose, réponse cumulée au cours d'une expérience. C'est la méthode des **mesures de résumé** (Matthews et al., 1990) : une aire par sujet, puis une comparaison de ces aires entre groupes par un test t ou une ANOVA (chapitre 14), plutôt qu'un test à chaque temps.
- **Mesurer l'aire de pics** au-dessus d'un bruit de fond (chromatogramme, signal d'un capteur).

### Hypothèses et vérifications

- **Interpolation linéaire.** La méthode des trapèzes relie les points par des segments. Elle est proche de la vraie aire si les points sont serrés par rapport à la courbure ; pour une courbe convexe comme une décroissance exponentielle, chaque segment passe au-dessus de la courbe et l'aire est surestimée, d'autant plus que les points sont espacés.
- **Domaine observé seulement.** L'aire va du premier au dernier X ; rien n'est extrapolé. En pharmacocinétique, l'aire de 0 à l'infini ajoute à l'aire observée le terme C_dernière/kₑ, que Variance ne calcule pas.
- **Ligne de base fixée à l'avance.** Elle change le résultat autant que les données : choisissez-la d'après la question (réponse totale ou réponse au-dessus du niveau basal) avant de voir les résultats.
- **Pas d'erreur standard.** Les réplicats d'une ligne sont remplacés par leur moyenne ; l'analyse ne donne ni SE ni IC de l'aire. Pour comparer des groupes, saisissez un jeu de données par sujet (ou par expérience indépendante) et analysez les aires obtenues.

### Pas à pas dans Variance

1. Saisissez les données dans une table XY, une courbe par jeu de données, et choisissez **Analyse › Décrire et explorer › Aire sous la courbe**.
2. Onglet **Options** :
  - « Ligne de base » : « Y = valeur ci-dessous » (par défaut), « Moyenne des N premiers points » ou « Moyenne des N derniers points » ;
  - « Y de la ligne de base » : la ligne de base pour « Y = valeur ci-dessous » (0 par défaut) ;
  - « N points » : nombre de points des deux autres choix (3 par défaut) ;
  - « Ignorer les pics inférieurs à (% du plus grand pic) » (10 par défaut) ;
  - « Ignorer les pics définis par moins de N points » (1 par défaut) ;
  - « Inclure les pics sous la ligne de base » (décochée).
3. Onglet **Jeux de données** : cochez les courbes, puis **OK**.

### Calculs

```
Préparation : moyenne des réplicats de chaque ligne ; lignes sans X ou sans Y ignorées ;
              points triés par X croissant
Ligne de base b : valeur saisie, ou moyenne des N premiers (derniers) Y après tri
Segment [xᵢ ; xᵢ₊₁], avec dᵢ = yᵢ − b et Δx = xᵢ₊₁ − xᵢ :
  dᵢ et dᵢ₊₁ de même signe (ou nuls) :  aire = (dᵢ + dᵢ₊₁) / 2 · Δx
  signes opposés : la courbe coupe b en xᵢ + t·Δx, t = dᵢ / (dᵢ − dᵢ₊₁),
                   et le segment donne deux triangles : dᵢ·t·Δx/2 et dᵢ₊₁·(1 − t)·Δx/2
Positive area = somme des aires situées au-dessus de b
Negative area = somme des valeurs absolues des aires situées au-dessous de b
Total Area    = Positive area − Negative area     (aire nette : trapèzes de y − b)
```

Un **pic** est une suite de segments d'un même côté de la ligne de base. « Start X » et « End X » sont le premier et le dernier point observé du pic (son aire s'étend jusqu'aux croisements avec la ligne de base) ; « Peak X » est le point le plus éloigné de la ligne de base, « Peak height » cette distance |y − b|, « Area » l'aire du pic. Un pic est listé si sa hauteur n'est pas nulle, s'il compte au moins le nombre de points demandé, si sa hauteur atteint le pourcentage demandé de la plus grande hauteur des pics qui peuvent être listés (ceux qui comptent assez de points ; ceux qui sont au-dessous de la ligne de base seulement si « Inclure les pics sous la ligne de base » est cochée) et, s'il est au-dessous de la ligne de base, si « Inclure les pics sous la ligne de base » est cochée. Ces filtres ne touchent que la liste des pics : les trois aires totales couvrent toujours toute la courbe.

### Lire les résultats

L'onglet « Area under curve » a une colonne par jeu de données et les lignes « Baseline » (valeur utilisée), « Total Area », « Positive area », « Negative area » et « Number of peaks » (pics listés). L'onglet « Peaks » donne, sous le nom de chaque jeu, une ligne « Peak » ou « Peak (below baseline) » par pic, avec les colonnes « Start X », « End X », « Peak X », « Peak height » et « Area ». Une aire s'exprime dans l'unité de Y multipliée par celle de X (par exemple mg/L × h). L'analyse ne crée ni table de sortie ni graphe.

### Exemple travaillé

Données : exemple XY « Décroissance exponentielle (cinétique) » (concentration mesurée en double, de 0 à 11 h). Variance utilise la moyenne des doublons : 100,75 ; 72,74 ; 56,135 ; 41,56 ; 31,045 ; 26,15 ; 21,65 ; 17,175 ; 16,035 ; 15,295 ; 12,46 ; 13,32.

Ligne de base Y = 0 (options par défaut), pas de 1 h :

```
premier trapèze = (100,75 + 72,74) / 2 × 1 = 86,745
aire = (100,75 + 13,32) / 2 + (72,74 + 56,135 + … + 12,46) = 57,035 + 310,245 = 367,28
```

« Total Area » et « Positive area » valent 367.3 ; l'onglet « Peaks » montre un seul pic, de X = 0 à 11, avec « Peak X » 0 et « Peak height » 100.8.

Ligne de base « Moyenne des N derniers points », N = 3 :

```
b = (15,295 + 12,46 + 13,32) / 3 = 13,6917
aire nette = 367,28 − 13,6917 × 11 = 216,67
entre 9 et 10 h, la courbe coupe b : d = 1,6033 puis −1,2317
  t = 1,6033 / (1,6033 + 1,2317) = 0,5655  (X = 9,566)
aire négative = 1,2317 × (1 − 0,5655) / 2 + (1,2317 + 0,3717) / 2 = 0,2676 + 0,8017 = 1,0692
aire positive = 216,67 + 1,0692 = 217,74
```

Variance affiche « Baseline » 13.69, « Total Area » 216.7, « Positive area » 217.7 et « Negative area » 1.069, avec un seul pic (de 0 à 9 h, aire 217.7). La portion située sous la ligne de base (hauteur 1,23) n'est pas listée, même avec « Inclure les pics sous la ligne de base » : elle n'atteint pas 10 % de la hauteur du plus grand pic (87,06). Si l'on règle en plus « Ignorer les pics inférieurs à (% du plus grand pic) » à 0, elle apparaît comme « Peak (below baseline) » de 10 à 11, d'aire 1.069.

Les deux aires répondent à deux questions : 367 mesure l'exposition totale entre 0 et 11 h ; 217 mesure l'excès au-dessus du niveau final, la différence (150,6 = 13,69 × 11) étant le rectangle situé sous la ligne de base. Aucune n'est l'aire de 0 à l'infini.

### Rédiger les résultats

« L'aire sous la courbe des concentrations entre 0 et 11 h, calculée par la méthode des trapèzes au-dessus d'une ligne de base nulle, était de 367 (unités de concentration × h). » Pour une comparaison : « une AUC a été calculée pour chaque animal, et les AUC des deux groupes ont été comparées par un test t de Welch ». Précisez la ligne de base, l'intervalle de temps et la méthode.

### Pièges fréquents

- **Choisir la ligne de base après avoir vu les résultats.**
- **Lire « Total Area » comme la somme des pics listés** : c'est l'aire nette de toute la courbe, aire sous la ligne de base déduite, que celle-ci soit listée ou non.
- **Comparer des aires calculées sur des intervalles de X différents**, ou sur des courbes échantillonnées différemment.
- **Comparer les aires des courbes moyennes de deux groupes** sans erreur associée : calculez une aire par sujet.
- **Oublier un point manquant** : la méthode relie les points présents, et un temps manquant est franchi par un seul segment.
- **Oublier que le seuil des pics** se calcule sur le plus grand des pics listés : si les creux sous la ligne de base ne sont pas listés, ils n'entrent pas dans le calcul.

## Fréquences observées et attendues

Cette analyse compare les effectifs observés dans k catégories aux effectifs attendus sous une hypothèse fixée à l'avance : test du khi-deux d'ajustement (« goodness of fit ») ou, pour deux catégories, test binomial exact.

### Quand l'utiliser

- Tester une loi de ségrégation génétique (3:1, 1:2:1, 9:3:3:1), une répartition attendue des sexes ou des phénotypes, une répartition uniforme (événements par jour de la semaine), la conformité d'un échantillon à une population de référence.
- Pour croiser deux variables (traitement × issue), utilisez une table de contingence (chapitre 15).

### Hypothèses et vérifications

- Les valeurs sont des **effectifs** d'individus indépendants, chacun classé dans une seule catégorie : jamais des mesures, des pourcentages ou des moyennes.
- Les proportions attendues sont fixées **avant** l'expérience (théorie, population de référence). Si elles sont estimées sur les mêmes données (une fréquence allélique pour tester l'équilibre de Hardy-Weinberg, par exemple), il faut retirer un degré de liberté par paramètre estimé ; Variance utilise toujours k − 1.
- Le khi-deux est une approximation, valable si les effectifs **attendus** sont assez grands : selon la règle de Cochran (1954), aucun inférieur à 1 et 20 % au plus inférieurs à 5. Sinon, regroupez des catégories ou, pour deux catégories, utilisez le test binomial exact.

### Pas à pas dans Variance

1. Saisissez les effectifs dans une table Proportions (une ligne par catégorie, le libellé de ligne nommant la catégorie) ou dans la première colonne d'une table Un facteur. Seul le premier jeu de données coché est analysé. Une ligne vide entre deux catégories est ignorée.
2. Choisissez **Analyse › Décrire et explorer › Fréquences observées et attendues**.
3. Onglet **Options** :
  - « Valeurs attendues » : une valeur attendue par catégorie, dans l'ordre des lignes, séparées par des virgules, des points-virgules ou des espaces (`9, 3, 3, 1`) ; la virgule étant un séparateur, écrivez les décimales avec un point (`56.25`) ;
  - « Les valeurs attendues sont » : « Pourcentages » (par défaut) ou « Effectifs » ;
  - « Test » : « Binomial si deux catégories, khi-deux sinon » (par défaut), « Khi-deux d’ajustement » ou « Test binomial (deux catégories) » ; avec plus de deux catégories, c'est toujours le khi-deux.
4. **OK**.

> **Attention** : il faut une valeur attendue par catégorie ; sinon un message l'indique. Séparez les valeurs par des virgules, des points-virgules ou des espaces ; avec des virgules décimales (0,25), séparez-les par des points-virgules ou des espaces. Laissé vide, le champ teste des proportions égales (100/k % par catégorie). Vérifiez toujours la colonne « Expected » de l'onglet « Discrepancies ».

### Calculs

```
N = Σ Oᵢ (effectifs observés), k catégories
« Pourcentages »    Eᵢ = eᵢ / Σe × N    (valeurs normalisées : 9, 3, 3, 1 équivaut
                                         à 56,25, 18,75, 18,75, 6,25)
« Effectifs »       Eᵢ = eᵢ tels que saisis (leur somme doit valoir N)
Khi-deux d'ajustement de Pearson, sans correction de continuité :
  χ² = Σ (Oᵢ − Eᵢ)² / Eᵢ        ddl = k − 1        P = P(χ²(ddl) > χ²)
Test binomial exact (k = 2) : X = O₁, n = N, p₀ = E₁ / N
  P bilatéral = somme des probabilités binomiales de toutes les issues
                au plus aussi probables que l'issue observée
```

Les attendus sont toujours ramenés au total observé N : Eᵢ = N · eᵢ / Σ e, que vous ayez saisi des pourcentages, des proportions ou des effectifs (« Effectifs »). Si des effectifs saisis n'ont pas N pour somme, une ligne « Note » le signale ; le test binomial utilise p₀ = E₁/N, donc la proportion attendue de la première catégorie.

### Lire les résultats

L'onglet « Observed vs expected » montre, sous l'en-tête « Chi-square goodness of fit », les lignes « Chi-square », « df », « P value » et « Significance code » ; ou, sous l'en-tête « Binomial test », « P value (two-sided) » et « Significance code ». L'onglet « Discrepancies » donne, pour chaque catégorie, « Observed », « Expected » et « Difference » (observé − attendu) ; la contribution (O − E)²/E de chaque catégorie au khi-deux montre d'où vient un écart. Il n'y a ni table de sortie ni graphe.

### Exemple travaillé

Données : exemple Proportions « Répartition de catégories » : 315, 108, 101 et 32 pois (« Round yellow », « Round green », « Wrinkled yellow », « Wrinkled green »), N = 556, les effectifs de l'expérience de Mendel. Hypothèse : ségrégation 9:3:3:1. Saisissez `9, 3, 3, 1` dans « Valeurs attendues », avec « Pourcentages » :

```
E = 556 × 9/16 = 312,75 ;  556 × 3/16 = 104,25 ;  104,25 ;  556 × 1/16 = 34,75
χ² = 2,25²/312,75 + 3,75²/104,25 + 3,25²/104,25 + 2,75²/34,75
   = 0,0162 + 0,1349 + 0,1013 + 0,2176 = 0,4700          ddl = 3
P = P(χ²₃ > 0,4700) = 0,9254
```

Variance affiche « Chi-square » 0.47, « df » 3, « P value » 0.9254 et « Significance code » ns ; l'onglet « Discrepancies » donne les attendus 312.8, 104.2, 104.2 et 34.75 et les différences 2.25, 3.75, −3.25 et −2.75. Les écarts sont très petits devant ce que le hasard produit avec 556 pois : les données sont compatibles avec la loi 9:3:3:1, sans la démontrer (un P élevé ne prouve pas H0, chapitre 10).

Avec deux catégories, par exemple 71 descendants de phénotype dominant et 29 de phénotype récessif (table Un facteur, 71 et 29 dans deux lignes, « Valeurs attendues » = `75, 25`), le choix par défaut donne le test binomial exact : « P value (two-sided) » 0.3564. Le khi-deux (« Khi-deux d’ajustement ») donne χ² = 0,8533, 1 ddl, P = 0,3556 : avec 100 individus, l'approximation est excellente.

### Rédiger les résultats

« Les effectifs observés (315, 108, 101 et 32 ; N = 556) ne s'écartent pas significativement des proportions 9:3:3:1 attendues (khi-deux d'ajustement : χ² = 0,47 ; 3 ddl ; P = 0,93). »

### Pièges fréquents

- **Saisir des pourcentages ou des mesures** comme valeurs observées : le test dépend de N, et 50 % de 10 n'est pas 50 % de 1000.
- **Estimer les proportions attendues sur les données** sans réduire les degrés de liberté.
- **Mal saisir les valeurs attendues** : nombre de valeurs différent du nombre de catégories, virgule décimale, ordre différent de celui des lignes.
- **Appliquer le khi-deux à de petits effectifs attendus.**
- **Conclure qu'un modèle est démontré** parce que P est grand.

## Valeurs P multiples (FDR)

Cette analyse corrige pour la multiplicité une liste de P obtenus par ailleurs, saisis un par ligne : contrôle du taux de fausses découvertes (FDR, valeurs q) ou du risque d'au moins un faux positif (FWER, P ajustés). Les notions et les formules de chaque méthode sont au chapitre 10 (section « Comparaisons multiples »), avec un exemple de dix P traité par toutes les méthodes ; cette section décrit l'analyse elle-même.

### Quand l'utiliser

- De nombreux tests ont été faits séparément (un par gène, protéine, biomarqueur ou critère secondaire, éventuellement dans d'autres analyses ou d'autres logiciels) et leurs P doivent être interprétés ensemble.
- Si l'analyse Variance qui a produit les P propose sa propre correction (comparaisons multiples d'une ANOVA, **Tests t ligne par ligne**), utilisez plutôt cette option.

### Hypothèses et vérifications

- Chaque P doit être **valide** (hypothèses de son test respectées) ; les P de tests discrets (test exact de Fisher sur de petits effectifs) rendent les corrections conservatrices.
- La **famille** est définie avant de voir les résultats et contient **tous** les tests réalisés, pas seulement ceux qui semblent intéressants.
- **Dépendance** : Bonferroni et Holm sont valides quelle que soit la dépendance entre les tests, de même que Benjamini-Yekutieli pour le FDR ; Šídák, Holm-Šídák et Hochberg (version ascendante de Holm, au moins aussi puissante) supposent des tests indépendants ou positivement dépendants ; Benjamini-Hochberg contrôle le FDR pour des tests indépendants ou positivement dépendants, la procédure en deux étapes (BKY) a été démontrée pour des tests indépendants.

### Pas à pas dans Variance

1. Dans une table Un facteur, saisissez les P dans la première colonne, un par ligne, sous forme de nombres entre 0 et 1 (le titre de chaque ligne peut nommer le test). Seul le premier jeu de données coché est analysé ; les cellules vides sont ignorées ; une valeur hors de [0 ; 1] arrête l'analyse avec le message « P values must be between 0 and 1 ».
2. Choisissez **Analyse › Décrire et explorer › Valeurs P multiples (FDR)**.
3. Onglet **Options** :
  - « Approche » : « FDR, méthode en deux étapes de Benjamini, Krieger et Yekutieli » (par défaut), « FDR : Benjamini et Hochberg », « FDR : Benjamini et Yekutieli », « Bonferroni », « Šídák », « Holm », « Holm-Šídák » ou « Hochberg (ascendant) » ;
  - « Q du FDR ou alpha souhaité (%) » : Q pour les méthodes FDR, α pour les autres, en pourcentage (5 par défaut, de 0,001 à 50).
4. **OK**.

### Calculs

Avec P₍₁₎ ≤ … ≤ P₍ₘ₎ les m P triés (formules détaillées au chapitre 10) :

```
FDR (valeurs q)
  Benjamini-Hochberg    q₍ᵢ₎ = min sur j ≥ i de min(1 ; m · P₍ⱼ₎ / j)
  Benjamini-Yekutieli   même formule multipliée par c(m) = 1 + 1/2 + … + 1/m
  BKY (deux étapes)     Q' = Q / (1 + Q) ; étape 1 : BH au niveau Q' → r₁ découvertes ;
                        étape 2 : BH au niveau Q' · m / (m − r₁) (si 0 < r₁ < m) ;
                        q = plus petit Q qui fait de l'hypothèse une découverte
                        (calculé par dichotomie)
FWER (P ajustés)
  Bonferroni            min(1 ; m · P)
  Šídák                 1 − (1 − P)^m
  Holm                  max sur j ≤ i de min(1 ; (m − j + 1) · P₍ⱼ₎)
  Holm-Šídák            max sur j ≤ i de 1 − (1 − P₍ⱼ₎)^(m − j + 1)
  Hochberg              min sur j ≥ i de min(1 ; (m − j + 1) · P₍ⱼ₎)       (ascendant)
Décision : « Yes » si q ≤ Q (FDR) ou si P ajusté ≤ α (FWER)
```

Pour BKY, les découvertes sont celles de la procédure appliquée au Q choisi ; elles coïncident avec q ≤ Q.

### Lire les résultats

L'onglet « Summary » donne « Count of P values » et « Discoveries » (méthodes FDR) ou « Significant » (autres méthodes). L'onglet « P value stack » commence par le nom de la méthode (« Two-stage FDR of Benjamini, Krieger and Yekutieli », « Benjamini-Hochberg (FDR) », « Benjamini-Yekutieli (FDR) », « Bonferroni-Dunn », « Šídák-Bonferroni », « Holm » ou « Holm-Šídák »), puis donne une ligne par P, du plus petit au plus grand, désignée par le titre de sa ligne : « Rank », « P value », « q value » ou « Adjusted P », et « Discovery? » ou « Significant? ».

La table de sortie « P values in order » (X = « Rank », Y = « P value ») est tracée en points. Si toutes les hypothèses nulles étaient vraies, les P suivraient une loi uniforme et les points s'aligneraient à peu près sur la droite qui va de 0 au rang 0 à 1 au rang m ; un excès de petits P à gauche signale des effets réels.

Une valeur q est un niveau de FDR : déclarer découvertes toutes les hypothèses dont q ≤ 0,05, c'est accepter qu'en moyenne 5 % au plus de ces découvertes soient fausses. Ce n'est pas la probabilité qu'une hypothèse particulière soit fausse.

### Exemple travaillé

Douze P (douze biomarqueurs) saisis dans une colonne : 0,0002 ; 0,0011 ; 0,0034 ; 0,0087 ; 0,0121 ; 0,0198 ; 0,0312 ; 0,0455 ; 0,134 ; 0,278 ; 0,512 ; 0,893. Avec « Q du FDR ou alpha souhaité (%) » = 5, le nombre de résultats positifs dépend de la méthode :

| Méthode | « Discoveries » ou « Significant » |
|---|---|
| FDR, méthode en deux étapes de Benjamini, Krieger et Yekutieli | 8 |
| FDR : Benjamini et Hochberg | 6 |
| FDR : Benjamini et Yekutieli | 3 |
| Bonferroni, Šídák, Holm, Holm-Šídák | 3 |

Calcul à la main :

```
BH    q₍₆₎ = min(12 × 0,0198/6 ; 12 × 0,0312/7 ; …) = 0,0396 ≤ 0,05
      q₍₇₎ = min(12 × 0,0312/7 ; 12 × 0,0455/8 ; …) = 0,0535 > 0,05      → 6 découvertes
BKY   Q' = 0,05 / 1,05 = 0,047619
      étape 1 : seuils k × Q'/12 = k × 0,003968 ; P₍₆₎ = 0,0198 ≤ 0,02381,
                P₍₇₎ = 0,0312 > 0,02778 et aucun rang suivant ne passe → r₁ = 6
      étape 2 : m − r₁ = 6 ; seuils k × Q'/6 = k × 0,007937 ;
                P₍₈₎ = 0,0455 ≤ 0,0635, P₍₉₎ = 0,134 > 0,0714 et suivants → 8 découvertes
Holm  12 × 0,0002 = 0,0024 ; 11 × 0,0011 = 0,0121 ; 10 × 0,0034 = 0,034 ;
      9 × 0,0087 = 0,0783 > 0,05                                   → 3 significatifs
```

Avec la méthode par défaut, la colonne « q value » donne 0.0322 au rang 7 et 0.0412 au rang 8, puis 0.0732 au rang 9. Au rang 8, q est **inférieur** au P (0,0455) : la procédure en deux étapes estime à 6 le nombre d'hypothèses nulles vraies parmi 12 et gagne ainsi de la puissance. Parmi les 8 découvertes, on attend en moyenne au plus 0,05 × 8 = 0,4 fausse découverte, sans savoir laquelle.

### Rédiger les résultats

« Les P des 12 biomarqueurs ont été corrigés par la procédure en deux étapes de Benjamini, Krieger et Yekutieli (FDR Q = 5 %) ; 8 biomarqueurs sont des découvertes (q ≤ 0,041). » Donnez la méthode, la taille de la famille et Q ou α.

### Pièges fréquents

- **Choisir la méthode ou Q après avoir vu les résultats.**
- **Ne saisir que les P « intéressants »** : la correction n'a de sens que sur la famille complète.
- **Réunir des familles différentes** (critère principal et analyses exploratoires) dans une même pile.
- **Saisir « <0.001 »** : c'est un texte, ignoré ; saisissez la valeur numérique.
- **Lire une valeur q comme le P d'un test isolé.**

## Lissage, dérivée et intégrale d’une courbe

Cette analyse transforme chaque courbe d'une table XY en une nouvelle courbe : lissée par un filtre de Savitzky-Golay, dérivée (première ou seconde), ou intégrée. Le résultat est une table de sortie XY, tracée automatiquement en lignes.

### Quand l'utiliser

- **Lisser** un signal bruité pour le montrer ou en suivre la tendance. Les analyses statistiques (régressions, tests) se font sur les données brutes : un lissage crée des valeurs corrélées et une précision apparente qui faussent P et IC.
- **Dériver** pour obtenir une vitesse (variation d'une concentration, croissance) ou repérer le point de pente maximale (maximum de la dérivée première, point d'inflexion d'une sigmoïde).
- **Intégrer** pour obtenir une quantité cumulée : aire sous la courbe jusqu'à chaque X, quantité excrétée cumulée.

### Hypothèses et vérifications

- Le filtre de Savitzky-Golay (1964) a été établi pour des X **équidistants** ; Variance ajuste chaque polynôme local en fonction des X eux-mêmes, si bien que des X inégalement espacés sont pris en compte (avec des X équidistants, on retrouve exactement le filtre classique).
- La dérivation par différences **amplifie le bruit** : la dérivée seconde d'une courbe bruitée est souvent inutilisable sans lissage préalable.
- Les réplicats sont remplacés par leur moyenne et les points sont triés par X ; lignes sans X ou sans Y ignorées.

### Pas à pas dans Variance

1. Affichez une table XY et choisissez **Analyse › Décrire et explorer › Lissage, dérivée et intégrale d’une courbe**.
2. Onglet **Options** :
  - « Opération » : « Lisser (Savitzky-Golay) » (par défaut), « Dérivée première », « Dérivée seconde » ou « Intégrale » ;
  - « Voisins de chaque côté » : k voisins de chaque côté (2 par défaut, de 0 à 50), soit une fenêtre de 2k + 1 points ; 0 ne lisse pas ;
  - « Degré du polynôme de lissage » : « Zéro (moyenne mobile) », « Deuxième » (par défaut), « Quatrième » ou « Sixième » ;
  - « Lisser avant de dériver ou d’intégrer » (décochée) : lisse d'abord, avec les deux réglages précédents ;
  - « Intégrale : valeur de Y au premier X » : valeur de départ de l'intégrale (0 par défaut).
3. Onglet **Jeux de données** : cochez les courbes, puis **OK**.

### Calculs

```
Lissage (point i, k voisins, degré d) :
  fenêtre = points i − k … i + k, tronquée aux extrémités des données
  polynôme de degré min(d ; nombre de X distincts de la fenêtre − 1), ajusté par moindres
  carrés en fonction de l'écart xj − xi ; valeur lissée = polynôme en xi
  exemple, 5 points et degré 2 : ŷᵢ = (−3yᵢ₋₂ + 12yᵢ₋₁ + 17yᵢ + 12yᵢ₊₁ − 3yᵢ₊₂) / 35
  degré 0 : moyenne mobile simple des points de la fenêtre
Dérivée première : (yᵢ₊₁ − yᵢ₋₁) / (xᵢ₊₁ − xᵢ₋₁) ; aux extrémités, différence avec
                   le seul voisin : (y₂ − y₁)/(x₂ − x₁) et (yₙ − yₙ₋₁)/(xₙ − xₙ₋₁)
Dérivée seconde  : la dérivée première appliquée deux fois (points i − 2 … i + 2)
Intégrale        : I₁ = Y0 ;  Iᵢ₊₁ = Iᵢ + (yᵢ + yᵢ₊₁)/2 · (xᵢ₊₁ − xᵢ)          (trapèzes)
```

Le lissage et les dérivées sont calculés sur les valeurs diminuées du premier point de la courbe (soustraction exacte pour des valeurs proches), y compris les moyennes des réplicats : cela ne change ni la courbe lissée ni ses dérivées, et des valeurs proches de 10⁹ gardent tous leurs chiffres.

Conséquences pratiques :

- un degré supérieur ou égal à 2k fait passer le polynôme par tous les points de la fenêtre : **aucun lissage** (degré 4 ou 6 avec 2 voisins, degré 2 avec 1 voisin) ;
- aux extrémités, la fenêtre est tronquée et le lissage s'affaiblit : avec 2 voisins et le degré 2, le premier et le dernier point ne changent pas ;
- la moyenne mobile (degré 0) écrase les pics et déforme les extrémités d'une courbe à forte pente.

### Lire les résultats

L'onglet « Summary » donne « Operation » (le libellé de l'opération) et « Data sets » (nombre de courbes traitées). La table de sortie (« Smoothed », « First derivative », « Second derivative » ou « Integral », suivi du nom de la table) a la colonne X de la table d'origine et une colonne par jeu de données ; ses X sont ceux de tous les jeux réunis, chaque jeu n'ayant de valeur qu'à ses propres X. Une dérivée s'exprime en unités de Y par unité de X, une intégrale en unités de Y × X.

### Exemple travaillé

Données : exemple XY « Décroissance exponentielle (cinétique) » (moyennes des doublons données dans la section Aire sous la courbe).

- « Intégrale » (Y0 = 0) : 0 ; 86,745 ; 151,1825… et 367,28 à X = 11, exactement la « Total Area » d'Aire sous la courbe avec une ligne de base nulle : la dernière valeur de l'intégrale cumulée est l'aire sous la courbe.
- « Dérivée première » : à X = 0, (72,74 − 100,75)/1 = −28,01 ; à X = 1, (56,135 − 100,75)/(2 − 0) = −22,3075 unités de concentration par heure.
- « Lisser (Savitzky-Golay) », réglages par défaut : à X = 5, (−3 × 41,56 + 12 × 31,045 + 17 × 26,15 + 12 × 21,65 − 3 × 17,175)/35 = 25,734 ; à X = 0, la valeur reste 100,75. Avec « Quatrième », la table de sortie reproduit exactement les moyennes ; avec « Zéro (moyenne mobile) », X = 0 donne (100,75 + 72,74 + 56,135)/3 = 76,54, très loin de 100,75.

Sur l'exemple XY « Dose-réponse (log de la dose, réplicats) », la dérivée première de « Control » est maximale à X = −6,5 (50,60, contre 49,63 à X = −7) ; avec « Lisser avant de dériver ou d’intégrer », elle l'est à X = −7 (48,45, contre 47,37 à −6,5). Le point de pente maximale se situe donc entre −7 et −6,5, ce qui concorde avec le LogEC50 de la régression non linéaire (−6,780, chapitre 17) ; mais la dérivée ne le situe qu'au point de mesure le plus proche. Pour estimer un paramètre, ajustez un modèle.

### Rédiger les résultats

« Pour la figure, les courbes ont été lissées par un filtre de Savitzky-Golay (polynôme de degré 2, fenêtre de 5 points) ; toutes les analyses portent sur les données brutes. »

### Pièges fréquents

- **Analyser des données lissées** (régression, test) comme si chaque point était une mesure indépendante.
- **Lisser des X inégalement espacés** avec un filtre qui ne tient compte que des rangs.
- **Choisir un degré trop élevé** pour le nombre de voisins : la courbe ne change pas.
- **Dériver deux fois une courbe bruitée** sans lissage préalable.
- **Traiter ensemble des courbes qui n'ont pas les mêmes X** : des valeurs manquent dans la table de sortie.

## Références

- Anderson TW, Darling DA. A test of goodness of fit. *Journal of the American Statistical Association* 1954;49:765-769.
- Anscombe FJ, Glynn WJ. Distribution of the kurtosis statistic b₂ for normal samples. *Biometrika* 1983;70:227-234.
- Benjamini Y, Hochberg Y. Controlling the false discovery rate: a practical and powerful approach to multiple testing. *Journal of the Royal Statistical Society, Series B* 1995;57:289-300.
- Benjamini Y, Krieger AM, Yekutieli D. Adaptive linear step-up procedures that control the false discovery rate. *Biometrika* 2006;93:491-507.
- Benjamini Y, Yekutieli D. The control of the false discovery rate in multiple testing under dependency. *Annals of Statistics* 2001;29:1165-1188.
- Cochran WG. Some methods for strengthening the common χ² tests. *Biometrics* 1954;10:417-451.
- D'Agostino RB. Transformation to normality of the null distribution of g₁. *Biometrika* 1970;57:679-681.
- D'Agostino RB, Belanger A, D'Agostino RB Jr. A suggestion for using powerful and informative tests of normality. *The American Statistician* 1990;44:316-321.
- D'Agostino R, Pearson ES. Tests for departure from normality. Empirical results for the distributions of b₂ and √b₁. *Biometrika* 1973;60:613-622.
- D'Agostino RB, Stephens MA (éd.). *Goodness-of-Fit Techniques*. Marcel Dekker, 1986.
- Dallal GE, Wilkinson L. An analytic approximation to the distribution of Lilliefors's test statistic for normality. *The American Statistician* 1986;40:294-296.
- Freedman D, Diaconis P. On the histogram as a density estimator: L₂ theory. *Zeitschrift für Wahrscheinlichkeitstheorie und verwandte Gebiete* 1981;57:453-476.
- Holm S. A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics* 1979;6:65-70.
- Hyndman RJ, Fan Y. Sample quantiles in statistical packages. *The American Statistician* 1996;50:361-365.
- Joanes DN, Gill CA. Comparing measures of sample skewness and kurtosis. *Journal of the Royal Statistical Society, Series D (The Statistician)* 1998;47:183-189.
- Lilliefors HW. On the Kolmogorov-Smirnov test for normality with mean and variance unknown. *Journal of the American Statistical Association* 1967;62:399-402.
- Matthews JNS, Altman DG, Campbell MJ, Royston P. Analysis of serial measurements in medical research. *BMJ* 1990;300:230-235.
- Motulsky HJ. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Razali NM, Wah YB. Power comparisons of Shapiro-Wilk, Kolmogorov-Smirnov, Lilliefors and Anderson-Darling tests. *Journal of Statistical Modeling and Analytics* 2011;2:21-33.
- Rochon J, Gondan M, Kieser M. To test or not to test: preliminary assessment of normality when comparing two independent samples. *BMC Medical Research Methodology* 2012;12:81.
- Royston P. Remark AS R94: a remark on algorithm AS 181: the W-test for normality. *Applied Statistics* 1995;44:547-551.
- Savitzky A, Golay MJE. Smoothing and differentiation of data by simplified least squares procedures. *Analytical Chemistry* 1964;36:1627-1639.
- Shapiro SS, Wilk MB. An analysis of variance test for normality (complete samples). *Biometrika* 1965;52:591-611.
- Šidák Z. Rectangular confidence regions for the means of multivariate normal distributions. *Journal of the American Statistical Association* 1967;62:626-633.
- Sturges HA. The choice of a class interval. *Journal of the American Statistical Association* 1926;21:65-66.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson, 2010.
