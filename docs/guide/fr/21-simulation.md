# Simulation

Les analyses du menu **Analyse › Simuler** fabriquent des données à partir d'un modèle que vous fixez, puis permettent de refaire l'expérience autant de fois que nécessaire. **Données XY aléatoires** produit des courbes (Y fonction de X, plus une erreur aléatoire), **Groupes aléatoires** des groupes de valeurs, **Table 2×2 aléatoire** un tableau 2×2 tiré selon l'un de trois plans d'étude ; **Simulation de Monte-Carlo** recommence une simulation et l'analyse de ses données des centaines ou des milliers de fois, puis résume les résultats obtenus. Comme la vérité est connue (c'est vous qui l'avez choisie), on mesure ce que fait réellement une méthode : la puissance d'un test, son taux d'erreur de type I quand ses hypothèses ne sont pas respectées, la couverture d'un intervalle de confiance, le biais et la précision d'une estimation. Les notions d'erreur de type I et II, de puissance et d'intervalle de confiance sont exposées au chapitre 10 ; les tests et ajustements répétés dans les exemples, aux chapitres 14, 15 et 17.

---

## Principes communs

### Générateur de nombres aléatoires

Les quatre analyses utilisent le même générateur pseudo-aléatoire, `xoshiro256**` (Blackman et Vigna, 2021) : un état de 256 bits, initialisé à partir de la graine par l'algorithme SplitMix64 (Steele, Lea et Flood, 2014), produit une suite de nombres de 64 bits entièrement déterminée par la graine. Les lois utilisées en dérivent ainsi :

```
uniforme U        u = (k + 0,5) / 2⁵³, k = les 53 bits de poids fort du nombre tiré
                  (0 < u < 1 : jamais exactement 0 ni 1)
normale Z         méthode polaire de Marsaglia : u, v uniformes sur ]−1 ; 1[, s = u² + v²,
                  recommencer tant que s ≥ 1 ; z₁ = u·√(−2·ln s / s), z₂ = v·√(−2·ln s / s)
                  (z₂ est gardé pour l'appel suivant)
khi-deux χ²(ν)    2 × Gamma(ν/2), loi gamma tirée par la méthode de Marsaglia et Tsang
Student T(ν)      Z / √(χ²(ν) / ν)
Cauchy C          tan(π·(U − 0,5))
Poisson(λ)        λ < 30 : le plus petit k tel que U₁·U₂·…·U(k+1) ≤ e^(−λ)
                  λ ≥ 30 : rejet transformé PTRS (Hörmann, 1993)
binomiale(n, p)   nombre de succès dont le rang, somme de temps d'attente géométriques,
                  reste ≤ n (Devroye, 1986) ; si p > 0,5 : n − Bin(n, 1 − p)
```

La méthode polaire est une variante de la transformation de Box et Muller (1958) qui évite le calcul des sinus et cosinus. Un générateur pseudo-aléatoire est déterministe : avec la même version de Variance, la même graine redonne exactement les mêmes nombres, ce qui rend une simulation reproductible.

### Graines et reproductibilité

Chaque analyse de la famille a une option « Graine aléatoire » :

- **0** (valeur par défaut) : graine automatique. Variance en tire une à la création de l'analyse et la garde avec elle : modifier les paramètres ne change pas les nombres tirés. **Relancer la simulation** (Maj+F9 ; menu **Analyse**, ruban, ou bouton **Relancer la simulation** de la feuille de résultats) tire une nouvelle graine, donc de nouvelles données, et les analyses qui en dépendent sont recalculées. Les trois simulations de données n'affichent pas cette graine : vous ne pourrez pas la citer.
- **Un entier ≥ 1** : graine fixe. Les données sont identiques à chaque calcul, même après **Relancer la simulation**.

Deux simulations lancées avec la même graine tirent les mêmes nombres aléatoires : dans ce chapitre, le premier écart normal de la graine 1 vaut 1,884, qu'il s'ajoute à une courbe ou à un groupe de valeurs. Comparer deux scénarios avec la même graine (« nombres aléatoires communs ») isole l'effet des paramètres ; en contrepartie, les deux résultats ne sont pas indépendants.

### Modèles d'erreur

**Données XY aléatoires** et **Groupes aléatoires** partagent l'onglet **Erreur aléatoire**. Pour chaque valeur, μ est la valeur vraie (Y donné par l'équation, ou moyenne du groupe) et σ le nombre saisi dans « ET (ou % pour une erreur relative, échelle pour Cauchy) » (1 par défaut) ; Z est une variable normale centrée réduite.

| « Erreur aléatoire » | Valeur simulée | Moyenne et dispersion de la valeur simulée |
|---|---|---|
| Gaussienne (ET absolu) (par défaut) | μ + σ·Z | moyenne μ, SD σ |
| Gaussienne (relative, % de Y) | μ + μ·(σ/100)·Z | moyenne μ, SD égale à σ % de μ en valeur absolue (coefficient de variation constant) |
| Double gaussienne (5 % des points avec un ET 10 fois plus grand) | μ + σ·Z, ou μ + 10σ·Z avec la probabilité 0,05 | moyenne μ, SD σ·√(0,95 + 0,05 × 100) = 2,44σ |
| Poisson | entier tiré d'une loi de Poisson de paramètre max(μ, 0) ; σ est ignoré | moyenne μ, SD √μ |
| Loi t | μ + σ·T(ν), ν = « Degrés de liberté (loi t) » (3 par défaut, au moins 1) | moyenne μ si ν > 1 ; SD σ·√(ν / (ν − 2)) si ν > 2, infinie sinon |
| Lorentzienne (Cauchy) | μ + σ·C | ni moyenne ni SD ; médiane μ, quartiles μ − σ et μ + σ |
| Aucune erreur aléatoire | μ | aucune dispersion |

Pour la loi t, σ est donc un facteur d'échelle et non l'écart-type : avec 3 degrés de liberté, la SD vaut 1,73σ. « Proportion de valeurs aberrantes (%) » (0 par défaut) ajoute des valeurs aberrantes : chaque valeur, indépendamment des autres et avec une probabilité égale à ce pourcentage, est déplacée de ±10 × max(SD du point, 0,1·|μ|), le signe étant tiré à pile ou face ; la SD du point est σ, ou |μ|·σ/100 avec l'erreur relative, ou √μ avec Poisson. Une valeur non finie (équation non définie pour un X, par exemple) est laissée vide.

### Bonnes pratiques

- **Fixez la graine et rapportez-la**, avec le nombre de simulations, tous les paramètres (lois, moyennes, SD, effectifs) et la version de Variance : c'est ce qui rend une simulation vérifiable par d'autres.
- **Donnez l'erreur de Monte Carlo** : une proportion estimée sur N simulations a une erreur type √(p(1 − p)/N), et Variance affiche son intervalle de confiance à 95 %. 1 000 simulations donnent un ordre de grandeur (± 2,5 points autour de 80 %), pas de quoi distinguer 94 % de 95 %.
- **Calculez la puissance avant l'étude**, pour la plus petite taille d'effet jugée importante (scientifiquement ou cliniquement) et une variabilité réaliste, jamais avec l'effet observé après coup : la « puissance observée » n'est qu'une transformation de la valeur P (chapitre 10 ; Hoenig et Heisey, 2001).
- **Une simulation ne vaut que par ses hypothèses** : loi des erreurs, SD, indépendance des observations, plan, effectif réellement analysable (perdus de vue, exclusions). Simulez plusieurs scénarios plausibles (SD plus grande, distribution asymétrique, valeurs aberrantes) et rapportez-les tous.
- **Vérifiez d'abord un cas dont la réponse est connue** : sous l'hypothèse nulle, avec des données conformes aux hypothèses du test, la fraction de P < 0,05 doit être proche de 0,05 ; avec des données normales, l'IC à 95 % d'une moyenne doit contenir la vraie valeur dans 95 % des cas. Morris, White et Crowther (2019) proposent un plan pour décrire une étude de simulation : objectifs, mécanisme de génération des données, quantité estimée, méthodes comparées, mesures de performance.

---

## Données XY aléatoires

**Données XY aléatoires** crée une table XY dont les Y suivent une équation choisie, avec des valeurs de paramètres fixées par vous, plus une erreur aléatoire : une série de X, un ou plusieurs jeux de données, une ou plusieurs répétitions par X. Comme les vrais paramètres sont connus, on vérifie qu'un ajustement les retrouve et, avec **Simulation de Monte-Carlo**, avec quelle précision un plan expérimental donné (nombre et position des X, répétitions) permet de les estimer.

### Quand l'utiliser

- Préparer une expérience dose-réponse ou cinétique : combien de X, sur quel intervalle, combien de répétitions pour estimer K, une EC50 ou une demi-vie avec la précision voulue (chapitre 17).
- Vérifier qu'une méthode d'ajustement (pondération, détection de valeurs aberrantes, comparaison de modèles) se comporte bien avec le modèle d'erreur attendu.
- Enseigner ou tester : des données dont on connaît la vérité.
- Pas pour compléter des données réelles ni pour remplacer des mesures manquantes.

### Hypothèses et vérifications

Le modèle simulé suppose :

- **des erreurs indépendantes** : chaque point, chaque répétition et chaque jeu de données reçoit sa propre erreur ; les répétitions ne sont donc pas des mesures répétées sur un même sujet (aucun effet sujet, aucune corrélation) ;
- **la même loi d'erreur partout**, sauf pour l'erreur relative (SD proportionnelle à Y) et la loi de Poisson (variance égale à Y) ;
- **des X exacts** : aucune erreur n'est ajoutée aux X ;
- **les mêmes paramètres pour tous les jeux de données** : les jeux « Simulated A », « Simulated B »… ne diffèrent que par le bruit.

Avant d'exploiter une simulation, comparez-la à des données réelles ou pilotes : même allure de courbe, même dispersion (Sy.x d'un ajustement), même lien entre dispersion et niveau de Y (constante ou proportionnelle). Relisez aussi les valeurs de paramètres affichées dans l'onglet **Simulation**.

### Pas à pas dans Variance

1. Rendez active une table quelconque : la simulation ne lit la table que si vous lui demandez ses X. Choisissez **Analyse › Simuler › Données XY aléatoires**.
2. Onglet **Valeurs X** :
  - « Valeurs X » : « Générer une série » (par défaut) ou « Utiliser les valeurs X de la table d’entrée » (les X de la table active, lignes sans X ignorées ; si la table n'a pas de colonne X, la série est générée sans avertissement) ;
  - « X de départ » (0), « Incrément » (1) et « Nombre de valeurs X » (10, de 1 à 100 000) définissent la série.
3. Onglet **Valeurs Y** :
  - « Équation » : une équation de la bibliothèque (chapitre 17) ou une équation enregistrée dans le projet ; par défaut « Décroissance exponentielle, une phase » ;
  - « Équation personnalisée » : une équation saisie (même syntaxe qu'au chapitre 17) ; si ce champ n'est pas vide, il remplace l'équation choisie dans la liste ;
  - « Valeurs des paramètres » : une ligne par paramètre, « Nom = valeur » (par défaut « Y0 = 100 », « Plateau = 10 », « K = 0.3 »). Les noms ne tiennent pas compte des majuscules ; la valeur peut être une expression constante (« ln(2)/2 ») et s'écrit avec le point décimal. **un paramètre absent prend la valeur 1** (un avertissement le signale), et un nom qui n'est pas un paramètre de l'équation est refusé avec un message ;
  - « Nombre de jeux de données » (1, de 1 à 100) et « Réplicats par X » (1, de 1 à 100).
4. Onglet **Erreur aléatoire** : loi, SD, degrés de liberté, fraction de valeurs aberrantes et graine (voir « Modèles d'erreur » plus haut).
5. **OK**. Variance crée la feuille de résultats « Random XY Data of … » et un graphe XY des points simulés.
6. Pour analyser les données simulées, gardez cette feuille de résultats active (ou son graphe) et choisissez l'analyse, par exemple **Analyse › Courbes et régression › Régression non linéaire** ; vous pouvez aussi utiliser **Analyser ces résultats** sur l'onglet ⊞ « Simulated data ». **Relancer la simulation** (Maj+F9) tire alors de nouvelles données et l'ajustement est refait.

### Calculs

```
X(i)        = x₀ + i·Δx                 i = 0, …, n − 1
              (x₀ : « X de départ », Δx : « Incrément », n : « Nombre de valeurs X »)
              ou les X de la table d'entrée
μ(i)        = f(X(i) ; θ)               θ : valeurs de « Valeurs des paramètres » (1 si absente)
Y(i, j, k)  = μ(i) + erreur             j : jeu de données, k : répétition
```

L'erreur suit la loi choisie dans « Erreur aléatoire » (tableau des modèles d'erreur). Les nombres aléatoires sont consommés jeu par jeu, puis X par X, puis répétition par répétition : changer le nombre de jeux ou de répétitions change donc les valeurs tirées pour les points suivants. L'équation par défaut :

```
Exponential decay, one phase
   Y = (Y0 − Plateau)·exp(−K·X) + Plateau
   Y0 : valeur en X = 0 ; Plateau : valeur limite ; K : constante de vitesse
   demi-vie = ln 2 / K ; constante de temps Tau = 1 / K
```

### Lire les résultats

L'onglet **Simulation** rappelle le modèle : « Equation » (nom de l'équation, ou « Custom equation »), « X values » (nombre de X), « Data sets », « Replicates », puis une ligne par paramètre avec la valeur réellement utilisée : c'est là qu'on repère un nom mal orthographié (valeur 1). La table de sortie ⊞ « Simulated data » est une table XY : les X, puis un jeu de données par simulation (« Simulated A », « Simulated B »…) avec une sous-colonne par répétition.

### Exemple travaillé

Gardez tous les réglages par défaut (« Décroissance exponentielle, une phase », Y0 = 100, Plateau = 10, K = 0,3, X de 0 à 9, erreur gaussienne de SD 1) et fixez « Graine aléatoire » à 1. Les Y simulés s'écartent de la courbe vraie μ = 90·exp(−0,3·X) + 10 d'écarts normaux de SD 1 :

```
X     μ (vrai)    Y simulé    écart
0     100,000     101,884     +1,884
1      76,674      76,863     +0,190
2      59,393      59,831     +0,438
3      46,591      45,799     −0,792
4      37,107      38,190     +1,083
5      30,082      30,234     +0,153
6      24,877      25,381     +0,505
7      21,021      21,218     +0,197
8      18,165      17,328     −0,837
9      16,048      16,031     −0,017
```

Ajustez ces données avec **Régression non linéaire** et l'équation « Décroissance exponentielle, une phase » (autres options par défaut). Variance affiche, entre autres :

```
Fitted parameters
Y0                              101.5
Plateau                         10.25
K                               0.3055
HalfLife                        2.269
Std. Error
K                               0.008185
95% CI (profile likelihood)
K                               0.2862 to 0.3253
HalfLife                        2.131 to 2.422
Goodness of Fit
R squared                       0.9995
Sy.x                            0.7184
```

L'ajustement retrouve les vraies valeurs (K = 0,3 ; demi-vie = ln 2 / 0,3 = 2,310), toutes deux dans leur intervalle de confiance. Un seul jeu de données ne dit pourtant rien de la précision du plan : recommencez l'expérience 1 000 fois avec **Simulation de Monte-Carlo** (détails dans la section qui lui est consacrée) : « Nombre de simulations » 1000, « Graine aléatoire » 1, « Résultats à collecter » « K; HalfLife », et videz « Compter une simulation quand le résultat » (pas de comptage). L'onglet **Summary** donne :

```
            Mean      SD        2.5th percentile    Median    97.5th percentile    N
K           0.2992    0.01129   0.2769              0.2991    0.3228               1000
HalfLife    2.32      0.08794   2.147               2.318     2.503                1000
```

Avec ce plan, K est estimé sans biais notable : la moyenne des 1 000 estimations (0,2992) s'écarte de 0,3 de 0,0008, environ deux erreurs de Monte Carlo (0,01129 / √1000 = 0,00036), ce qui est négligeable devant la dispersion. Son écart-type (0,0113, soit 3,8 % de K) mesure la précision attendue, et 95 % des estimations tombent entre 0,277 et 0,323. La demi-vie, fonction non linéaire de K, est légèrement surestimée en moyenne (2,320 contre 2,310, soit + 0,4 %) : c'est l'effet attendu de la courbure de ln 2 / K. Pour comparer des plans, modifiez les X de la simulation (par exemple 20 valeurs espacées de 0,5) : la simulation de Monte Carlo est recalculée avec la même graine.

### Rédiger les résultats

« Des données ont été simulées (Variance, Random XY Data) selon Y = (Y0 − Plateau)·exp(−K·X) + Plateau, avec Y0 = 100, Plateau = 10 et K = 0,3, pour X = 0 à 9 (pas de 1, une mesure par X) et une erreur gaussienne de SD 1 (graine 1). Sur 1 000 jeux simulés (graine 1), la régression non linéaire estimait K en moyenne à 0,299 (écart-type 0,011 ; 95 % des estimations entre 0,277 et 0,323). »

### Pièges fréquents

- **Nom de paramètre mal orthographié** : « Platau = 10 » est refusé avec un message qui liste les paramètres de l'équation ; un paramètre omis vaut 1, et un avertissement le signale.
- **Virgule décimale** dans « Valeurs des paramètres » : écrivez « K = 0.3 ».
- **Loi t** : le champ SD est un facteur d'échelle ; la SD réelle vaut σ·√(ν / (ν − 2)).
- **Erreur relative près de Y = 0** : la SD, proportionnelle à Y, devient presque nulle ; pour Y négatif, elle porte sur la valeur absolue.
- **Poisson** : le champ SD est ignoré et un Y négatif donne 0 ; réservez cette loi à des comptages.
- **Répétitions prises pour des mesures répétées** : elles sont indépendantes ; il n'y a pas d'effet sujet.
- **Graine automatique** : sans graine fixe, les données changent à chaque **Relancer la simulation** et la graine utilisée n'est affichée nulle part.

---

## Groupes aléatoires

**Groupes aléatoires** crée une table Un facteur de plusieurs groupes (« Group A », « Group B »…) ayant chacun le même nombre de valeurs : chaque valeur est la moyenne de son groupe plus une erreur aléatoire tirée selon l'un des modèles d'erreur. C'est la brique de base pour étudier par simulation la puissance d'une comparaison de groupes (test t, ANOVA, tests non paramétriques), le comportement d'un test quand les erreurs ne sont pas normales, ou la couverture de l'intervalle de confiance d'une moyenne.

### Quand l'utiliser

- Calculer avant l'étude la puissance, ou l'effectif nécessaire, d'une comparaison de groupes (avec **Simulation de Monte-Carlo**).
- Étudier un test quand les erreurs ne sont pas normales : queues lourdes (« Loi t », « Lorentzienne (Cauchy) »), contamination (« Double gaussienne », « Proportion de valeurs aberrantes (%) »), comptages (« Poisson »).
- Vérifier la couverture de l'IC d'une moyenne.
- Limites : tous les groupes ont le même effectif et le même modèle d'erreur, avec le même σ. Les SD ne diffèrent d'un groupe à l'autre que si elles dépendent de la moyenne (erreur relative, Poisson) : à moyennes égales, les variances sont donc égales, et le scénario classique « variances inégales sous l'hypothèse nulle » (Welch contre Student, chapitre 14) ne peut pas être simulé. Pas de données appariées, pas de loi continue asymétrique (log-normale).

### Hypothèses et vérifications

Le modèle simulé est Y = μ(groupe) + erreur, toutes les erreurs étant indépendantes. Les lignes n'ont donc aucun sens : la 3e valeur du groupe A et la 3e du groupe B ne sont pas liées, et un test apparié sur ces données ne trouverait aucun appariement. La taille d'effet visée se calcule avec la vraie SD du modèle (tableau des modèles d'erreur) : d = (μB − μA) / σ pour l'erreur gaussienne absolue, mais la SD vaut 2,44σ pour « Double gaussienne » et 1,73σ pour la loi t à 3 degrés de liberté. Comparez la dispersion et la forme des données simulées à celles de données pilotes (**Statistiques descriptives**, graphe des valeurs individuelles).

### Pas à pas dans Variance

1. Rendez active une table quelconque (son contenu n'est pas lu) et choisissez **Analyse › Simuler › Groupes aléatoires**.
2. Onglet **Données** :
  - « Nombre de jeux de données » (3 par défaut, de 1 à 100) et « Valeurs par jeu de données » (10, de 1 à 100 000) ;
  - « Moyennes » (« 10, 12, 15 ») : une moyenne par groupe, séparées par des virgules ou des espaces, réutilisées dans l'ordre s'il y en a moins que de groupes (avec 4 groupes et « 10, 12, 15 », le groupe D reçoit 10). Avec des virgules décimales, séparez les moyennes par des points-virgules : « 10,5; 20 » donne 10,5 et 20.
3. Onglet **Erreur aléatoire** : voir « Modèles d'erreur ».
4. **OK**. Variance crée la feuille de résultats « Random Groups of … » et un graphe des valeurs individuelles de chaque groupe.
5. Analysez les données simulées en gardant cette feuille active, par exemple avec **Analyse › Comparer des groupes › Comparaisons de deux groupes** (qui compare par défaut les deux premiers groupes, chapitre 14) ou **ANOVA à un facteur**.

### Calculs

```
Y(g, i) = μ(g) + erreur        g : groupe (A, B, …), i = 1, …, n (« Valeurs par jeu de données »)
μ(g)    = g-ième nombre de « Moyennes », en reprenant la liste au début quand elle est épuisée
```

Les valeurs sont tirées groupe par groupe : tout le groupe A, puis tout le groupe B, etc. L'erreur suit le modèle choisi ; « Proportion de valeurs aberrantes (%) » ajoute ensuite les valeurs aberrantes décrites plus haut.

### Lire les résultats

L'onglet **Simulation** ne contient que « Data sets » et « Values per data set » ; les moyennes et le modèle d'erreur se relisent dans les paramètres (**Paramètres…**, Ctrl+Maj+A). La table de sortie ⊞ « Simulated data » est une table Un facteur avec un jeu de données par groupe.

### Exemple travaillé

**Ce que génèrent les modèles d'erreur.** Un seul groupe de 100 000 valeurs, « Moyennes » 10, σ = 2, graine 7 ; **Statistiques descriptives** appliqué à chaque simulation donne (valeurs arrondies) :

```
« Erreur aléatoire »           moyenne     SD          SD attendue
Gaussienne (ET absolu)         10,001      1,996       2
Gaussienne (relative, % de Y)  10,000      0,1996      0,2 (2 % de 10)
Double gaussienne               9,990      4,863       4,879 (2,44 × 2)
Poisson                        10,004      3,170       3,162 (√10 ; σ ignoré)
Loi t (3 ddl)                  10,021      3,488       3,464 (2 × √3)
Lorentzienne (Cauchy)           8,796    433,5         aucune
```

Pour la loi de Cauchy, la moyenne et la SD d'échantillon n'estiment rien : quelques valeurs extrêmes (de −64 090 à +52 156 ici) les dominent. La médiane (9,99) et l'écart interquartile (3,98) retrouvent en revanche le centre 10 et l'écart 2σ = 4 entre les quartiles.

**Deux petits groupes.** Réglez « Nombre de jeux de données » 2, « Valeurs par jeu de données » 5, « Moyennes » « 10, 15 », SD 10 et graine 1 : la vraie différence est de 5, soit une demi-SD (d = 0,5). Variance tire :

```
Group A    28,844    11,898    14,383     2,077    20,829     moyenne 15,61
Group B    16,525    20,045    16,971     6,630    14,828     moyenne 15,00
```

Le test t non apparié (**Comparaisons de deux groupes**, options par défaut) donne P = 0.9067 (t = −0,121, 8 ddl) et un IC à 95 % de la différence B − A de −12,17 à 10,95 : avec 5 valeurs par groupe, l'échantillon inverse même le sens de la vraie différence. Ce n'est pas une anomalie : la puissance de ce plan n'est que de 11 % (calcul exact par la loi t non centrale). La section **Simulation de Monte-Carlo** montre comment l'estimer par simulation et choisir l'effectif.

### Rédiger les résultats

« Deux groupes de 64 valeurs ont été simulés (Variance, Random Groups) : moyennes 10 et 15, erreur gaussienne de SD 10 (d = 0,5), graine 1. » Précisez toujours le modèle d'erreur, la SD réelle quand le champ SD n'en est pas une (loi t, Double Gaussian) et la graine.

### Pièges fréquents

- **Virgule décimale dans « Moyennes »** : sans point-virgule dans la liste, la virgule sépare deux moyennes (« 10,5 » donne 10 et 5).
- **Moyennes réutilisées** : avec moins de moyennes que de groupes, la liste recommence au début sans avertissement.
- **σ n'est pas toujours la SD** : la taille d'effet d = Δ / SD doit utiliser la SD réelle du modèle (loi t, Double Gaussian) ; pour la loi de Cauchy, les « moyennes » sont des centres (médianes) et un test de comparaison de moyennes n'a pas d'objet défini.
- **Groupes de même taille et de même σ** : impossible de simuler des effectifs inégaux, ou des SD inégales à moyennes égales.
- **Pas d'appariement** : les lignes ne relient pas les groupes ; un test apparié sur ces données n'a pas de sens.
- **Poisson** : le champ SD est ignoré ; « Moyennes » sont les paramètres λ (≥ 0).

---

## Table 2×2 aléatoire

**Table 2×2 aléatoire** tire un tableau 2×2 de comptages, lignes « Exposed / treated » et « Control », colonnes « Outcome » et « No outcome », par des tirages binomiaux qui respectent l'un de trois plans d'étude : chacun fixe des totaux différents. On s'en sert pour estimer la puissance d'une comparaison de deux proportions (test exact de Fisher, khi-deux) et le taux d'erreur réel de ces tests sur de petits effectifs.

### Quand l'utiliser

- Avant un essai, une cohorte ou une étude cas-témoins : puissance du test prévu pour les proportions attendues et l'effectif envisagé.
- Connaître le taux d'erreur de type I réel du test exact de Fisher ou du khi-deux (avec ou sans correction de Yates) pour un petit effectif.
- Enseigner ce que fixe chaque plan et les mesures d'effet qui y ont un sens : risque relatif dans un plan prospectif, odds ratio dans un plan cas-témoins (chapitre 15).

### Hypothèses et vérifications

- **Sujets indépendants, de même probabilité dans un groupe** : ni grappes (plusieurs patients d'un même service), ni hétérogénéité qui créerait une surdispersion.
- **Plan prospectif ou expérimental** : les totaux de lignes sont fixés (n₁ exposés ou traités, n₂ témoins) ; le nombre d'événements suit une loi binomiale de probabilité p₁ ou p₂.
- **Plan cas-témoins** : les totaux de colonnes sont fixés (n₁ cas dans « Outcome », n₂ témoins dans « No outcome ») ; le nombre d'exposés suit une loi binomiale de probabilité p₁ chez les cas et p₂ chez les témoins. p₁ et p₂ sont alors des **probabilités d'exposition**.
- **Plan transversal** : seul le total N = n₁ + n₂ est fixé ; chaque sujet tombe dans la ligne 1 avec la probabilité « Étude transversale : probabilité d’être en ligne 1 », puis présente l'événement avec la probabilité p₁ ou p₂ de sa ligne.

Les probabilités doivent venir de la littérature ou d'une étude pilote, pas du résultat espéré, et le plan simulé doit être celui de l'étude prévue.

### Pas à pas dans Variance

1. Rendez active une table quelconque et choisissez **Analyse › Simuler › Table 2×2 aléatoire**.
2. Onglet **Plan** :
  - « Plan » : « Prospective / expérimentale (totaux des lignes fixés) » (par défaut), « Cas-témoins (totaux des colonnes fixés) » ou « Transversale (total général fixé) » ;
  - « Sujets de la ligne 1 (ou de la colonne 1) » et « Sujets de la ligne 2 (ou de la colonne 2) » (100 et 100) ;
  - « Probabilité de l’issue en ligne 1 (ou de l’exposition en colonne 1) » (0.3) et « Probabilité de l’issue en ligne 2 (ou de l’exposition en colonne 2) » (0.15) ;
  - « Étude transversale : probabilité d’être en ligne 1 » (0.5), utilisé par le seul plan transversal ;
  - « Graine aléatoire » (0 = graine automatique).
3. **OK**. Variance crée la feuille de résultats « Random 2×2 Table of … », sans graphe.
4. Gardez cette feuille active et choisissez **Analyse › Comparer des groupes › Tests sur une table de contingence** (chapitre 15) : pour un tableau 2×2, le test par défaut est le test exact de Fisher.

### Calculs

```
                        Outcome    No outcome
Exposed / treated          a           b
Control                    c           d

Prospective      a ~ Bin(n₁, p₁)    b = n₁ − a      c ~ Bin(n₂, p₂)    d = n₂ − c
Case-control     a ~ Bin(n₁, p₁)    c = n₁ − a      b ~ Bin(n₂, p₂)    d = n₂ − b
Cross-sectional  N = n₁ + n₂ ;  r₁ ~ Bin(N, π)     (π : probabilité d'être en ligne 1)
                 a ~ Bin(r₁, p₁)    b = r₁ − a      c ~ Bin(N − r₁, p₂)    d = N − r₁ − c
```

Les deux premiers plans tirent leurs deux binomiales dans le même ordre : avec la même graine, ils donnent les deux mêmes comptages, placés différemment. Pour la planification, les vraies mesures d'effet se déduisent des probabilités : dans un plan prospectif, risque relatif RR = p₁ / p₂ (2 avec les valeurs par défaut) et odds ratio OR = [p₁ / (1 − p₁)] / [p₂ / (1 − p₂)] (2,43) ; dans un plan cas-témoins, l'odds ratio d'exposition calculé de la même façon est aussi celui de la maladie, mais le risque relatif n'est pas estimable.

### Lire les résultats

L'onglet **Simulation** affiche « Design » (le libellé du plan choisi) et « Total subjects » (toujours n₁ + n₂). La table de sortie ⊞ « Simulated contingency table » est une table de contingence prête à être analysée.

### Exemple travaillé

Avec les réglages par défaut (plan prospectif, 100 sujets par ligne, probabilités 0,30 et 0,15) et la graine 1, Variance tire :

```
                        Outcome    No outcome
Exposed / treated          30          70
Control                    13          87
```

Le test exact de Fisher bilatéral donne P = 0.0055, et le risque relatif vaut 2,308 (IC à 95 % : 1,281 à 4,158), intervalle qui contient la vraie valeur 2. Avec la même graine, le plan cas-témoins donne 30 exposés parmi 100 cas et 13 parmi 100 témoins (colonnes 30/70 et 13/87), le plan transversal 28/81 et 17/74 (109 sujets dans la première ligne, 91 dans la seconde).

**Puissance.** Analysez le tableau avec **Tests sur une table de contingence** (test de Fisher par défaut), puis lancez **Simulation de Monte-Carlo** sur la feuille de simulation (section suivante) avec 10 000 simulations, graine 1 et le comptage par défaut (« P value » < 0.05). « Proportion meeting the criterion » vaut 0.668 (« 95% CI of the proportion (Wilson score) » : 0.6587 to 0.6772) ; l'énumération exacte des 101 × 101 tableaux possibles donne 0,669. Avec 1 000 simulations seulement, on obtient 0.633 (0.6027 to 0.6623) : cet intervalle manque la vraie valeur, ce qui arrive à un IC à 95 % une fois sur vingt, et rappelle de prendre assez de simulations. Le khi-deux sans correction (« Test » : « Khi-deux ») est plus puissant ici : 0.731 (0.7222 to 0.7396 ; valeur exacte 0,729).

**Taux d'erreur de type I sur de petits effectifs.** Prenez 20 sujets par ligne et deux probabilités égales (hypothèse nulle vraie), et répétez 10 000 fois (graine 1) chacun des trois tests :

```
p₁ = p₂, 20 par ligne          Fisher             Khi-deux           Khi-deux (Yates)
0,30 (effectifs attendus 6)    0,0238 (0,0248)    0,0532 (0,0533)    0,0203 (0,0214)
0,10 (effectifs attendus 2)    0,0122 (0,0118)    0,0390 (0,0387)    0,0046 (0,0041)
```

Entre parenthèses, les valeurs exactes obtenues par énumération : les estimations de Monte Carlo s'en écartent de moins de deux erreurs types. Le test « exact » de Fisher et la correction de Yates sont **conservateurs** : leur risque réel d'erreur de type I est de 0,4 à 2,5 % pour un seuil nominal de 5 %, ce qui se paie en puissance. Le khi-deux sans correction reste ici proche de 5 % ou en dessous, même avec des effectifs attendus de 2, en deçà de la règle habituelle (au moins 5). Ce résultat vaut pour ces plans : simulez le vôtre avant d'en tirer une règle.

### Rédiger les résultats

« La puissance a été estimée par simulation (Variance, Random 2×2 Table et Monte Carlo Simulation, 10 000 tableaux, graine 1) : avec 100 patients par bras et des risques de 30 % et 15 %, le test exact de Fisher bilatéral au seuil de 5 % aurait une puissance de 66,8 % (IC à 95 % : 65,9 à 67,7 %). »

### Pièges fréquents

- **Sens des paramètres selon le plan** : en cas-témoins, « row 1 » et « row 2 » deviennent les colonnes (cas, témoins) et les probabilités sont des probabilités d'exposition.
- **Plan transversal** : seule la somme n₁ + n₂ compte ; la répartition entre lignes dépend de « Étude transversale : probabilité d’être en ligne 1 ».
- **Risque relatif en cas-témoins** : l'analyse le calcule par défaut, mais il n'a pas de sens ; choisissez « Rapport de cotes (odds ratio) » dans « Taille d’effet (2×2) ».
- **Données groupées** : plusieurs patients par centre ou des mesures répétées créent une surdispersion que la simulation ignore ; la puissance réelle serait plus faible.
- **« Exact » ne veut pas dire « de niveau exact »** : le test de Fisher calcule exactement sa valeur P conditionnelle, mais son taux d'erreur de type I réel est inférieur au seuil choisi.
- **Oublier que le Monte Carlo suit l'analyse répétée** : modifier ses options (test unilatéral, autre test…) relance les N simulations ; avec beaucoup de simulations, cela prend du temps.

---

## Simulation de Monte-Carlo

**Simulation de Monte-Carlo** répète N fois la même expérience simulée : à chaque tour, elle tire un nouveau jeu de données avec les paramètres d'une feuille de simulation existante, lui applique une analyse existante avec exactement les mêmes options, et note les résultats demandés. Elle résume leur distribution (moyenne, SD, percentiles) et compte les **hits**, c'est-à-dire les simulations où un résultat remplit une condition (par exemple « P value » < 0.05), avec l'intervalle de confiance de cette fraction. Selon le scénario simulé, la proportion qui remplit le critère estime une puissance (hypothèse alternative vraie), un taux d'erreur de type I (hypothèse nulle vraie) ou, par la dualité entre test et intervalle de confiance, le complément d'un taux de couverture.

### Quand l'utiliser

- Puissance, ou effectif nécessaire, de n'importe quel test pour n'importe quel plan, sans formule : avant l'étude, pour la plus petite taille d'effet jugée importante.
- Taux d'erreur de type I réel d'un test quand ses hypothèses ne sont pas respectées (loi non normale, valeurs aberrantes, petits effectifs).
- Couverture d'un intervalle de confiance.
- Biais et précision d'une estimation (K, EC50, moyenne…) pour un plan donné (exemple de **Données XY aléatoires**).
- Pas pour calculer après l'étude une « puissance observée » à partir de l'effet observé : elle n'apporte rien de plus que la valeur P (chapitre 10 ; Hoenig et Heisey, 2001).

### Hypothèses et vérifications

- **Les conclusions ne valent que pour le scénario simulé** : loi des erreurs, SD, effet, effectifs, plan et analyse. Faites varier les hypothèses incertaines (analyse de sensibilité).
- **Les simulations doivent aboutir** : une simulation dont l'analyse échoue (ajustement qui ne converge pas, groupe sans variance) est écartée, et les résultats ne portent plus que sur les simulations réussies. Vérifiez « Simulations failed » et « Simulations with that result ».
- **L'erreur de Monte Carlo doit être petite devant l'écart qui vous intéresse** : lisez l'IC de la proportion qui remplit le critère et augmentez N si besoin.
- **Contrôle** : commencez par un scénario dont la réponse est connue (hypothèse nulle vraie, hypothèses du test respectées) ; la fraction de P < 0,05 doit être compatible avec 0,05.

### Pas à pas dans Variance

1. Créez la simulation du scénario (**Données XY aléatoires**, **Groupes aléatoires** ou **Table 2×2 aléatoire**).
2. La feuille de simulation étant active, lancez l'analyse à répéter avec ses options définitives (par exemple **Comparaisons de deux groupes**).
3. Revenez à la feuille de résultats de la simulation (ou à son graphe) et choisissez **Analyse › Simuler › Simulation de Monte-Carlo**. Lancée depuis une autre feuille, ou sans analyse des données simulées, elle s'arrête sur un message qui le rappelle.
4. Onglet **Simulations** : « Nombre de simulations » (1000 par défaut, de 1 à 1 000 000) et « Graine aléatoire » (0 = graine automatique, renouvelée par **Relancer la simulation** ; sinon un entier de 1 à 2⁴⁰ ≈ 1,1 × 10¹²).
5. Onglet **Valeurs à collecter** :
  - « Analyse à répéter » : nom de la feuille de résultats de l'analyse à répéter, tel qu'il apparaît dans le navigateur (majuscules indifférentes) ; vide = la première analyse des données simulées dans le projet ;
  - « Résultats à collecter » : libellés de lignes des résultats, séparés par « ; » (majuscules indifférentes) ; vide = toutes les valeurs numériques du premier onglet de résultats (24 au plus).
6. Onglet **Critère** : « Compter une simulation quand le résultat » (titre d'une ligne, « P value » par défaut ; vide = pas de comptage), « est » (<, ≤, > ou ≥) et « à » (0.05).
7. Onglet **Options** : chiffres significatifs et style des valeurs P affichés.
8. **OK**. Chaque simulation refait toute l'analyse : commencez avec 1 000 simulations, surtout pour une régression non linéaire. Aucun graphe n'est créé ; pour voir la distribution d'un résultat, utilisez **Tracer ces résultats** ou **Analyser ces résultats** (par exemple **Distribution de fréquences**) sur l'onglet ⊞ « Tabulated values ».

La simulation de Monte Carlo est recalculée quand ses paramètres, ceux de la simulation ou ceux de l'analyse répétée changent.

### Calculs

```
s = « Graine aléatoire » (ou la graine automatique si 0), réduite modulo 2⁴⁰
pour k = 1, 2, …, N :
    données(k)   = la simulation, avec ses paramètres et la graine s + k
    résultats(k) = l'analyse répétée, avec ses options, appliquée à données(k)
    en cas d'erreur : simulation comptée dans « Simulations failed »
    sinon : chaque résultat tabulé est noté ; si la ligne « Compter une simulation quand le résultat » existe
            avec une valeur numérique, M = M + 1, et H = H + 1 si la condition est vraie

Proportion meeting criterion  p̂ = H / M
IC à 95 % (Wilson)            centre       = (p̂ + z²/(2M)) / (1 + z²/M)
                              demi-largeur = z / (1 + z²/M) × √[ p̂(1 − p̂)/M + z²/(4M²) ]
                              z = 1,95996 ; bornes ramenées dans [0 ; 1]
Summary (m valeurs)           moyenne, SD (dénominateur m − 1), percentiles 2,5, 50 et 97,5, N = m
percentile p                  h = (m + 1)·p ; x(⌊h⌋) + (h − ⌊h⌋)·[x(⌊h⌋ + 1) − x(⌊h⌋)]
                              (x(1) ≤ … ≤ x(m) ; minimum si h ≤ 1, maximum si h ≥ m)
```

La graine propre de la feuille de simulation est ignorée : la simulation de Monte Carlo impose s + k. « First random seed » affiche s + 1 ; sans échec, la ligne r de « Tabulated values » vient donc de la graine s + r, et entrer cette graine dans la feuille de simulation reproduit ce jeu de données (pratique pour examiner un résultat atypique). Deux conséquences :

- **des graines voisines donnent presque la même étude** : les graines s et s + 1 partagent N − 1 jeux de données (graine 1 : 809 simulations sur 1 000 remplissent le critère dans l'exemple 1 ; graine 2 : 810). Pour des répétitions indépendantes, choisissez des graines distantes de plus de N ;
- **deux scénarios lancés avec la même graine** utilisent les mêmes nombres aléatoires, ce qui rend leur comparaison plus précise, sans les rendre indépendants.

L'intervalle est celui du score de Wilson (1927), recommandé par Brown, Cai et DasGupta (2001) ; il est toujours à 95 %. L'erreur type de Monte Carlo d'une proportion vaut √(p(1 − p)/N), d'où les demi-largeurs à 95 % (≈ 1,96 erreur type) :

```
              N = 1 000    N = 10 000    N = 100 000
p = 0,05      ± 0,0135     ± 0,0043      ± 0,0014
p = 0,80      ± 0,0248     ± 0,0078      ± 0,0025
p = 0,95      ± 0,0135     ± 0,0043      ± 0,0014
```

Pour une demi-largeur h, il faut N ≈ 1,96² × p(1 − p) / h² simulations : 6 146 pour une puissance d'environ 80 % à ± 1 point, 7 299 pour un risque d'environ 5 % à ± 0,5 point. Pour une moyenne tabulée, l'erreur de Monte Carlo vaut SD / √m. Les percentiles 2,5 et 97,5 reposent sur les 25 valeurs les plus extrêmes sur 1 000 : ils demandent davantage de simulations.

### Lire les résultats

- Onglet **Summary** : une ligne par résultat tabulé, titrée comme la ligne d'origine (suivie du titre de colonne entre parenthèses quand cette ligne a plusieurs colonnes numériques) ; colonnes « Mean », « SD », « 2.5th percentile », « Median », « 97.5th percentile » et « N » (nombre de simulations où la valeur était numérique) ; « no value » si elle ne l'a jamais été.
- Onglet **Critère** : « Criterion » (par exemple « P value < 0.05 »), « Simulations with that result » (M), « Simulations meeting the criterion » (H), « Proportion meeting the criterion » et « 95% CI of the proportion (Wilson score) ». Si la ligne n'a jamais été trouvée : « Simulations with that result » vaut 0, avec une ligne « Note ».
- Onglet **Simulations** : « Simulation repeated », « Analysis repeated », « Simulations requested », « Simulations completed », « Simulations failed », « First random seed » et, s'il y a eu un échec, « First failure » (son message).
- Table ⊞ **Tabulated values** : un jeu de données par résultat tabulé, une ligne par simulation réussie.

Seules les cellules numériques (nombres, valeurs P, entiers) sont tabulées : les lignes de texte (« P value tails », « Difference significant at α = 0.05 ») et les intervalles (« 95% CI ») sont ignorés. Un titre présent dans plusieurs onglets est tabulé une fois par onglet, le nom anglais de l'onglet entre crochets : pour un test t, « Résultats à collecter » = « P value » donne « P value [Results] », celle du test, et « P value [Residuals] », celle du test de normalité des résidus de D'Agostino-Pearson. Le hit utilise toujours la première ligne portant ce titre, ici la valeur P du test t.

### Exemple travaillé

**1. Puissance d'un test t.** Reprenons le scénario du chapitre 10 : deux groupes, différence de 5 pour une SD de 10 (d = 0,5), test bilatéral à α = 0,05, 64 sujets par groupe.

1. **Groupes aléatoires** : « Nombre de jeux de données » 2, « Valeurs par jeu de données » 64, « Moyennes » « 10, 15 », « Gaussienne (ET absolu) », SD 10, graine 1.
2. **Comparaisons de deux groupes** sur ces données, options par défaut (non apparié, SD égales, bilatéral).
3. **Simulation de Monte-Carlo** : 1000 simulations, graine 1, autres options par défaut.

```
Summary                       Mean      SD       2.5th percentile   Median     97.5th percentile   N
P value                       0.04375   0.1097   2.421e-6           0.005085   0.3936              1000
Mean of column A (Group A)    10.01     1.214    7.762              9.988      12.38               1000
Mean of column B (Group B)    15.05     1.262    12.66              15.04      17.5                1000

Criterion
Criterion                                P value < 0.05
Simulations with that result             1000
Simulations meeting the criterion        809
Proportion meeting the criterion         0.809
95% CI of the proportion (Wilson score)  0.7835 to 0.8322
```

La puissance estimée est de 80,9 % (IC à 95 % : 78,3 à 83,2 %). Vérification de l'intervalle : z² = 3,8415, centre = (0,809 + 0,00192) / 1,00384 = 0,8078, demi-largeur = 1,9525 × √(0,809 × 0,191 / 1000 + 0,00000096) = 1,9525 × 0,01247 = 0,0243, soit 0,7835 à 0,8322. Le calcul exact par la loi t non centrale (126 ddl, paramètre de non-centralité 0,5 × √32 = 2,828, valeur critique 1,979) donne 0,8015, dans l'intervalle. Avec 10 000 simulations (même graine, donc mêmes 1 000 premiers jeux), on obtient 0.7944 (0.7864 to 0.8022) ; avec 20 sujets par groupe, 0.355 (0.3259 to 0.3852) pour une valeur exacte de 0,338. Pour choisir l'effectif, recommencez avec plusieurs n et retenez le plus petit qui atteint la puissance visée, en augmentant N près de la cible.

**2. Taux d'erreur de type I quand la normalité n'est pas respectée.** Remplacez l'erreur par « Double gaussienne (5 % des points avec un ET 10 fois plus grand) » (SD 10), prenez « Moyennes » « 10, 10 » (hypothèse nulle vraie) et 10 ou 64 valeurs par groupe ; comparez le test t et le test de Mann-Whitney (« Distribution des données » : « Non gaussienne : test non paramétrique »), avec 10 000 simulations et la graine 1. La dernière colonne reprend « Moyennes » « 10, 15 » :

```
                                   H0 vraie (10 et 10)       H1 (10 et 15)
Erreur            Test             n = 10      n = 64        n = 64
Gaussian          t                0,0488      0,0528        0,7944
                  Mann-Whitney     0,0425      0,0511        0,7783
Double Gaussian   t                0,0304      0,0379        0,2842
                  Mann-Whitney     0,0424      0,0490        0,7071
```

L'erreur de Monte Carlo est d'environ ± 0,004 près de 0,05 et ± 0,009 pour les puissances. Avec des erreurs normales, les deux tests respectent leur niveau (le Mann-Whitney exact est un peu en dessous de 5 % pour n = 10, sa loi étant discrète). Avec la contamination, le test t ne rejette pas trop souvent : il devient conservateur (3,0 à 3,8 %). Mais sa puissance s'effondre (28 % au lieu de 79 %), car les valeurs aberrantes multiplient la SD par 2,44, alors que le Mann-Whitney garde son niveau et l'essentiel de sa puissance (71 %). Avec des erreurs de Cauchy (« Lorentzienne (Cauchy) »), le contraste est extrême : sous H0, le test t rejette dans 1,9 à 2,1 % des simulations ; sous H1 (moyennes 10 et 15, échelle 5, n = 64), sa puissance est de 7,7 % contre 82,1 % pour le Mann-Whitney. Un test peut donc garder un risque de type I acceptable et rester un mauvais choix : c'est sa puissance dans des scénarios réalistes qui tranche. D'autres écarts, comme des variances inégales avec des effectifs inégaux ou des observations non indépendantes, font au contraire dépasser 5 % ; **Groupes aléatoires** ne permet pas de les simuler (effectif et σ communs à tous les groupes, valeurs indépendantes).

**3. Couverture d'un intervalle de confiance.** L'IC à 95 % d'une moyenne exclut une valeur μ₀ exactement quand le test t sur un échantillon de μ₀ (bilatéral) donne P < 0,05. La proportion de simulations qui remplissent le critère, pour le test de la vraie moyenne est donc le taux de non-couverture.

1. **Groupes aléatoires** : 1 jeu de 10 valeurs, « Moyennes » « 10 », « Gaussienne (ET absolu) », SD 2, graine 1.
2. **Tests sur un échantillon** (onglet **Options**) : « Test » « Test t sur un échantillon », « Valeur hypothétique » 10, niveau de confiance de 95 %.
3. **Simulation de Monte-Carlo** : 10 000 simulations, graine 1, critère « P value » < 0.05.

On obtient 492 simulations sur 10 000 qui remplissent le critère : « Proportion meeting the criterion » 0.0492 (0.04513 to 0.05361), soit une couverture de 95,1 % (94,6 à 95,5 %), comme attendu pour des données normales. Avec des comptages (« Moyennes » « 1 », « Erreur aléatoire » « Poisson », « Valeur hypothétique » 1), « Simulations with that result » vaut 9 998 : deux échantillons dont toutes les valeurs étaient égales n'ont pas de valeur P. La fraction vaut 0.05951 (0.05504 to 0.06432) : la couverture tombe à 94,0 % (93,6 à 94,5 %), un déficit faible mais net pour ces données très asymétriques avec n = 10. Avec 1 000 simulations, le cas normal donne 0.052 (0.03987 to 0.06756), une couverture comprise entre 93,2 et 96,0 % : un tel déficit d'un point serait passé inaperçu.

### Rédiger les résultats

« La puissance a été estimée par simulation de Monte Carlo (Variance, 10 000 simulations, graine 1) : pour deux groupes de 64 sujets issus de populations normales, une différence de 5 unités et un écart-type de 10 (d = 0,5), le test t bilatéral non apparié au seuil de 5 % aurait une puissance de 79,4 % (IC à 95 % : 78,6 à 80,2 %). » Décrivez entièrement le scénario (loi, paramètres, effectifs, analyse et options), le nombre de simulations, la graine et l'IC de Monte Carlo.

### Pièges fréquents

- **« Puissance observée »** : la calculer après l'étude avec l'effet observé n'apporte rien ; la puissance se calcule avant, pour un effet jugé important.
- **Trop peu de simulations** : 1 000 simulations donnent ± 2,5 points autour de 80 % ; rapportez toujours l'IC de la fraction.
- **Graines voisines** : les graines 1 et 2 partagent 999 jeux de données sur 1 000 ; ce ne sont pas deux répétitions indépendantes.
- **Deux colonnes « P value »** : en tabulant « P value » pour un test t, la seconde colonne est la valeur P du test de normalité des résidus ; laissez « Résultats à collecter » vide ou choisissez des lignes au titre unique.
- **« Analyse à répéter » vide** alors que plusieurs analyses portent sur les données simulées : c'est la première créée qui est répétée ; vérifiez « Analysis repeated ».
- **Simulations écartées** : échecs (« Simulations failed ») et résultats manquants (« Simulations with that result » < N) rendent les résultats conditionnels aux simulations réussies.
- **Ligne du critère introuvable** : avec la régression non linéaire, la ligne « P value » par défaut n'existe pas ; « Simulations with that result » vaut 0 et une « Note » le signale. Videz le champ ou choisissez une ligne existante.
- **Intervalles non tabulables** : pour une couverture, passez par la dualité avec un test, comme dans l'exemple 3.
- **Sens de la condition** : « < » exclut l'égalité, et le critère porte sur la valeur P affichée (unilatérale si l'analyse l'est).

---

## Références

Ouvrages :

- Cohen J. *Statistical Power Analysis for the Behavioral Sciences*, 2e éd. Lawrence Erlbaum Associates, 1988.
- Devroye L. *Non-Uniform Random Variate Generation*. Springer, 1986.
- Knuth DE. *The Art of Computer Programming*, vol. 2 : *Seminumerical Algorithms*, 3e éd. Addison-Wesley, 1997.

Articles :

- Blackman D, Vigna S. Scrambled linear pseudorandom number generators. *ACM Transactions on Mathematical Software* 2021;47(4):36.
- Box GEP, Muller ME. A note on the generation of random normal deviates. *The Annals of Mathematical Statistics* 1958;29:610-611.
- Brown LD, Cai TT, DasGupta A. Interval estimation for a binomial proportion. *Statistical Science* 2001;16:101-133.
- Hoenig JM, Heisey DM. The abuse of power: the pervasive fallacy of power calculations for data analysis. *The American Statistician* 2001;55:19-24.
- Hörmann W. The transformed rejection method for generating Poisson random variables. *Insurance: Mathematics and Economics* 1993;12:39-45.
- Hyndman RJ, Fan Y. Sample quantiles in statistical packages. *The American Statistician* 1996;50:361-365.
- Marsaglia G, Bray TA. A convenient method for generating normal variables. *SIAM Review* 1964;6:260-264.
- Marsaglia G, Tsang WW. A simple method for generating gamma variables. *ACM Transactions on Mathematical Software* 2000;26:363-372.
- Morris TP, White IR, Crowther MJ. Using simulation studies to evaluate statistical methods. *Statistics in Medicine* 2019;38:2074-2102.
- Steele GL, Lea D, Flood CH. Fast splittable pseudorandom number generators. *ACM SIGPLAN Notices* 2014;49(10):453-472.
- Tukey JW. A survey of sampling from contaminated distributions. In : Olkin I et al. (éd.), *Contributions to Probability and Statistics*. Stanford University Press, 1960:448-485.
- Wilson EB. Probable inference, the law of succession, and statistical inference. *Journal of the American Statistical Association* 1927;22:209-212.
