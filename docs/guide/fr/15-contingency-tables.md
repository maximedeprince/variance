# Tables de contingence

Une table de contingence croise deux variables qualitatives : chaque cellule contient un
**nombre** de sujets (ou d'événements). Dans Variance, les lignes sont les groupes
(traitements, expositions, résultats d'un test diagnostique) et les colonnes les issues
(malade ou non, guéri ou non, maladie présente ou absente). Ce chapitre présente l'analyse
**Analyse › Comparer des groupes › Tests sur une table de contingence** : test du khi-deux
(avec ou sans correction de Yates), test exact de Fisher, test du khi-deux de tendance, et
mesures d'effet des tables 2×2 (risque relatif, différence de risques, nombre de sujets à
traiter, odds ratio, sensibilité, spécificité et valeurs prédictives) avec leurs intervalles
de confiance. Les exemples utilisent les données d'exemple de la fenêtre Démarrer ; les
valeurs indiquées ont été recalculées avec le code de Variance.

## Tests sur une table de contingence

Cette analyse teste l'association entre les lignes et les colonnes d'une table **Contingence**
(la proportion d'événements diffère-t-elle entre les groupes ?) et, pour une table 2×2, mesure
la taille de cette association. Elle propose le test exact de Fisher (tables 2×2 et tables r × c
quelconques), le test du khi-deux de Pearson (toute taille de table), sa variante avec correction
de continuité de Yates (2×2) et le test du khi-deux de tendance de Cochran-Armitage (groupes
ordonnés).

### Quand l'utiliser

- Les données sont des **effectifs** de sujets indépendants classés selon deux critères
  qualitatifs, chaque sujet comptant dans une seule cellule. Exemples : traitement ou placebo
  × malade ou non ; exposition × cas ou témoin ; résultat du test × maladie.
- **Table 2×2** : le test exact de Fisher est le choix par défaut de Variance ; il reste
  valable avec de petits effectifs. Le khi-deux est une approximation qui convient quand les
  effectifs attendus sont assez grands.
- **Table plus grande** (r × c) : test du khi-deux par défaut quand les effectifs attendus sont
  assez grands, ou test exact de Fisher (extension de Freeman-Halton) quand des effectifs
  attendus sont faibles. Si le nombre de tables dépasse la limite d'énumération exacte, Variance
  passe automatiquement à une simulation de Monte-Carlo à graine fixe (algorithme de Patefield)
  et l'annonce clairement.
- **Groupes ordonnés** (doses croissantes, classes d'âge) et issue binaire : le test de
  tendance, plus puissant que le khi-deux global quand la proportion évolue régulièrement.
- Ne convient pas aux **proportions appariées** (même sujet avant et après, paires
  appariées) : utilisez le test de McNemar (section « Test de McNemar (proportions appariées) »
  plus bas). Ne convient pas non plus à des pourcentages, des moyennes ou des mesures
  continues.

### Hypothèses et vérifications

1. **Indépendance** : chaque sujet n'apparaît qu'une fois ; les sujets sont indépendants (pas
   de mesures répétées, pas de grappes : patients d'un même service, yeux d'un même patient).
2. **Effectifs**, pas pourcentages : Variance refuse les valeurs négatives ou non entières
   (« contingency tables must contain counts (non-negative integers) »).
3. **Khi-deux** : les effectifs **attendus** (pas les observés) doivent être assez grands ; la
   règle habituelle (Cochran) demande des effectifs attendus d'au moins 5 (ou au moins 1 et
   pas plus de 20 % des cellules sous 5 pour les grandes tables). Variance affiche
   l'onglet « Expected counts » et l'avertissement « Some expected counts are below 5: the
   chi-square approximation may be inaccurate. » quand un effectif attendu est inférieur à 5.
4. **Test exact de Fisher** : il conditionne sur les totaux de lignes et de colonnes ; il est
   exact sous cette condition, et un peu conservateur quand un seul total est fixé par le plan.
5. **Plan d'échantillonnage** : le risque relatif et la différence de risques supposent que
   les proportions de chaque ligne estiment des risques (étude de cohorte ou essai) ; dans une
   étude cas-témoins (effectifs de malades fixés par le chercheur), seul l'odds ratio est
   interprétable. Les valeurs prédictives dépendent de la prévalence de la maladie dans
   l'échantillon.

### Pas à pas dans Variance

1. Créez une table **Contingence** (fenêtre « Démarrer », type « Contingence »).
   Pour suivre l'exemple : « Exemple » puis « Traitement et
   issue (2×2) ».
2. Saisissez les effectifs : une ligne par groupe (libellé de ligne = nom du groupe), une colonne
   par issue (titre du jeu de données = nom de l'issue). Pour les mesures d'effet d'une table
   2×2, l'orientation compte :
   - risques et odds ratio : **ligne 1 = groupe exposé ou traité**, ligne 2 = groupe de
     référence ; **colonne 1 = événement** (malade, décès…), colonne 2 = absence d'événement ;
   - sensibilité et spécificité : **ligne 1 = test positif**, ligne 2 = test négatif ;
     **colonne 1 = maladie présente**, colonne 2 = maladie absente.
   Une ligne qui contient une cellule vide est ignorée.
3. **Analyse › Comparer des groupes › Tests sur une table de contingence**.
4. Onglet « Calculs principaux » :
   - « Test » : « Test exact de Fisher pour 2×2, khi-deux sinon » (par défaut), « Test
     exact de Fisher », « Khi-deux avec correction de continuité de Yates », « Khi-deux » ou
     « Test du khi-deux de tendance » ;
   - « Valeur P » : « Bilatéral » (par défaut), « Unilatéral » ou « Unilatéral (autre
     sens) » ; cette option ne concerne que le test exact de Fisher sur les tables 2×2 (le
     test de Fisher r × c est toujours bilatéral) ;
   - « Taille d’effet (2×2) » : « Risque relatif, différence entre proportions, NNT » (par
     défaut), « Rapport de cotes (odds ratio) » ou « Mesures diagnostiques (sensibilité, spécificité, valeurs prédictives) ».
5. Onglet « Options » : « Méthode pour les proportions » (« Score de Wilson (recommandé) »,
   « Clopper-Pearson (exact) » ou « Wald »), « Niveau de confiance (%) », « Seuil de
   signification (alpha) », chiffres significatifs et style des P.
6. Onglet « Jeux de données » : les colonnes (issues) analysées. **OK**.

Règles appliquées : avec le choix par défaut, une table 2×2 reçoit le test de Fisher et une
table plus grande le khi-deux sans correction ; choisir « Test exact de Fisher » lance le test
exact de Fisher quelle que soit la taille de la table (énumération exacte de Freeman-Halton
jusqu'à 250 000 nœuds de recherche, puis simulation de Monte-Carlo de Patefield sur 20 000
tables à graine fixe) ; la correction de Yates n'est appliquée qu'aux tables 2×2 (sur une table
plus grande, le titre « Chi-square with Yates' correction » est affiché mais le khi-deux n'est
pas corrigé) ; le test de tendance exige au moins trois lignes et exactement deux colonnes.

### Calculs

Notations : O_ij effectif observé, R_i total de la ligne i, C_j total de la colonne j,
N total général ; pour une table 2×2 :

```
              événement   pas d'événement   total
ligne 1           a              b            a + b
ligne 2           c              d            c + d
total           a + c          b + d            N
```

**Khi-deux de Pearson** (table r × c) :

```
E_ij = R_i · C_j / N                         effectif attendu sous l'indépendance
χ²   = Σ_i Σ_j (O_ij − E_ij)² / E_ij         ddl = (r − 1)(c − 1)
P    = Prob( χ²(ddl) ≥ χ² )
```

Une ligne ou une colonne de total nul n'apporte aucune information : ses effectifs attendus sont
nuls, elle est laissée hors de la somme, et r et c ne comptent que les lignes et colonnes de
total non nul. S'il en reste moins de deux, le test n'est pas calculable.

**Correction de continuité de Yates** (table 2×2 seulement) :

```
χ²_Yates = Σ [ max(0 ; |O_ij − E_ij| − 0,5) ]² / E_ij        ddl = 1
```

Le P du khi-deux (avec ou sans correction) est toujours celui de la queue supérieure de la loi
du χ², qui ne tient pas compte du sens de la différence : l'option « Valeur P » ne le modifie
pas.

**Test exact de Fisher** (table 2×2). Les totaux de lignes et de colonnes étant fixés, le
nombre X d'événements dans la ligne 1 suit une loi hypergéométrique :

```
Prob(X = k) = C(a + c, k) · C(b + d, a + b − k) / C(N, a + b)
              pour max(0 ; (a + c) − (c + d)) ≤ k ≤ min(a + b ; a + c)
bilatéral        P = Σ Prob(X = k) sur les k tels que Prob(X = k) ≤ Prob(X = a) × (1 + 10⁻⁷)
« Unilatéral »   P = Prob(X ≥ a)    (plus d'événements que prévu dans la ligne 1 : OR > 1)
« Unilatéral (autre sens) »   P = Prob(X ≤ a)    (moins d'événements : OR < 1)
```

C(n, k) désigne le nombre de combinaisons. Le P bilatéral est donc la somme des probabilités de
toutes les tables aussi probables ou moins probables que la table observée (méthode des
« petites probabilités », la tolérance relative de 10⁻⁷ évitant d'exclure une table d'égale
probabilité par une erreur d'arrondi) ; ce n'est pas le double du P unilatéral, et certains
logiciels qui doublent le P unilatéral donnent un résultat différent.

**Test exact de Fisher (table r × c, Freeman-Halton).** Les lignes et colonnes de total nul
sont retirées d'abord (s'il reste moins de deux lignes ou deux colonnes, P = 1). Sous
l'indépendance à marges fixées R_i et C_j, la probabilité d'une table O vaut :

```
Prob(O) = ( ∏_i R_i! · ∏_j C_j! ) / ( N! · ∏_i ∏_j O_ij! )
P       = Σ Prob(T) sur toutes les tables T de mêmes marges telles que Prob(T) ≤ Prob(O) × (1 + 10⁻⁷)
```

Variance énumère toutes les tables possibles avec élagage exact par ligne jusqu'à un budget de
250 000 nœuds de recherche (ce qui reproduit `fisher.test()` de R). Lorsque la table dépasse ce
budget, Variance estime P sur 20 000 tables tirées au sort à marges fixées par l'algorithme de
Patefield (1981) avec une graine fixe (`20260400`), en renvoyant `P = (1 + hits) / (B + 1)`
accompagné du nombre de simulations, de la graine et d'un avertissement. Par exemple, sur la
table 2×3 `[[1, 5, 3], [7, 4, 2]]` (plusieurs effectifs attendus sous 5), l'énumération exacte
donne **P = 0,1582**.

**Test du khi-deux de tendance (Cochran-Armitage).** Les lignes reçoivent les scores
s_i = 1, 2, …, r dans l'ordre de la table ; x_i est l'effectif de la colonne 1 (événements)
de la ligne i et n_i le total de la ligne :

```
p̄  = Σ x_i / N
T   = Σ s_i · (x_i − n_i · p̄)
Var = p̄ · (1 − p̄) · [ Σ n_i · s_i² − (Σ n_i · s_i)² / N ]
χ²_tendance = T² / Var          ddl = 1          P = Prob( χ²(1) ≥ χ²_tendance )
```

(sans correction de continuité ; le P est bilatéral quant au sens de la tendance). Quand
Var = 0 (aucun événement, uniquement des événements, ou tous les sujets dans une seule
ligne), le test n'est pas défini et Variance ne le calcule pas ; de même pour une table vide.

**Mesures d'effet d'une table 2×2.** z est le quantile 1 − (1 − C)/2 de la loi normale
(1,96 pour C = 95 %). Avec p1 = a/(a + b) et p2 = c/(c + d), risques dans les lignes 1 et 2 :

```
Risque relatif         RR = p1 / p2
  IC (méthode log de Katz) : SE(ln RR) = √( 1/a − 1/(a + b) + 1/c − 1/(c + d) )
                             exp( ln RR ± z · SE(ln RR) )
Inverse du RR          1/RR, IC = (1/borne supérieure ; 1/borne inférieure)
Différence de risques  D = p1 − p2   (« Attributable risk (difference) »)
  IC (score hybride de Newcombe, à partir des intervalles de Wilson [l1 ; u1] de p1
      et [l2 ; u2] de p2) :
      borne inférieure = D − √( (p1 − l1)² + (u2 − p2)² )
      borne supérieure = D + √( (u1 − p1)² + (p2 − l2)² )
Nombre de sujets à traiter (ou à nuire)   NNT = 1 / |D|   (sans IC)
Odds ratio             OR = (a · d) / (b · c)
  IC (méthode logit de Woolf) : SE(ln OR) = √( 1/a + 1/b + 1/c + 1/d )
                                exp( ln OR ± z · SE(ln OR) )
  si une cellule vaut 0 : 0,5 est ajouté aux quatre cellules pour l'IC (Haldane-Anscombe)
```

L'intervalle de la différence de risques utilise toujours les intervalles de Wilson, quel que
soit le choix « Méthode pour les proportions ». Si a ou c vaut 0, l'IC du risque relatif n'est pas
calculable (aucune correction n'est appliquée au RR). Avec une cellule nulle, Variance affiche
l'odds ratio brut a·d/(b·c) (0, ou une case vide s'il est infini) avec l'IC calculé sur les
cellules corrigées : les deux ne sont alors pas cohérents.

**Mesures diagnostiques** (ligne 1 = test positif, colonne 1 = maladie présente) :

```
Sensibilité                  a / (a + c)
Spécificité                  d / (b + d)
Valeur prédictive positive   a / (a + b)
Valeur prédictive négative   d / (c + d)
Rapport de vraisemblance     sensibilité / (1 − spécificité)       (rapport positif, sans IC)
```

**Intervalle de confiance d'une proportion** p = x/n (« Méthode pour les proportions ») :

```
Wilson (« Score de Wilson ») : centre = (p + z²/(2n)) / (1 + z²/n)
                            demi-largeur = z / (1 + z²/n) · √( p(1 − p)/n + z²/(4n²) )
                            (score de Wilson sans correction de continuité, borné à [0 ; 1])
Clopper-Pearson (exact)   : borne inférieure = quantile α/2 de la loi Bêta(x ; n − x + 1)   (0 si x = 0)
                            borne supérieure = quantile 1 − α/2 de la loi Bêta(x + 1 ; n − x)   (1 si x = n)
                            avec α = 1 − C
Wald                      : p ± z · √( p(1 − p)/n ), borné à [0 ; 1]
```

L'intervalle de Wilson est recommandé (Brown, Cai et DasGupta, 2001) ; celui de
Clopper-Pearson garantit au moins le niveau annoncé mais il est plus large ; celui de Wald est
déconseillé pour les petits effectifs et les proportions proches de 0 ou de 1.

### Lire les résultats

Onglet « Contingency results » :

- « Input table » ;
- test de Fisher : « P value », « Significance code », « Sides of the test » (« Two-sided » ou
  « One-sided »), « Calculation » (« Exact » ou « Monte Carlo » pour les tables plus grandes
  que 2×2 ; plus « Simulated tables » et « Random seed » en cas de Monte-Carlo) et
  « Significant at α = … » ;
- khi-deux : « Chi-square », « df », « P value », « Significance code » et « Statistically
  significant (P < α)? » ;
- tendance : « Chi-square », « df » (1), « P value », « Significance code » et « Is there a
  significant trend (P < α)? ».

Le P répond à la question : si les proportions étaient les mêmes dans toutes les lignes (pas
d'association), quelle serait la probabilité d'observer une association au moins aussi forte ?
Un P élevé ne prouve pas l'absence d'association : regardez l'IC de la mesure d'effet.

Onglet « Effect size » (tables 2×2), colonnes « Value » et « 95% CI » :

- « Relative risk » et « 1 / relative risk » : RR < 1 signifie un risque plus faible
  dans la ligne 1 ; un IC qui contient 1 est compatible avec l'absence d'effet ;
- « Attributable risk (difference) » : p1 − p2, en proportion (−0,17 = 17 points de moins dans
  la ligne 1) ;
- « Number needed to treat (or harm) » : nombre de sujets à traiter (ligne 1 plutôt que
  ligne 2) pour éviter, ou provoquer, un événement de plus ; c'est un nombre « à traiter »
  quand l'événement évité est indésirable, « à nuire » dans le cas contraire ;
- « Odds ratio » (et « 1 / odds ratio » avec l'option « Rapport de cotes (odds ratio) ») ;
- « Sensitivity », « Specificity », « Positive predictive value », « Negative predictive
  value », « Likelihood ratio ».

Onglet « Expected counts » (khi-deux) : effectifs attendus sous l'indépendance. Table de sortie
« Row percentages » : pour chaque ligne, le pourcentage de son total dans chaque colonne ; elle
se représente directement (bouton **Tracer ces résultats**).

Le dernier onglet, « Résumé des résultats », énonce le test en phrases (« Are the rows and the columns associated? », ou la question de la tendance pour le test de tendance) avec la valeur P, la probabilité d'une association aussi forte si lignes et colonnes étaient indépendantes, la conclusion et, pour une table 2 × 2, les mesures de l'effet avec leurs intervalles de confiance.

### Exemple travaillé

Données d'exemple « Traitement et issue (2×2) » :

```
             Disease   No disease   Total
Treated         15          85        100
Placebo         32          68        100
Total           47         153        200
```

Risques : p1 = 15/100 = 0,15 (traités), p2 = 32/100 = 0,32 (placebo).

**Test exact de Fisher** (choix par défaut). Avec les totaux fixés (100 et 47),
Prob(X = 15) = C(47, 15)·C(153, 85)/C(200, 100) = 0,002384. La somme des probabilités des
tables aussi probables ou moins probables donne le P bilatéral : **P = 0,0072**. Avec
« Unilatéral (autre sens) » (moins d'événements chez les traités), P = Prob(X ≤ 15) =
0,0036 ; avec « Unilatéral », P = Prob(X ≥ 15) = 0,9988.

**Khi-deux** : les effectifs attendus sont 23,5 et 76,5 dans chaque ligne.

```
χ² = 2 × [ (15 − 23,5)²/23,5 + (85 − 76,5)²/76,5 ] = 2 × (3,0745 + 0,9444) = 8,038
ddl = 1      P = 0,0046
Yates : χ² = 2 × [ 8,0²/23,5 + 8,0²/76,5 ] = 2 × (2,7234 + 0,8366) = 7,120      P = 0,0076
```

**Mesures d'effet** (choix par défaut) :

```
RR = 0,15 / 0,32 = 0,4688
SE(ln RR) = √(1/15 − 1/100 + 1/32 − 1/100) = 0,27914
IC 95 % = exp(ln 0,4688 ± 1,96 × 0,27914) = exp(−1,3048 ; −0,2106) = [0,271 ; 0,810]
D = 0,15 − 0,32 = −0,17
Wilson : 15/100 → [0,0931 ; 0,2328]     32/100 → [0,2367 ; 0,4166]
borne inférieure = −0,17 − √( (0,15 − 0,0931)² + (0,4166 − 0,32)² ) = −0,2822
borne supérieure = −0,17 + √( (0,2328 − 0,15)² + (0,32 − 0,2367)² ) = −0,0525
NNT = 1 / 0,17 = 5,88
OR = (15 × 68) / (85 × 32) = 0,375
SE(ln OR) = √(1/15 + 1/85 + 1/32 + 1/68) = 0,35269
IC 95 % = exp(−0,9808 ± 1,96 × 0,35269) = [0,188 ; 0,749]
```

Variance affiche dans l'onglet « Effect size » :

```
                                   Value     95% CI
Relative risk                      0.4688    0.2712 to 0.8101
1 / relative risk        2.133     1.234 to 3.687
Attributable risk (difference)     -0.17     -0.2822 to -0.05252
Number needed to treat (or harm)   5.882
Odds ratio                         0.375     0.1879 to 0.7486
```

Il faut traiter environ 6 patients pour éviter un cas de maladie.

**Mesures diagnostiques.** Pour une table où les lignes sont « Test positive » et « Test
negative » et les colonnes « Disease » et « No disease », avec les effectifs 45, 15 (ligne 1)
et 5, 135 (ligne 2), l'option « Mesures diagnostiques (sensibilité, spécificité, valeurs prédictives) » donne (IC de
Wilson) : sensibilité 45/50 = 0,90 (0,786 à 0,957), spécificité 135/150 = 0,90 (0,842 à
0,938), valeur prédictive positive 45/60 = 0,75 (0,628 à 0,842), valeur prédictive négative
135/140 = 0,964 (0,919 à 0,985), rapport de vraisemblance 0,90/0,10 = 9.

**Test de tendance.** Pour trois groupes ordonnés « Low », « Medium », « High » avec
respectivement 10, 18 et 27 événements sur 100 sujets (colonnes « Event » et « No event ») :

```
p̄ = 55/300 = 0,18333
T = 1 × (10 − 18,333) + 2 × (18 − 18,333) + 3 × (27 − 18,333) = 17,0
Var = 0,18333 × 0,81667 × (1 400 − 600²/300) = 0,149722 × 200 = 29,944
χ²_tendance = 17,0² / 29,944 = 9,651        ddl = 1        P = 0,0019
```

Le khi-deux global de la même table vaut 9,662 avec 2 ddl (P = 0,0080) : presque toute
l'association est expliquée par la tendance linéaire, que le test de tendance détecte avec un
seul degré de liberté.

### Rédiger les résultats

- « La maladie est survenue chez 15 % des patients traités contre 32 % sous placebo (test
  exact de Fisher bilatéral, P = 0,007) ; risque relatif 0,47 (IC 95 % 0,27 à 0,81),
  différence de risques −17 points (IC 95 % −28 à −5), soit environ 6 patients à traiter pour
  éviter un cas. »
- « La proportion d'événements augmentait avec la dose (khi-deux de tendance de
  Cochran-Armitage, χ² = 9,65, ddl = 1, P = 0,002). »
- Diagnostic : « sensibilité 90 % (IC 95 % de Wilson 79 à 96 %), spécificité 90 % (84 à
  94 %). »

Précisez toujours le test (Fisher, khi-deux avec ou sans correction), le caractère uni- ou
bilatéral, et la méthode des intervalles de confiance.

### Pièges fréquents

- **Saisir des pourcentages** ou des moyennes au lieu d'effectifs.
- **Compter plusieurs fois le même sujet** (plusieurs lésions, plusieurs visites) : les
  observations ne sont plus indépendantes.
- **Utiliser le khi-deux avec de petits effectifs attendus** : préférez le test exact (2×2)
  ou regroupez des catégories de manière justifiée.
- **Choisir le test d'après le P obtenu** (Fisher, Yates ou khi-deux simple donnent des P
  différents) : décidez avant l'analyse. La correction de Yates est conservatrice.
- **Inverser lignes et colonnes** : le risque relatif, la différence de risques, la
  sensibilité et les valeurs prédictives changent de sens ou de valeur ; vérifiez
  l'orientation décrite plus haut.
- **Calculer un risque relatif dans une étude cas-témoins** : seul l'odds ratio a un sens.
  L'odds ratio n'approche le risque relatif que si l'événement est rare.
- **Généraliser les valeurs prédictives** : elles dépendent de la prévalence dans l'échantillon.
- **Interpréter le NNT sans intervalle** : quand l'IC de la différence contient 0, l'IC du
  NNT contient l'infini ; Variance ne calcule pas cet intervalle.
- **Test de tendance** : il utilise les scores 1, 2, 3… dans l'ordre des lignes ; rangez les
  groupes dans leur ordre naturel, et sachez que des doses inégalement espacées ne sont pas
  prises en compte.
- **Proportions appariées** (avant/après sur les mêmes sujets) : cette analyse ne convient pas ;
  utilisez le test de McNemar (section suivante).

---

## Test de McNemar (proportions appariées)

Quand chaque sujet est classé deux fois (avant et après un traitement, par deux tests
diagnostiques, ou les deux membres d'une paire appariée), les deux proportions de « positifs »
ne sont pas indépendantes : le khi-deux et le test de Fisher ne conviennent pas. Le test de
McNemar compare ces proportions appariées en ne retenant que les **paires discordantes**.

### Quand l'utiliser

- Deux mesures binaires sur les mêmes sujets : positif ou négatif avant et après, deux tests
  diagnostiques sur les mêmes patients, cas et témoin d'une même paire.
- Ne convient pas à des groupes indépendants (khi-deux ou Fisher, section précédente) ni à plus
  de deux conditions (test Q de Cochran, que Variance ne propose pas).

### Pas à pas dans Variance

1. Créez une table **Contingence** de deux lignes et deux colonnes qui compte des **paires** :
   les lignes sont la première condition (ligne 1 « + », ligne 2 « − »), les colonnes la
   seconde (colonne 1 « + », colonne 2 « − »). Chaque sujet (ou chaque paire) compte une fois.
2. Choisissez **Analyse › Comparer des groupes › Test de McNemar (proportions appariées)**.
3. Onglet **Options** : « Valeur P » : « Exact (test binomial sur les paires discordantes) » (par
   défaut) ou « Khi-deux (McNemar) » ; « Correction de continuité du khi-deux (Edwards) »
   (cochée, grisée avec le test exact) ; niveau de confiance, α, chiffres significatifs et
   style des P.
4. **OK**. Seules les deux premières lignes remplies des deux premières colonnes analysées sont
   utilisées.

### Calculs

```
table des paires :           seconde +   seconde −
            première +           a           b
            première −           c           d          n = a + b + c + d
paires discordantes : b (+ puis −) et c (− puis +)
P exact = test binomial bilatéral de b succès sur b + c essais, probabilité 1/2
χ² = (|b − c| − 1)² / (b + c), 0 si b = c     (sans correction : (b − c)² / (b + c)), 1 ddl
odds ratio des paires discordantes = b / c ; IC exact : p / (1 − p) aux bornes de
  l'intervalle de Clopper-Pearson de p = b / (b + c)
proportions de positifs : p₁ = (a + b) / n (première), p₂ = (a + c) / n (seconde)
différence p₁ − p₂ = (b − c) / n ;  ES = √[ b + c − (b − c)² / n ] / n ;  IC de Wald ± z·ES
```

Les paires concordantes (a et d) n'apportent aucune information sur la différence : elles
n'interviennent que dans les proportions et l'effectif. Le test exact est valable quel que soit
le nombre de paires discordantes ; le khi-deux demande b + c assez grand (au moins 10 à 25
selon les auteurs).

### Lire les résultats

Onglet « McNemar's test » : « Input table » ; « Discordant pairs » (b et c, nommées par
leur ligne et leur colonne) ; « Test » : « Exact P value (binomial, two-tailed) », « Chi-square,
df = 1 (with continuity correction) », « P value (chi-square) », « P value used » (le P retenu
pour les deux lignes suivantes), « Significance code » et « Significantly different (P < α)? » ;
« Effect size » : « Odds ratio (b / c) » et son IC exact, la proportion de positifs dans chaque
condition, « Difference (first − second) » et son IC ; « Number of pairs ».

### Exemple travaillé

Cinquante patients sont testés par deux méthodes : 20 sont positifs aux deux, 10 à la première
seulement, 2 à la seconde seulement et 18 négatifs aux deux (ligne 1 : 20 et 10 ; ligne 2 : 2
et 18).

```
b = 10, c = 2, b + c = 12
P exact = 2 × P(X ≤ 2 | 12 ; 0,5) = 2 × (1 + 12 + 66) / 4096 = 0,0386
χ² corrigé = (8 − 1)² / 12 = 4,083 ; P = 0,0433    (sans correction : 5,333 ; P = 0,0209)
odds ratio = 10 / 2 = 5 ; Clopper-Pearson de 10/12 : 0,5159 à 0,9791 → IC 1,066 à 46,93
p₁ = 30/50 = 0,60 ; p₂ = 22/50 = 0,44 ; différence = 8/50 = 0,16
ES = √(12 − 64/50) / 50 = 0,06548 ; IC 95 % = 0,16 ± 1,96 × 0,06548 = 0,032 à 0,288
```

La première méthode donne plus de positifs (60 % contre 44 %). L'IC de l'odds ratio est très
large : douze paires discordantes ne renseignent que peu sur l'ampleur de l'écart.

### Rédiger les résultats

« Les proportions de positifs ont été comparées par le test exact de McNemar (Variance) :
60 % avec la méthode A contre 44 % avec la méthode B (différence 16 points, IC à 95 % de 3 à
29 points ; 10 contre 2 paires discordantes, P = 0,039). »

### Pièges fréquents

- Analyser des données appariées avec le khi-deux ou le test de Fisher.
- Compter des sujets au lieu de paires : chaque paire n'apparaît qu'une fois dans la table.
- Oublier que seul compte le nombre de paires discordantes : avec très peu de paires
  discordantes, le test ne peut rien montrer, quel que soit le nombre de paires concordantes.

---

## Test Q de Cochran (proportions répétées)

Le test Q de Cochran généralise le test de McNemar à **trois conditions ou plus** à issue
binaire (0/1) mesurées chez les mêmes sujets : par exemple le soulagement d'un symptôme sous
plusieurs traitements en plan croisé, ou la positivité de plusieurs règles diagnostiques chez
les mêmes patients.

### Quand l'utiliser

- Les mêmes sujets sont évalués dans k ≥ 3 conditions (ou temps) avec une réponse binaire
  (0 = absent/échec, 1 = présent/succès).
- **Deux conditions seulement** : le test de McNemar (ci-dessus) fournit aussi l'odds ratio et
  la différence de proportions ; le Q de Cochran sur deux colonnes coïncide avec le khi-deux de
  McNemar sans correction.
- **Mesures répétées continues ou ordinales** : ANOVA à mesures répétées ou test de Friedman
  (chapitre 14).
- **Groupes indépendants** : table de contingence (khi-deux ou test exact de Fisher).

### Pas à pas dans Variance

1. Ouvrez une table **Variables multiples** ou **Colonnes** avec une ligne par sujet et une
   colonne par condition, codées `0` et `1` (exemple : « Soulagement des symptômes sous quatre
   traitements (Q de Cochran) »). Les sujets ayant une réponse manquante dans l'une des
   conditions sont écartés de toutes les conditions et signalés par un avertissement.
2. **Analyse › Comparer des groupes › Test Q de Cochran (proportions répétées)**.
3. Options : choisir des colonnes précises (« Conditions à comparer », ou laisser vide pour
   prendre toutes les colonnes numériques sélectionnées), activer les comparaisons par paires
   de McNemar, choisir le calcul de leur P (binomial exact, khi-deux de McNemar corrigé ou non)
   et la correction de multiplicité (Holm, Bonferroni, Holm-Šídák, Benjamini-Hochberg ou
   aucune), ainsi que le niveau de confiance et α.

### Calculs

Pour n sujets complets et k conditions, en notant C_j le nombre de réponses positives dans la
condition j, R_i celui du sujet i et T = Σ C_j :

```
Q   = k · (k − 1) · Σ_j (C_j − T / k)² / Σ_i R_i · (k − R_i)
ddl = k − 1          P = Prob( χ²(k − 1) ≥ Q )
```

Les sujets concordants (R_i = 0 ou R_i = k) contribuent pour 0 au dénominateur ; si tous les
sujets sont concordants, le test n'est pas défini et Variance le signale. Chaque condition
reçoit un intervalle de confiance de Wilson. Les comparaisons par paires appliquent le test de
McNemar à chaque couple de conditions puis ajustent les P sur les k(k − 1)/2 paires.

### Exemple travaillé

Exemple « Soulagement des symptômes sous quatre traitements (Q de Cochran) » : 24 patients
(19 discordants) évalués sous Placebo (4/24 ; 16,7 %), Drug A (12/24 ; 50,0 %), Drug B (18/24 ;
75,0 %) et Combination (21/24 ; 87,5 %).

```
Q = 31,15      ddl = 3      P = 7,89 × 10⁻⁷
McNemar exact par paires (correction de Holm) :
  Placebo vs. Combination : b = 0, c = 17, P brut = 0,0000153, P ajusté = 0,0000916
  Placebo vs. Drug B      : b = 0, c = 14, P brut = 0,000122,  P ajusté = 0,000610
  Drug A  vs. Combination : b = 0, c = 9,  P brut = 0,00391,   P ajusté = 0,0156
  Placebo vs. Drug A      : b = 1, c = 9,  P brut = 0,0215,    P ajusté = 0,0645
```

Drug B et Combination dépassent nettement le placebo, et Combination améliore significativement
Drug A ; l'écart brut entre Placebo et Drug A ne franchit plus 0,05 après ajustement de Holm.

---

## Tables 2×2 stratifiées : Cochran-Mantel-Haenszel et Breslow-Day

Lorsque les sujets appartiennent à des **strates** distinctes — centres d'étude, tranches d'âge,
sexe ou gravité initiale — regrouper tout le monde dans une seule table 2 × 2 peut masquer ou
même inverser l'association réelle (**paradoxe de Simpson**). **Analyse › Comparer des groupes ›
Tables 2×2 stratifiées (Cochran-Mantel-Haenszel)** teste l'indépendance conditionnelle sur
`K ≥ 2` strates, estime le rapport des cotes commun (odds ratio) et vérifie l'homogénéité entre
strates.

### Lancer l'analyse

1. Préparez une table **Variables multiples** selon l'une des deux dispositions :
   - **Effectifs agrégés** (par défaut) : quatre colonnes — strate, exposition (2 modalités),
     résultat (2 modalités) et effectif (entiers positifs ou nuls).
   - **Observations individuelles** : trois colonnes — une ligne par sujet (strate, exposition,
     résultat).
2. Choisissez **Analyse › Comparer des groupes › Tables 2×2 stratifiées (Cochran-Mantel-Haenszel)**.
3. Indiquez la **Disposition des données** et assignez les colonnes strate, exposition, résultat
   (et effectif pour les effectifs agrégés).
4. Dans **Options**, activez ou non la **correction de continuité** de 0,5 pour le χ² de
   Mantel-Haenszel (activée par défaut, comme `mantelhaen.test()` dans R) et la **correction de
   Tarone** pour le test d'homogénéité de Breslow-Day (activée par défaut).

### Formules

Pour la strate `k ∈ {1, …, K}` d'effectifs `[[a_k, b_k], [c_k, d_k]]`, de totaux de lignes
`r_{1k}, r_{2k}`, de colonnes `c_{1k}, c_{2k}` et d'effectif `n_k = a_k + b_k + c_k + d_k` :

- **Test de Cochran-Mantel-Haenszel** (Mantel & Haenszel, 1959), `ddl = 1` :

```
E_k = r_{1k} c_{1k} / n_k        V_k = r_{1k} r_{2k} c_{1k} c_{2k} / (n_k² (n_k − 1))

χ²_CMH = max(0, |Σ a_k − Σ E_k| − δ)² / Σ V_k       (δ = 0,5 avec correction de continuité, 0 sinon)
```

Lorsque `|Σ a_k − Σ E_k| < 0,5` avec la correction de continuité activée, le numérateur est borné
à `0` (`χ²_CMH = 0`, `P = 1`), ce qui préserve la monotonie de la statistique (alors que
`mantelhaen.test()` dans R retire la correction sous 0,5).

- **Rapport des cotes commun de Mantel-Haenszel** et intervalle de confiance de
  **Robins-Breslow-Greenland (1986)** :

```
R_k = a_k d_k / n_k       S_k = b_k c_k / n_k       OR_MH = (Σ R_k) / (Σ S_k)
P_k = (a_k + d_k) / n_k   Q_k = (b_k + c_k) / n_k

Var(ln OR_MH) = Σ(P_k R_k) / (2 (Σ R_k)²)
              + Σ(P_k S_k + Q_k R_k) / (2 (Σ R_k)(Σ S_k))
              + Σ(Q_k S_k) / (2 (Σ S_k)²)
```

- **Test d'homogénéité de Breslow-Day** (Breslow & Day, 1980) avec **correction de Tarone (1985)** :
  dans chaque strate informative (les quatre marges > 0), l'effectif attendu `ã_k` est l'unique
  racine compatible avec les marges observées et `OR_MH`, de variance asymptotique
  `v_k = (1/ã_k + 1/b̃_k + 1/c̃_k + 1/d̃_k)⁻¹`. Sur `K_inf ≥ 2` strates informatives
  (`ddl = K_inf − 1`) :

```
χ²_BD  = Σ (a_k − ã_k)² / v_k
χ²_BDT = χ²_BD − (Σ (a_k − ã_k))² / (Σ v_k)      (correction de Tarone)
```

Un test de Breslow-Day significatif indique que le rapport des cotes varie d'une strate à l'autre
(modification d'effet) : présentez alors les rapports des cotes par strate (onglet **Strates** et
**graphe en forêt**) plutôt qu'une valeur commune unique.

### Exemple travaillé (paradoxe de Simpson)

Ouvrez l'exemple intégré **Variables multiples** « Essai clinique multicentrique sur quatre hôpitaux
(Mantel-Haenszel) » (360 patients répartis sur quatre hôpitaux comparant un nouveau médicament au
traitement standard ; les hôpitaux de recours plus graves ont inclus davantage de patients sous le
nouveau traitement).

```
Table brute (regroupée) : Nouveau traitement 85/185 (45,9 %) vs Standard 86/175 (49,1 %) → OR brut = 0,880

Dans chaque hôpital :
  Hospital A : 22/25 (88,0 %) vs 48/65 (73,8 %),  OR = 2,60
  Hospital B : 25/35 (71,4 %) vs 30/60 (50,0 %),  OR = 2,50
  Hospital C : 24/60 (40,0 %) vs  6/30 (20,0 %),  OR = 2,67
  Hospital D : 14/65 (21,5 %) vs  2/20 (10,0 %),  OR = 2,47

χ² CMH (avec correction de continuité) = 10,20,  ddl = 1,  P = 0,00141
OR commun de Mantel-Haenszel           = 2,56   (IC 95 % : 1,46 à 4,50)
Breslow-Day (correction de Tarone)     = 0,0111, ddl = 3,  P = 0,9997
```

Regrouper naïvement les quatre centres inverse le sens de l'effet (`OR brut = 0,88`), tandis que
la stratification par hôpital met en évidence une cote de guérison multipliée par 2,56 dans tous
les centres, sans hétérogénéité (`P = 0,9997`).

---

## Références

Ouvrages :

- Agresti A. *Categorical Data Analysis*, 3e éd. Wiley, 2013.
- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson Prentice Hall, 2010.

Articles :

- Fisher RA. On the interpretation of χ² from contingency tables, and the calculation of P.
  *Journal of the Royal Statistical Society* 1922;85:87-94.
- Yates F. Contingency tables involving small numbers and the χ² test. *Supplement to the
  Journal of the Royal Statistical Society* 1934;1:217-235.
- Cochran WG. Some methods for strengthening the common χ² tests. *Biometrics*
  1954;10:417-451.
- Armitage P. Tests for linear trends in proportions and frequencies. *Biometrics*
  1955;11:375-386.
- Campbell I. Chi-squared and Fisher-Irwin tests of two-by-two tables with small sample
  recommendations. *Statistics in Medicine* 2007;26:3661-3675.
- Katz D, Baptista J, Azen SP, Pike MC. Obtaining confidence intervals for the risk ratio in
  cohort studies. *Biometrics* 1978;34:469-474.
- Woolf B. On estimating the relation between blood group and disease. *Annals of Human
  Genetics* 1955;19:251-253.
- Haldane JBS. The estimation and significance of the logarithm of a ratio of frequencies.
  *Annals of Human Genetics* 1956;20:309-311.
- Newcombe RG. Interval estimation for the difference between independent proportions:
  comparison of eleven methods. *Statistics in Medicine* 1998;17:873-890.
- Wilson EB. Probable inference, the law of succession, and statistical inference. *Journal
  of the American Statistical Association* 1927;22:209-212.
- Clopper CJ, Pearson ES. The use of confidence or fiducial limits illustrated in the case of
  the binomial. *Biometrika* 1934;26:404-413.
- Brown LD, Cai TT, DasGupta A. Interval estimation for a binomial proportion. *Statistical
  Science* 2001;16:101-133.
- Laupacis A, Sackett DL, Roberts RS. An assessment of clinically useful measures of the
  consequences of treatment. *New England Journal of Medicine* 1988;318:1728-1733.
- Altman DG. Confidence intervals for the number needed to treat. *BMJ* 1998;317:1309-1312.
- McNemar Q. Note on the sampling error of the difference between correlated proportions or
  percentages. *Psychometrika* 1947;12:153-157.
- Edwards AL. Note on the "correction for continuity" in testing the significance of the
  difference between correlated proportions. *Psychometrika* 1948;13:185-187.
- Cochran WG. The comparison of percentages in matched samples. *Biometrika* 1950;37:256-266.
- Mantel N, Haenszel W. Statistical aspects of the analysis of data from retrospective studies of
  disease. *Journal of the National Cancer Institute* 1959;22:719-748.
- Breslow NE, Day NE. *Statistical Methods in Cancer Research, Vol. 1: The Analysis of
  Case-Control Studies*. IARC Scientific Publications No. 32, 1980.
- Tarone RE. On heterogeneity tests based on efficient scores. *Biometrika* 1985;72:91-95.
- Robins J, Breslow N, Greenland S. Estimators of the Mantel-Haenszel variance consistent in both
  sparse data and large-strata limiting models. *Biometrics* 1986;42:311-323.
