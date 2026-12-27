# Analyse de survie

Ce chapitre traite des données de **temps jusqu'à un événement** : le délai entre une origine (inclusion, randomisation, diagnostic, greffe) et un événement (décès, rechute, guérison, défaillance d'un implant…). Il présente d'abord la nature de ces données et la censure, puis les deux analyses de Variance : **Courbes de survie (Kaplan-Meier)**, qui estime les courbes de survie d'un ou plusieurs groupes et les compare, et **Régression de Cox à risques proportionnels**, qui estime l'effet de plusieurs variables à la fois sur le risque de l'événement. Les notions générales (intervalle de confiance, valeur P, comparaisons multiples) sont exposées au chapitre 10 ; le choix d'une analyse, au chapitre 11.

Le mot « survie » vient de la démographie, mais l'événement n'est pas forcément un décès. Ce chapitre dit « décès » ou « événement » indifféremment.

## Données de survie

### Temps de survie et censure

Pour chaque sujet, on note le temps écoulé depuis l'origine et ce qui s'est passé à ce temps : soit l'événement (code **1**), soit la fin de l'observation sans événement (code **0** : le sujet est **censuré**). Un sujet est censuré quand il est vivant à la date de fin de suivi, qu'il est perdu de vue, ou qu'il sort de l'étude pour une raison étrangère à l'événement. Son vrai temps de survie est inconnu : on sait seulement qu'il dépasse le temps observé. C'est la censure **à droite**, la seule que traite Variance.

La censure interdit les méthodes habituelles. Exclure les sujets censurés, les compter comme des décès, ou faire la moyenne des temps observés sous-estime la survie, puisque le vrai temps d'un sujet censuré est plus long que celui qui est noté. Les méthodes de survie utilisent chaque sujet tant qu'il est observé, puis le retirent des sujets « à risque » sans le compter comme un événement.

Fixez avant le recueil : l'origine (la même pour tous, et datée sans ambiguïté : la randomisation plutôt que le premier symptôme), l'événement (critères précis, identiques dans tous les groupes), l'unité de temps et la date de fin de suivi.

### Hypothèses sur la censure

- **Censure non informative** (indépendante) : un sujet censuré au temps t a le même risque ultérieur que les sujets de son groupe qui restent suivis. C'est l'hypothèse centrale de ce chapitre, et les données ne permettent pas de la tester. Elle est raisonnable pour la censure administrative (fin de l'étude). Elle est douteuse quand un patient quitte l'étude parce que son état s'aggrave (la survie est alors surestimée) ou parce qu'il va mieux (elle est sous-estimée). Vérifications : notez la cause de chaque censure ; comparez la proportion de censurés entre groupes (onglet « Data summary ») et leur répartition dans le temps (traits de censure sur le graphe). Un groupe bien plus censuré que l'autre, ou des sorties d'étude chez les sujets les plus graves, doivent alerter.
- **Pas d'effet de la date d'entrée** : les sujets inclus au début et à la fin du recrutement ont le même pronostic (pas de changement de pratique entre-temps).
- **Temps connus avec précision** : si l'événement n'est constaté qu'aux visites (rechute découverte à un contrôle), le temps noté est celui de la visite ; Variance ne traite pas ces données « censurées par intervalle ».
- **Risques concurrents** : si un autre événement empêche celui qui est étudié (décès d'une autre cause quand on étudie la rechute), le censurer revient à décrire un monde où cet autre événement n'existerait pas, et 1 − S(t) surestime alors la proportion de sujets qui auront l'événement. Variance ne propose pas d'estimateur d'incidence cumulée adapté à ce cas.

### Saisir les données

L'analyse de Kaplan-Meier utilise une table **Survie** (chapitre 03) : une ligne par sujet ; dans la colonne X, son temps, un nombre exprimé dans l'unité choisie à la création de la table (« Unité » : jours, semaines, mois ou ans) ; dans la colonne de son groupe, **1** si l'événement est survenu à ce temps, **0** s'il est censuré ; les colonnes des autres groupes restent vides. Toute valeur autre que 1 ou 0 arrête l'analyse (« survival codes must be 1 (event) or 0 (censored) »), un temps négatif aussi (« survival times cannot be negative ») ; une ligne sans temps ou sans code est ignorée. Les temps peuvent aussi être saisis sous forme de dates de début et de fin (chapitre 03) : Variance calcule alors chaque durée, dans l'unité choisie, et refuse une date de fin antérieure à la date de début (« survival times cannot be negative (row … : end date before the start date) »).

Le modèle de Cox utilise une table **Variables multiples** : une ligne par sujet, une colonne pour le temps, une pour l'événement (1 ou 0) et une par covariable (âge, sexe, stade…).

Pour suivre les exemples : fenêtre Démarrer, type **Survie**, « Exemple », exemple « Survie de deux groupes » (24 patients, 12 par traitement, « Standard » et « New treatment », temps en jours). Pour le modèle de Cox : type **Variables multiples**, exemple « Étude clinique (variables continues, catégorielles et issue) », dont les variables Time et Event donnent la survie de 40 sujets.

---

## Courbes de survie (Kaplan-Meier)

Cette analyse estime, pour chaque groupe, la courbe de survie S(t), probabilité de ne pas avoir eu l'événement au temps t, par la méthode de Kaplan-Meier (estimateur « produit-limite »), avec la survie médiane et son intervalle de confiance. Avec deux groupes ou plus, elle compare les courbes (test du log-rank de Mantel-Cox, test de Gehan-Breslow-Wilcoxon, test de tendance du log-rank à partir de trois groupes, comparaisons deux à deux en option) et, avec deux groupes, estime le hazard ratio. Elle compte aussi les sujets à risque au cours du temps et produit deux tables de sortie : les courbes de survie et le graphe « log moins log » qui aide à vérifier l'hypothèse des risques proportionnels.

### Quand l'utiliser

- Décrire la survie d'un groupe : proportion de sujets sans événement au cours du temps, survie médiane.
- Comparer la survie de deux groupes ou plus définis **dès l'origine du temps** : traitement attribué par tirage au sort, génotype, stade au diagnostic.
- Rechercher une tendance entre des groupes ordonnés (doses croissantes, stades) : test de tendance du log-rank.
- Pour tenir compte d'autres variables (facteurs de confusion, facteurs pronostiques), ou pour une variable continue, utilisez le modèle de Cox (section suivante).

### Hypothèses et vérifications

- **Censure non informative**, pas d'effet de la date d'entrée, temps précis : voir « Données de survie ».
- **Sujets indépendants**, comptés une seule fois, avec leur premier événement seulement : une table Survie ne traite pas les événements répétés d'un même sujet.
- **Groupes définis à l'origine.** Classer les sujets selon ce qui leur arrive ensuite (« répondeurs » contre « non-répondeurs » au traitement) favorise artificiellement le groupe défini plus tard : pour être compté parmi les répondeurs, il faut avoir vécu jusqu'à la réponse (biais du temps immortel).
- **Risques proportionnels**, pour le test du log-rank et le hazard ratio. Le log-rank est le test le plus puissant quand le rapport des risques instantanés des groupes reste constant dans le temps ; sinon, il reste valide mais perd de la puissance, surtout si les courbes se croisent, et un hazard ratio unique ne résume plus la différence. Vérifications : les courbes ne se croisent pas ; dans la table de sortie « Log-minus-log plot: ln(-ln S) », les courbes de ln(−ln S) en fonction de ln t sont à peu près parallèles (voir Calculs) ; le modèle de Cox avec le groupe comme covariable donne un test formel (onglet « Proportional hazards »).
- **Assez d'événements** : la précision dépend du nombre d'événements, pas du nombre de sujets.

### Pas à pas dans Variance

1. Saisissez une table **Survie** (voir « Saisir les données ») ou ouvrez l'exemple « Survie de deux groupes ».
2. Choisissez **Analyse › Survie › Courbes de survie (Kaplan-Meier)**, ou le bouton **Analyser** du ruban puis l'analyse dans la fenêtre « Choisir une analyse ».
3. La fenêtre « Courbes de survie (Kaplan-Meier) - Paramètres » s'ouvre. Onglet **Entrée** :
  - « Tracer » : « Probabilité de survie » (S(t), courbe descendante ; par défaut) ou « Probabilité de l’événement » (1 − S(t), courbe montante) ;
  - « Afficher les résultats en pourcentages » (cochée) : survie en pourcentage (0 à 100) plutôt qu'en fraction (0 à 1), dans la table de sortie et sur le graphe ;
  - « Barres / bandes d’erreur » : « Aucun » (par défaut), « Erreur standard » (bande S ± SE) ou « Intervalle de confiance » (intervalle log-log, voir Calculs) autour des courbes : l'analyse ajoute ces bandes, en marches grisées de la couleur de chaque groupe, aux graphes de la table de données. Indépendamment de l'analyse, le type de graphe « Survie en escalier avec barres d’erreur » montre de son côté des barres S ± SE à chaque temps d'événement.
4. Onglet **Comparaisons multiples** (trois groupes ou plus) :
  - « Comparer chaque paire de courbes » (décochée) : un test du log-rank pour chaque paire de groupes ;
  - « Correction pour comparaisons multiples » : « Bonferroni » (par défaut), « Holm-Šídák », « Hochberg (ascendant) », « FDR, méthode en deux étapes (BKY) » ou « Aucun ».
5. Onglet **Sujets à risque** : « Nombre de sujets à risque aux temps » reçoit les temps auxquels compter les sujets à risque, séparés par des virgules ou des points-virgules (les décimales s'écrivent alors avec un point). Vide (par défaut), Variance prend 0 puis les multiples d'un pas « rond » (10, 20, 25, 50…) proche du cinquième du plus grand temps, jusqu'à ce plus grand temps.
6. Onglet **Options** : « Niveau de confiance (%) » (95 par défaut ; il règle l'IC de la médiane, ceux des hazard ratios et la bande de confiance), « Seuil de signification (alpha) » (0,05 ; seuil de la ligne « Survival curves differ significantly at α = … »), « Chiffres significatifs » et « Format des valeurs p ».
7. Onglet **Jeux de données** : cochez les groupes à analyser, puis cliquez sur **OK**. Variance crée la feuille de résultats et ajoute les courbes de l'analyse aux graphes de la table de données (il en crée un s'il n'y en a pas) : une marche à chaque temps d'événement, un petit trait vertical à chaque temps de censure, et les bandes demandées.

> **Conseil** : la table des effectifs à risque sous les courbes (**Objets › Tableau des sujets à risque**) se place sur un graphe de la table de données Survie, par exemple celui que montre l'analyse. Elle donne le nombre de sujets à risque aux graduations principales de l'axe X. Publiez toujours une courbe de survie avec ces effectifs : ils disent jusqu'où la courbe est fiable.

### Calculs

**Courbe de Kaplan-Meier.** Les temps distincts t1 < t2 < … où survient au moins un événement sont pris dans l'ordre. En chaque tj :

```
nj = nombre de sujets à risque juste avant tj (sujets dont le temps est ≥ tj)
dj = nombre d'événements au temps tj
S(t) = Π (1 − dj / nj)        produit sur tous les tj ≤ t
```

S(t) vaut 1 avant le premier événement et ne change qu'aux temps d'événement : c'est une fonction en escalier. Un sujet censuré au temps tj compte parmi les nj (la censure est supposée suivre les événements du même instant), puis quitte les sujets à risque. Une censure ne fait donc jamais descendre la courbe : elle réduit le dénominateur des marches suivantes, qui deviennent plus hautes.

**Erreur type de Greenwood.**

```
SE[S(t)] = S(t) · √v(t)        avec   v(t) = Σ dj / (nj · (nj − dj))   (somme sur les tj ≤ t)
```

Quand tous les sujets encore à risque ont l'événement (nj = dj), S tombe à 0 ; le terme, infini, est omis et SE vaut 0.

**Intervalle de confiance de S(t), transformation log-log.** Variance construit l'intervalle sur l'échelle de ln(−ln S), puis revient à l'échelle de S (méthode de Kalbfleisch et Prentice). L'intervalle obtenu est asymétrique et reste toujours entre 0 et 1 :

```
SE_LL = √v(t) / |ln S(t)|
borne basse = S(t) ^ exp(+z · SE_LL)
borne haute = S(t) ^ exp(−z · SE_LL)
z = quantile d'ordre (1 + C)/2 de la loi normale (1,96 pour C = 95 %)
```

Pour S = 1 (avant le premier événement) et pour S = 0, l'intervalle se réduit au point S. La bande « Erreur standard » est simplement S ± SE, ramenée entre 0 et 1.

**Survie médiane et son intervalle.** La médiane est le premier temps d'événement où S(t) ≤ 0,5 (« Undefined » si la courbe ne descend jamais à 50 %). Si la courbe reste exactement à 0,5 sur un palier, Variance prend le début du palier (d'autres logiciels en prennent le milieu). L'intervalle de confiance s'obtient en lisant où la bande de confiance log-log croise 50 %, selon le principe de Brookmeyer et Crowley :

```
borne basse = premier temps d'événement où la borne basse de S(t) est ≤ 0,5
borne haute = premier temps d'événement où la borne haute de S(t) est ≤ 0,5
```

Si la borne haute de la bande ne descend jamais à 0,5, la borne haute de l'intervalle n'existe pas et s'affiche « ??? » ; si même la borne basse n'y descend pas, la cellule reste vide.

**Test du log-rank (Mantel-Cox).** À chaque temps distinct tj où survient au moins un événement (tous groupes réunis), on compare les événements observés dans chaque groupe à ceux qu'on attendrait si le risque était le même dans tous les groupes :

```
nij, dij = sujets à risque et événements du groupe i au temps tj
nj = Σi nij        dj = Σi dij
Eij = dj · nij / nj                         (événements attendus)
Oi = Σj dij        Ei = Σj Eij
Vii' = Σj [dj (nj − dj) / (nj − 1)] · (nij / nj) · (δii' − ni'j / nj)
       (δii' = 1 si i = i', 0 sinon ; terme nul quand nj = 1)
χ² = (O − E)ᵀ V⁻¹ (O − E)    sur les k − 1 premiers groupes      ddl = k' − 1
```

Avec deux groupes, cela se réduit à :

```
χ² = (O1 − E1)² / V11      avec   V11 = Σj [dj (nj − dj) / (nj − 1)] · n1j · n2j / nj²
```

k' est le nombre de groupes ayant des événements attendus : un groupe dont tous les sujets sont censurés avant le premier événement n'apporte aucune information. V est alors singulière et V⁻¹ est sa pseudo-inverse (même règle que la fonction survdiff de R). Le facteur (nj − dj)/(nj − 1) tient compte des événements simultanés (variance hypergéométrique). Sans aucun événement, k' = 0 : le ddl affiché est 0 et le test n'est pas calculé. Le P vient de la loi du χ² à k' − 1 ddl : c'est une approximation, correcte quand les événements ne sont pas trop rares, et non un P exact. Le test porte sur les courbes entières et donne le même poids à chaque événement, qu'il soit précoce ou tardif.

**Test de Gehan-Breslow-Wilcoxon.** Même calcul, mais chaque temps est pondéré par le nombre total de sujets à risque wj = nj : la statistique utilise Σj nj (dij − Eij) et la variance Σj nj² × (le terme de Vii' au temps tj). Les premiers temps, où beaucoup de sujets sont encore à risque, pèsent davantage : le test est plus sensible aux différences précoces, moins aux différences tardives, et dépend de la répartition des censures. Quand les risques sont proportionnels, le log-rank est plus puissant.

**Test de tendance du log-rank** (trois groupes ou plus). Les groupes reçoivent les scores s = 1, 2, …, k dans l'ordre de leurs colonnes dans la table :

```
U = Σi si (Oi − Ei)        Var(U) = Σi Σi' si si' Vii'
χ² tendance = U² / Var(U)       1 ddl
```

Ce test n'a de sens que si l'ordre des groupes en a un (doses, stades) ; les scores équidistants supposent des écarts réguliers entre groupes successifs.

**Comparaisons deux à deux.** Avec « Comparer chaque paire de courbes » et au moins trois groupes, Variance fait un test du log-rank pour chacune des k(k − 1)/2 paires, avec les seules données des deux groupes concernés, puis ajuste les P par la correction choisie : Bonferroni, Holm-Šídák, procédure en deux étapes de Benjamini, Krieger et Yekutieli (contrôle du taux de fausses découvertes) ou aucune (chapitre 10, « Comparaisons multiples »).

**Hazard ratio** (exactement deux groupes). Le groupe 1 est le premier jeu de données analysé, le groupe 2 le second ; le rapport compare le risque instantané du groupe 1 à celui du groupe 2. Variance donne deux estimations, avec des intervalles de Wald sur l'échelle logarithmique :

```
« Mantel-Haenszel » :  L = (O1 − E1) / V11          HR = e^L
                       IC = exp( L ± z / √V11 )
« Log-rank » :         HR = (O1 / E1) / (O2 / E2)
                       SE(ln HR) = √(1/E1 + 1/E2)
                       IC = exp( ln HR ± z · SE(ln HR) )
```

La première formule, appelée aussi estimateur « O − E sur V » ou de Peto, est (en l'absence d'ex aequo) le premier pas de l'algorithme de Newton-Raphson du modèle de Cox à une covariable (groupe 1 contre groupe 2) parti de β = 0 : elle approche bien l'estimation de Cox tant que le hazard ratio n'est pas trop éloigné de 1. La seconde est l'approximation classique par le rapport des O/E. Les deux coïncident quand l'effet est faible et s'écartent quand il est fort ; le modèle de Cox donne l'estimation du maximum de vraisemblance.

**Sujets à risque.** Le nombre de sujets à risque au temps t est le nombre de sujets dont le temps (d'événement ou de censure) est ≥ t.

**Tables de sortie.** La première, nommée « Percent survival » (ou « Fraction survival », « Percent death », « Fraction death » selon les options), a en X le temps 0 et chaque temps d'événement ou de censure de tous les groupes, et une colonne par groupe avec S(t) (ou 1 − S(t)) à ce temps. La seconde, « Log-minus-log plot: ln(-ln S) », a en X ln t et, pour chaque groupe, ln(−ln S(t)) à ses propres temps (cellules vides quand S vaut 0 ou 1). Sous l'hypothèse des risques proportionnels, S1(t) = S2(t)^HR, donc ln(−ln S1) = ln HR + ln(−ln S2) : les deux courbes sont parallèles, à une distance verticale ln HR.

### Lire les résultats

- Onglet « Curve comparison » (deux groupes ou plus) : sous « Log-rank (Mantel-Cox) test », « Chi square », « df », « P value », « Significance code » et « Survival curves differ significantly at α = 0.05 » (« Yes » si P < alpha) ; puis « Log-rank test for trend » (trois groupes ou plus) et « Gehan-Breslow-Wilcoxon test ». Le P est la probabilité d'observer un écart au moins aussi grand entre événements observés et attendus si les courbes de survie de la population étaient identiques. Un P petit dit que les courbes diffèrent, pas où ni de combien ; un P grand n'établit pas que les survies sont égales (voyez plutôt l'intervalle du hazard ratio).
- Onglet « Median survival » : « Median » et « 95% CI » par groupe. « Undefined » signifie que la courbe n'est pas descendue à 50 % : la médiane n'est pas atteinte.
- Onglet « Observed vs expected events » : « Observed », « Expected » et « O/E » du log-rank pour chaque groupe. O/E > 1 : plus d'événements que si tous les groupes avaient le même risque.
- Onglet « Hazard ratio » (deux groupes) : lignes « Mantel-Haenszel: A / B » et « Log-rank: A / B » (A et B : titres des jeux de données), colonnes « Ratio » et « 95% CI ». Un hazard ratio de 2 signifie qu'à tout moment, parmi les sujets encore à risque, le risque instantané de l'événement est deux fois plus élevé dans le groupe A. Ce n'est ni le rapport des médianes ni celui des proportions de survivants. Pour le rapport inverse (B / A), prenez 1/HR et inversez les bornes.
- Onglet « Comparaisons par paires » : une ligne d'en-tête « Log-rank tests, » suivie de la correction (« Bonferroni-Dunn », « Holm-Šídák », « Hochberg », « Two-stage FDR of Benjamini, Krieger and Yekutieli » ou « no correction »), puis une ligne par paire « A vs. B » : « P value » (non ajusté), « Adjusted P » et « Summary » (étoiles du P ajusté).
- Onglet « Data summary » : « Number of subjects », « Deaths or events », « Number censored » par groupe.
- Onglet « Sujets à risque » : une ligne par temps, une colonne par groupe.

Variance n'affiche pas de tableau de S(t) avec son erreur type et son intervalle à chaque temps : S(t) se lit dans la table de sortie « Percent survival » ; l'erreur type et l'intervalle servent aux bandes et à l'intervalle de la médiane. La table « Log-minus-log plot: ln(-ln S) » se trace avec **Tracer ces résultats** depuis son onglet (⊞).

Le dernier onglet, « Résumé des résultats », énonce en phrases la comparaison des courbes (test du log-rank, et test de tendance à partir de trois groupes), la survie médiane de chaque groupe avec son intervalle de confiance (« undefined » quand plus de la moitié des sujets survit jusqu'au bout) et, pour deux groupes, le rapport des risques.

### Exemple travaillé

Données « Survie de deux groupes » (temps en jours ; « + » marque une censure) :

```
Standard        7, 10, 12, 14, 23+, 26, 26, 26+, 30, 33, 42, 46
New treatment   11, 21, 21+, 29, 31, 49, 55, 55, 67+, 74, 79, 101
```

Avec les options par défaut, Variance affiche (onglets successifs) :

```
Log-rank (Mantel-Cox) test
Chi square                                          7.447
df                                                  1
P value                                             0.0064
Significance code                                   **
Survival curves differ significantly at α = 0.05   Yes
Gehan-Breslow-Wilcoxon test
Chi square                                          4.895
df                                                  1
P value                                             0.0269
Significance code                                   *

Median survival          Median    95% CI
Standard                 26        10 to 42
New treatment            55        21 to 79

Observed vs expected     Observed  Expected  O/E
Standard                 10        5.216     1.917
New treatment            10        14.78     0.6764

Hazard ratio                                  Ratio   95% CI
Mantel-Haenszel: Standard / New treatment     4.743   1.551 to 14.51
Log-rank: Standard / New treatment            2.834   1.045 to 7.69

Number at risk           0    20   40   60   80   100
Standard                 12   8    2    0    0    0
New treatment            12   11   7    4    1    1
```

L'onglet « Data summary » indique 12 sujets, 10 décès et 2 censurés dans chaque groupe.

**Courbe du groupe Standard, à la main** (IC 95 %, z = 1,96) :

| Jour | nj | dj | Censurés | S(t) | v(t) | SE | IC 95 % log-log |
|---|---|---|---|---|---|---|---|
| 7 | 12 | 1 | 0 | 0,9167 | 0,00758 | 0,0798 | 0,5390 à 0,9878 |
| 10 | 11 | 1 | 0 | 0,8333 | 0,01667 | 0,1076 | 0,4817 à 0,9555 |
| 12 | 10 | 1 | 0 | 0,7500 | 0,02778 | 0,1250 | 0,4084 à 0,9117 |
| 14 | 9 | 1 | 0 | 0,6667 | 0,04167 | 0,1361 | 0,3370 à 0,8597 |
| 23 | 8 | 0 | 1 | 0,6667 | 0,04167 | 0,1361 | 0,3370 à 0,8597 |
| 26 | 7 | 2 | 1 | 0,4762 | 0,09881 | 0,1497 | 0,1823 à 0,7237 |
| 30 | 4 | 1 | 0 | 0,3571 | 0,18214 | 0,1524 | 0,0983 à 0,6332 |
| 33 | 3 | 1 | 0 | 0,2381 | 0,34881 | 0,1406 | 0,0402 à 0,5270 |
| 42 | 2 | 1 | 0 | 0,1190 | 0,84881 | 0,1097 | 0,0069 à 0,4021 |
| 46 | 1 | 1 | 0 | 0 | - | 0 | - |

Détail de la ligne du jour 26 (le sujet censuré ce jour-là compte encore parmi les 7 sujets à risque) :

```
S(26)  = 0,6667 × (1 − 2/7) = 0,4762
v(26)  = 0,04167 + 2 / (7 × 5) = 0,09881
SE     = 0,4762 × √0,09881 = 0,4762 × 0,3143 = 0,1497
SE_LL  = 0,3143 / |ln 0,4762| = 0,3143 / 0,7419 = 0,4237      exp(1,96 × 0,4237) = 2,294
IC     = 0,4762^2,294 à 0,4762^(1/2,294) = 0,1823 à 0,7237
```

Médiane : S(14) = 0,6667 > 0,5 et S(26) = 0,4762 ≤ 0,5, donc la médiane vaut 26 jours. La borne basse de la bande passe sous 0,5 dès le jour 10 (0,4817) et la borne haute au jour 42 (0,4021) : IC 95 % de 10 à 42 jours. Pour New treatment, le même calcul donne 55 jours (IC 21 à 79).

**Test du log-rank, à la main** (groupe 1 = Standard, groupe 2 = New treatment ; Vj = dj (nj − dj)/(nj − 1) · n1j n2j / nj²) :

| Jour | n1 | n2 | d1 | d2 | E1 | Vj |
|---|---|---|---|---|---|---|
| 7 | 12 | 12 | 1 | 0 | 0,5000 | 0,2500 |
| 10 | 11 | 12 | 1 | 0 | 0,4783 | 0,2495 |
| 11 | 10 | 12 | 0 | 1 | 0,4545 | 0,2479 |
| 12 | 10 | 11 | 1 | 0 | 0,4762 | 0,2494 |
| 14 | 9 | 11 | 1 | 0 | 0,4500 | 0,2475 |
| 21 | 8 | 11 | 0 | 1 | 0,4211 | 0,2438 |
| 26 | 7 | 9 | 2 | 0 | 0,8750 | 0,4594 |
| 29 | 4 | 9 | 0 | 1 | 0,3077 | 0,2130 |
| 30 | 4 | 8 | 1 | 0 | 0,3333 | 0,2222 |
| 31 | 3 | 8 | 0 | 1 | 0,2727 | 0,1983 |
| 33 | 3 | 7 | 1 | 0 | 0,3000 | 0,2100 |
| 42 | 2 | 7 | 1 | 0 | 0,2222 | 0,1728 |
| 46 | 1 | 7 | 1 | 0 | 0,1250 | 0,1094 |
| Total | | | 10 | 4 | 5,2160 | 3,0733 |

Après le jour 46, plus aucun patient Standard n'est à risque : les six décès suivants du nouveau traitement (jours 49 à 101) ont E1 = 0 et Vj = 0.

```
O1 − E1 = 10 − 5,2160 = 4,7840              E2 = 20 − 5,2160 = 14,7840
χ² log-rank = 4,7840² / 3,0733 = 7,447       1 ddl, P = 0,0064

Gehan : U = Σ nj (d1j − E1j) = 12 + 12 − 10 + 11 + 11 − 8 + 18 − 4 + 8 − 3 + 7 + 7 + 7 = 68
        V = Σ nj² Vj = 944,6        χ² = 68² / 944,6 = 4,895      P = 0,027

HR « Mantel-Haenszel » : L = 4,7840 / 3,0733 = 1,5566      HR = e^1,5566 = 4,743
        IC = exp(1,5566 ± 1,96 / √3,0733) = exp(1,5566 ± 1,1180) = 1,551 à 14,51
HR « Log-rank » : (10 / 5,2160) / (10 / 14,7840) = 1,9172 / 0,6764 = 2,834
        SE = √(1/5,2160 + 1/14,7840) = 0,5093      IC = exp(1,0418 ± 0,9982) = 1,045 à 7,690
```

Interprétation. Avec le traitement standard, la moitié des patients sont décédés à 26 jours, contre 55 jours avec le nouveau traitement, et le log-rank conclut à une différence (P = 0,006). Les deux hazard ratios diffèrent nettement parce que l'effet est fort ; le modèle de Cox appliqué aux mêmes données (table Variables multiples avec une variable valant 1 pour Standard et 0 pour New treatment) donne 4,68 (IC 95 % 1,41 à 15,51), proche de l'estimation « Mantel-Haenszel ». Avec 12 patients par groupe, les intervalles sont larges : un risque 1,5 fois comme 15 fois plus élevé sous traitement standard reste compatible avec les données. Le P de Gehan (0,027) est plus grand que celui du log-rank, car l'écart entre observés et attendus vient surtout des décès Standard des jours 30 à 46, quand peu de sujets restaient à risque, temps auxquels le test de Gehan donne moins de poids. Au-delà de 40 jours, il ne reste que 2 patients à risque dans le groupe Standard : la fin de sa courbe, jusqu'à la chute à 0 au jour 46, repose sur un ou deux sujets. Le graphe de la table « Log-minus-log plot: ln(-ln S) » montre deux courbes à peu près parallèles, et le test de Grambsch et Therneau du modèle de Cox correspondant ne signale pas d'écart aux risques proportionnels (P = 0,48).

### Rédiger les résultats

« La survie médiane était de 26 jours (IC 95 % 10 à 42) sous traitement standard et de 55 jours (IC 95 % 21 à 79) sous nouveau traitement (12 patients et 10 décès par groupe ; estimation de Kaplan-Meier). Les courbes de survie différaient (test du log-rank, χ² = 7,45, 1 ddl, P = 0,006). Le hazard ratio du traitement standard par rapport au nouveau traitement était de 4,7 (IC 95 % 1,6 à 14,5). »

### Pièges fréquents

- **Ignorer la censure** : exclure les sujets censurés, les compter comme décès ou moyenner les temps observés biaise tous les résultats.
- **Lire la queue de la courbe** : quand il reste peu de sujets à risque, chaque événement fait une grande marche et la courbe devient très imprécise. Montrez les effectifs à risque et l'intervalle de confiance, et ne commentez pas (ou coupez) la partie où il reste moins de 10 à 20 % des sujets.
- **Médiane non atteinte** (« Undefined ») : écrivez « non atteinte » et donnez la borne basse de son intervalle, ou la survie à un temps fixé à l'avance ; ne la remplacez ni par le dernier temps observé ni par une moyenne des temps.
- **Comparer les survies à un instant choisi après coup** (celui où les courbes sont le plus écartées) : c'est un test multiple caché qui gonfle le risque α. Testez les courbes entières, ou un temps fixé dans le protocole.
- **Choisir le test après avoir vu les P** : log-rank ou Gehan se décide avant l'analyse.
- **Courbes qui se croisent** : le log-rank perd sa puissance et un hazard ratio unique n'a plus de sens ; décrivez les courbes et la survie à des temps fixés d'avance.
- **Groupes définis après l'origine** (réponse au traitement, observance) : biais du temps immortel.
- **Comparaisons deux à deux sans correction**, ou test de tendance appliqué à des groupes non ordonnés.
- **Sens du hazard ratio** : c'est toujours le premier jeu de données sur le second ; vérifiez lequel est au numérateur avant de conclure.

---

## Régression de Cox à risques proportionnels

Le modèle de Cox relie le risque instantané de l'événement (le « hazard » h(t)) à plusieurs variables explicatives à la fois, les covariables, sans rien supposer de la forme de la courbe de survie. Chaque coefficient donne un hazard ratio **ajusté** sur les autres covariables. Variance estime les coefficients par maximum de vraisemblance partielle et donne, avec les hazard ratios et leurs intervalles, trois tests globaux, l'AIC, l'indice de concordance de Harrell, un test de l'hypothèse des risques proportionnels sur les résidus de Schoenfeld et la courbe de survie prédite pour un sujet « moyen ». L'analyse appartient à la famille **Courbes et régression** et utilise une table **Variables multiples**.

### Quand l'utiliser

- Estimer l'effet d'un facteur (traitement, exposition) sur la survie en tenant compte d'autres variables : facteurs de confusion dans une étude d'observation, facteurs pronostiques dans un essai.
- Étudier une variable continue (âge, taux d'un marqueur) sans la découper en classes (hazard ratio par unité), ou plusieurs facteurs pronostiques ensemble.
- Avec une seule covariable binaire, le modèle donne le hazard ratio du maximum de vraisemblance et son intervalle ; son test du score est alors le test du log-rank.
- Il ne convient pas quand l'effet d'une variable change nettement au cours du temps (courbes de survie qui se croisent), quand la valeur d'une covariable change pendant le suivi (covariables dépendant du temps, non prises en charge par Variance), ni pour des sujets regroupés (centres, familles).

### Hypothèses et vérifications

- **Risques proportionnels** : le hazard ratio de chaque covariable reste le même pendant tout le suivi. Vérifications dans Variance :
  - l'onglet « Proportional hazards » : test de Grambsch et Therneau pour chaque coefficient et test global ;
  - le graphe de la table de sortie « Scaled Schoenfeld residuals » en fonction du temps : sous l'hypothèse, les points forment une bande horizontale autour de β ; une pente ou une courbure montre un effet qui change avec le temps. Pour mieux la voir, ouvrez l'onglet de cette table, cliquez sur **Analyser ces résultats** et ajustez une courbe avec **Courbe de lissage (spline, LOWESS)** ;
  - pour une covariable catégorielle, l'analyse de Kaplan-Meier des groupes qu'elle définit et sa table « Log-minus-log plot: ln(-ln S) » (courbes à peu près parallèles) ;
  - un test non significatif avec peu d'événements ne prouve pas l'hypothèse. Si elle est fausse pour une covariable, analysez séparément les sous-groupes de cette variable, ou rapportez des effets distincts par période de suivi : Variance ne propose ni strates ni covariables dépendant du temps.
- **Log-linéarité des covariables continues** : chaque unité de plus multiplie le risque par le même facteur (passer de 40 à 50 ans a le même effet que de 60 à 70 ans). Vérification : créez une version de la variable en classes (variable catégorielle), ajustez le modèle avec elle et vérifiez que les hazard ratios des classes progressent régulièrement ; sinon, transformez la variable (logarithme…).
- **Censure non informative** une fois les covariables prises en compte ; **sujets indépendants** (une ligne par sujet) ; **covariables mesurées à l'origine**.
- **Assez d'événements** : comptez au moins une dizaine d'événements par coefficient estimé (chaque niveau d'une variable catégorielle autre que la référence compte pour un). En dessous, les coefficients sont biaisés et leurs intervalles peu fiables.
- **Pas de forte colinéarité** entre covariables (poids et taille, par exemple) : leurs erreurs types explosent. Regardez d'abord les corrélations (**Corrélation**, chapitre 16).

### Pas à pas dans Variance

1. Créez une table **Variables multiples** : une ligne par sujet, une variable de temps (nombres ≥ 0), une variable d'événement (1 = événement, 0 = censure) et les covariables. Une variable texte (M/F) est catégorielle ; une variable numérique est continue, sauf si vous lui donnez le type **Catégorielle** (clic droit sur l'en-tête de la colonne). Le niveau de référence est le premier niveau rencontré en lisant la table de haut en bas (chapitre 16, « Régression linéaire multiple »). Pour suivre l'exemple : données « Étude clinique ».
2. Choisissez **Analyse › Courbes et régression › Régression de Cox à risques proportionnels**.
3. Onglet **Modèle** :
  - « Variable de durée écoulée » : la variable de temps (par défaut, la première variable de la table ; choisissez Time dans l'exemple) ;
  - « Variable d’événement (1 = événement, 0 = censuré) » : la variable d'événement (par défaut, la deuxième ; choisissez Event). elle ne doit contenir que des 1 et des 0 : toute autre valeur, comme un temps négatif, est refusée avec un message (« the event variable must be 1 (event) or 0 (censored)… », « elapsed times cannot be negative ») ;
  - « Covariables » : cases à cocher. Si aucune n'est cochée, Variance prend toutes les variables cochées dans l'onglet « Jeux de données », sauf le temps, l'événement et les variables de type Étiquette ;
  - « Ex aequo » : traitement des temps d'événement égaux, « Efron » (par défaut) ou « Breslow » ;
  - « Termes du modèle » (vide par défaut) : les termes du modèle, un par ligne ou séparés par des virgules : une variable (`Age`), une interaction (`Age*Sex`, `Age*Sex*Dose`) ou une puissance (`Age^2`, `Age^3`) ; les noms s'écrivent comme dans la table, sans tenir compte des majuscules, une espace pouvant s'écrire `_`. Vide : les covariables cochées ci-dessus ; avec des termes, ces cases sont ignorées .
4. Onglet **Comparer** : « Comparer au même modèle sans » (vide par défaut) : les termes à retirer pour obtenir un modèle plus simple, emboîté dans le premier, séparés par des virgules (par exemple `Age*Sex, Age^2`). Les deux modèles sont ajustés sur les mêmes lignes et comparés (voir Calculs).
5. Onglet **Options** : « Niveau de confiance (%) », « Seuil de signification (alpha) » (seuil de la colonne « Proportional? »), « Chiffres significatifs » et « Format des valeurs p ».
6. Onglet **Jeux de données**, puis **OK**. Seules les lignes complètes (temps, événement et toutes les covariables renseignés) sont utilisées ; il en faut au moins une de plus que de coefficients (sinon « not enough complete rows for this model »), avec au moins un événement (sinon « too few subjects or events ») ; sans covariable, le message est « choose at least one covariate ». Variance crée aussi un graphe en marches de la première table de sortie, « Predicted survival (mean covariates) ».

### Calculs

**Modèle.**

```
h(t | x) = h0(t) · exp(β1 x1 + β2 x2 + … + βp xp)
hazard ratio pour une unité de plus de xk = exp(βk)      (autres covariables fixées)
```

h0(t), le risque de base, n'est ni supposé ni estimé pour obtenir les β (modèle semi-paramétrique). Le rapport des risques de deux sujets, exp(β·(x − x')), ne dépend pas de t : c'est l'hypothèse des risques proportionnels. Une variable catégorielle devient une variable indicatrice 0/1 par niveau autre que la référence, nommée « Variable[niveau] » (Sex[F] vaut 1 pour une femme, 0 pour un homme) ; son coefficient compare ce niveau à la référence. Le modèle n'a pas de constante, absorbée dans h0.

**Vraisemblance partielle.** À chaque temps d'événement ti, le sujet qui a l'événement est comparé à ceux qui sont encore à risque, R(ti) (sujets dont le temps est ≥ ti) :

```
L(β) = Π  exp(β·xi) / Σ_{j ∈ R(ti)} exp(β·xj)        (produit sur les événements)
β·x = β1 x1 + … + βp xp
```

Quand d événements (ensemble D) partagent le même temps t, la contribution de ce temps à ln L dépend de l'option « Ex aequo » :

```
S0 = Σ_{j ∈ R(t)} exp(β·xj)         SD = Σ_{i ∈ D} exp(β·xi)
Breslow :  Σ_{i ∈ D} β·xi − d · ln S0
Efron   :  Σ_{i ∈ D} β·xi − Σ_{l = 0 … d−1} ln( S0 − (l/d) · SD )
```

Sans ex aequo, les deux formules coïncident. Avec des ex aequo, la formule d'Efron approche mieux la vraisemblance exacte ; celle de Breslow rapproche un peu les coefficients de 0.

**Estimation.** Variance maximise ln L par la méthode de Newton-Raphson en partant de β = 0 : β ← β + I(β)⁻¹ U(β), où U est le vecteur des dérivées premières de ln L (le score) et I la matrice d'information (opposé des dérivées secondes). Un pas qui ferait baisser ln L est divisé par 2, jusqu'à 20 fois ; le calcul s'arrête quand le gain de ln L devient inférieur à 10⁻¹⁰ et que les coefficients varient de moins de 10⁻⁸, ou après 50 itérations. Le calcul se fait sur les covariables centrées et réduites, puis coefficients et covariance sont ramenés à l'échelle d'origine. La matrice de covariance des coefficients est V = I(β̂)⁻¹ ; une direction où l'information s'annule (coefficient qui tend vers l'infini) reçoit une variance infinie, et une ligne « Warning » le signale. Une covariable constante dans les lignes analysées, ou combinaison linéaire exacte des autres, est refusée avec un message.

**Coefficients et hazard ratios** (méthode de Wald) :

```
SE(βk) = √Vkk          z = βk / SE(βk)          P = 2 · [1 − Φ(|z|)]
IC de βk = βk ± z* · SE(βk)          z* = quantile normal d'ordre (1 + C)/2
HR = e^βk              IC du HR = e^(borne basse) à e^(borne haute)
```

**Tests globaux** de l'hypothèse « tous les βk sont nuls », comparés à la loi du χ² à p ddl (p = nombre de coefficients) :

```
rapport de vraisemblance :  LR = 2 · [ln L(β̂) − ln L(0)]
Wald                     :  W  = β̂ᵀ I(β̂) β̂
score                    :  Sc = U(0)ᵀ I(0)⁻¹ U(0)
```

Avec une seule covariable binaire, le test du score est le test du log-rank : identique en l'absence d'ex aequo, très proche sinon (données « Survie de deux groupes » : 7,499 avec Efron, contre 7,447 pour le log-rank).

**Ajustement.** AIC = −2 ln L(β̂) + 2p. Le C de Harrell est la proportion de paires concordantes parmi les paires comparables : une paire (i, j) est comparable quand le sujet i a eu l'événement et que le temps de j est strictement plus long ; elle est concordante quand i a le prédicteur linéaire β̂·x le plus élevé (le risque prédit le plus fort) ; une égalité de prédicteur compte pour ½. Les paires de temps égaux ne sont pas comparables.

**Résidus de Schoenfeld et test de Grambsch et Therneau.** Pour chaque événement i, au temps ti, le résidu de Schoenfeld de chaque covariable est l'écart entre la valeur du sujet et la moyenne des sujets à risque pondérée par leur risque ; le résidu standardisé y ajoute β̂ :

```
x̄(ti) = Σ_{j ∈ R(ti)} xj · exp(β̂·xj) / Σ_{j ∈ R(ti)} exp(β̂·xj)
ri    = xi − x̄(ti)                    résidu brut (p valeurs)
rsi   = β̂ + d · V · ri                résidu standardisé (d = nombre d'événements)
```

Avec « Breslow », les événements simultanés partagent la même moyenne x̄(ti). Avec « Efron », la moyenne attendue de m événements simultanés est la moyenne des m moyennes de l'approximation d'Efron, où les poids des sujets ex aequo sont réduits de r/m (r = 0 … m − 1) : la somme des résidus bruts vaut alors 0, comme le score au maximum de la vraisemblance. Sous l'hypothèse des risques proportionnels, la composante k de rsi fluctue autour de βk ; son graphe en fonction du temps montre comment l'effet βk(t) varie. Le test utilise le rang des temps d'événement, gi = 1, 2, …, d (rang moyen pour des temps égaux), centré (g̃i = gi − ḡ) :

```
u          = Σi g̃i · ri                                (p valeurs)
χ²k        = d · (V u)k² / ( Vkk · Σi g̃i² )            1 ddl, pour chaque coefficient
χ² global  = d · uᵀ V u / Σi g̃i²                        p ddl
« Correlation with time » = corrélation de Pearson entre la composante k des rsi et gi
```

C'est la forme classique du test de Grambsch et Therneau (1994) avec la transformation « rang du temps » ; certains logiciels récents utilisent une variante plus exacte, d'où de petites différences.

**Survie prédite.** Le risque cumulé de base est estimé par la formule de Breslow (quelle que soit l'option « Ex aequo »), puis la survie est calculée pour un sujet dont chaque covariable vaut sa moyenne x̄ :

```
H0(t)     = Σ_{ti ≤ t} di / Σ_{j ∈ R(ti)} exp(β̂·xj)
S(t | x̄)  = exp( −H0(t) · exp(β̂·x̄) )            affichée en %
```

**Termes et comparaison de modèles.** Les termes s'écrivent comme pour la régression linéaire multiple (chapitre « Corrélation et régression »), sans constante. La comparaison avec le modèle privé des termes indiqués utilise le test du rapport de vraisemblance partielle : χ² = 2 (lnL_complet − lnL_simple), à autant de ddl que de coefficients retirés, et les AIC (AIC = −2 lnL + 2k) des deux modèles, avec la probabilité du meilleur modèle (poids d'Akaike). Sans aucun terme restant, le modèle simple est le modèle nul : la comparaison redonne le test global « Partial likelihood ratio test ».

### Lire les résultats

- Onglet « Parameter estimates » : une ligne par coefficient (nom de la variable, ou « Variable[niveau] ») ; colonnes « β » (logarithme du hazard ratio), « Std. Error », « 95% CI » (de β), « |z| » et « P value » (test de Wald de l'hypothèse βk = 0).
- Onglet « Hazard ratios » : « Hazard ratio » (e^β) et son « 95% CI ». Pour une variable continue, c'est le rapport des risques instantanés pour une unité de plus, les autres covariables restant égales ; pour k unités, prenez e^(k·β), et de même pour les bornes. Pour un niveau d'une variable catégorielle, c'est le rapport des risques de ce niveau à ceux du niveau de référence.
- Onglet « Model tests » : « Partial likelihood ratio test », « Wald test » et « Score (logrank) test » (colonnes « Statistic », « DF », « P value ») testent l'ensemble des covariables. Ils concordent quand les événements sont nombreux ; s'ils divergent, préférez le rapport de vraisemblance. Sous « Goodness of fit » : « Partial log likelihood », `-2*Log likelihood`, « AIC » (pour comparer des modèles ajustés sur les mêmes sujets : le plus petit est préférable), « Harrell's C (concordance) » (0,5 : pas mieux que le hasard ; 1 : sujets parfaitement classés selon leur risque) et « Subjects / events ».
- Onglet « Proportional hazards » (au moins trois événements) : sous « Test of the scaled Schoenfeld residuals (Grambsch-Therneau, rank of time) », une ligne par coefficient puis « Global test » ; colonnes « Correlation with time », « Chi-square », « P value » et « Proportional? » (« Yes » si P ≥ α, le seuil de l'onglet Options ; « No » sinon).
- Tables de sortie : « Scaled Schoenfeld residuals » et « Schoenfeld residuals » (en X le temps de chaque événement, une colonne par coefficient) ; « Forest plot (hazard ratios) » (« Hazard ratio », « Lower limit », « Upper limit »), qui se trace avec **Tracer ces résultats** en forest plot sur un axe logarithmique ; « Predicted survival (mean covariates) », la survie prédite (en %) pour le sujet moyen, première table de sortie et graphe créé avec l'analyse.

- Onglet « Comparison of models » (onglet Compare rempli) : « Simpler model » (« without » suivi des termes retirés), « Test », puis « Chi-square » et « df », « P value », « Preferred model (alpha = 0.05) » (le modèle complet si P < 0,05, sinon le modèle simple), « AIC (simpler model) », « AIC (full model) » et « Probability the full model is better (%) ».

Le dernier onglet, « Résumé des résultats », énonce en phrases le test du rapport de vraisemblance partielle (le modèle prédit-il la survie mieux qu'aucune covariable ?), le C de Harrell, puis le rapport des risques de chaque covariable avec son intervalle de confiance et sa valeur P, et la comparaison avec le modèle emboîté, si elle est demandée.

### Exemple travaillé

Données « Étude clinique » : Time (temps de suivi) et Event de 40 sujets, avec 30 événements et 10 censures ; covariables Age (années) et Sex (M ou F ; référence M, valeur de la première ligne). Options : « Variable de durée écoulée » = Time, « Variable d’événement (1 = événement, 0 = censuré) » = Event, « Covariables » = Age et Sex, « Ex aequo » = Efron. Variance affiche :

```
Parameter estimates   β         Std. Error   95% CI               |z|      P value
Age                   0.1199    0.02745      0.06608 to 0.1737    4.367    <0.0001
Sex[F]                -0.3825   0.4074       -1.181 to 0.416      0.9389   0.3478

Hazard ratios         Hazard ratio   95% CI
Age                   1.127          1.068 to 1.19
Sex[F]                0.6821         0.307 to 1.516

Model tests                      Statistic   DF   P value
Partial likelihood ratio test    24.92       2    <0.0001
Wald test                        19.68       2    <0.0001
Score (logrank) test             23.15       2    <0.0001
Goodness of fit
Partial log likelihood           -70.43
-2*Log likelihood                140.9
AIC                              144.9
Harrell's C (concordance)        0.7838
Subjects / events                40 / 30

Proportional hazards   Correlation with time   Chi-square   P value   Proportional?
Age                    0.0108                  0.003761     0.9511    Yes
Sex[F]                 -0.1766                 0.9193       0.3377    Yes
Global test                                    0.92         0.6313    Yes
```

Vérification à la main :

```
HR (Age)       = e^0,11989 = 1,1274
IC 95 %        = e^(0,11989 ± 1,96 × 0,027453) = e^0,06608 à e^0,17369 = 1,0683 à 1,1897
z              = 0,11989 / 0,027453 = 4,367             P = 1,3 × 10⁻⁵
par décennie   = e^(10 × 0,11989) = 3,32                IC 95 % : e^0,6608 à e^1,7369 = 1,94 à 5,68
ln L(0)        = −82,895 (tous les β nuls)              ln L(β̂) = −70,433
LR             = 2 × (−70,433 + 82,895) = 24,92         2 ddl, P = 3,9 × 10⁻⁶
AIC            = 140,867 + 2 × 2 = 144,87
C de Harrell   = 464 paires concordantes (égalités comptées ½) / 592 paires comparables = 0,7838
```

Interprétation. À sexe égal, chaque année d'âge multiplie le risque instantané d'événement par 1,127 (IC 95 % 1,068 à 1,190), soit par 3,3 par décennie (IC 1,9 à 5,7). À âge égal, le hazard ratio des femmes par rapport aux hommes vaut 0,68, mais son intervalle (0,31 à 1,52) va d'un risque divisé par trois à un risque augmenté de moitié : les données ne permettent pas de conclure sur le sexe. Les trois tests globaux concordent. Aucun écart aux risques proportionnels n'est détecté (P global = 0,63) ; les résidus standardisés de Age, centrés sur 0,12, ne montrent aucune tendance avec le temps (corrélation 0,003). Avec 30 événements, cela ne prouve pas que l'hypothèse soit exacte. Avec « Ex aequo » = Breslow, les résultats changent peu (β de Age 0,1183, HR 1,126 ; HR de Sex[F] 0,672 ; LR 24,44). Remarquez enfin que les 10 sujets censurés de cet exemple fictif sont tous des femmes : dans une vraie étude, il faudrait en comprendre la raison avant d'admettre que la censure est non informative.

### Rédiger les résultats

« Dans un modèle de Cox incluant l'âge et le sexe (40 sujets, 30 événements ; ex aequo traités par la méthode d'Efron), le risque d'événement augmentait avec l'âge : hazard ratio 1,13 par année (IC 95 % 1,07 à 1,19 ; P < 0,0001), soit 3,3 par décennie (IC 95 % 1,9 à 5,7). Le hazard ratio des femmes par rapport aux hommes était de 0,68 (IC 95 % 0,31 à 1,52 ; P = 0,35). Le test de Grambsch et Therneau ne mettait pas en évidence d'écart à l'hypothèse des risques proportionnels (P global = 0,63). »

### Pièges fréquents

- **Trop de covariables pour trop peu d'événements** (une dizaine d'événements par coefficient). Choisissez les covariables avant l'analyse, d'après la question et les connaissances du domaine, plutôt que par sélection pas à pas sur les P.
- **Hazard ratio mal lu** : c'est un rapport de risques instantanés, pas un rapport de probabilités de décès ni de survies médianes.
- **Unité des covariables continues** : le hazard ratio dépend de l'unité. Avec les cinq covariables de l'exemple (Age, Weight, Height, Sex, Response), celui de Height est donné par mètre : 0,044, IC de 2,6 × 10⁻⁷ à 7 254. Exprimez-le pour un écart utile (10 cm), et notez que Height et Weight, très corrélées (r = 0,86), se disputent le même effet.
- **Codes numériques traités comme continus** : un stade codé 1, 2, 3 est une variable continue pour Variance ; donnez-lui le type Categorical si les écarts entre codes n'ont pas de sens.
- **Niveau de référence** : c'est le premier niveau rencontré dans la table ; vérifiez lequel est au dénominateur des hazard ratios.
- **Vraisemblance monotone** : si un niveau d'une variable n'a aucun événement, ou si tous les événements d'un groupe précèdent ceux de l'autre, β part vers l'infini : coefficient et erreur type énormes, IC « 0 to ??? », P de Wald proche de 1. Variance ajoute alors une ligne « Warning » à l'onglet « Parameter estimates » (« the coefficient may be infinite (monotone likelihood) »), comme quand la vraisemblance n'a pas convergé. Le test du rapport de vraisemblance reste utilisable ; regroupez les niveaux ou décrivez simplement les données.
- **Risques proportionnels non vérifiés**, ou jugés vérifiés sur un seul test non significatif.
- **Covariables mesurées après l'origine** (réponse au traitement, traitement reçu plus tard) : le modèle ne sait pas qu'elles dépendent du temps et leur effet est biaisé.
- **Courbe « Predicted survival (mean covariates) »** : c'est la survie d'un sujet moyen qui n'existe pas (Sex[F] = 0,5 par exemple), pas la survie moyenne de l'échantillon.
- **C de Harrell optimiste** : il est calculé sur les données qui ont servi à ajuster le modèle ; un modèle pronostique doit être validé sur d'autres données.

---

## Références

Ouvrages :

- Kleinbaum DG, Klein M. *Survival Analysis: A Self-Learning Text*, 3e éd. Springer, 2012.
- Collett D. *Modelling Survival Data in Medical Research*, 3e éd. Chapman & Hall/CRC, 2015.
- Machin D, Cheung YB, Parmar MKB. *Survival Analysis: A Practical Approach*, 2e éd. Wiley, 2006.
- Kalbfleisch JD, Prentice RL. *The Statistical Analysis of Failure Time Data*, 2e éd. Wiley, 2002.
- Therneau TM, Grambsch PM. *Modeling Survival Data: Extending the Cox Model*. Springer, 2000.
- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.

Articles :

- Greenwood M. The natural duration of cancer. *Reports on Public Health and Medical Subjects* 1926;33:1-26.
- Kaplan EL, Meier P. Nonparametric estimation from incomplete observations. *Journal of the American Statistical Association* 1958;53:457-481.
- Gehan EA. A generalized Wilcoxon test for comparing arbitrarily singly-censored samples. *Biometrika* 1965;52:203-223.
- Mantel N. Evaluation of survival data and two new rank order statistics arising in its consideration. *Cancer Chemotherapy Reports* 1966;50:163-170.
- Breslow N. A generalized Kruskal-Wallis test for comparing K samples subject to unequal patterns of censorship. *Biometrika* 1970;57:579-594.
- Cox DR. Regression models and life-tables. *Journal of the Royal Statistical Society B* 1972;34:187-220.
- Peto R, Peto J. Asymptotically efficient rank invariant test procedures. *Journal of the Royal Statistical Society A* 1972;135:185-207.
- Breslow NE. Covariance analysis of censored survival data. *Biometrics* 1974;30:89-99.
- Efron B. The efficiency of Cox's likelihood function for censored data. *Journal of the American Statistical Association* 1977;72:557-565.
- Brookmeyer R, Crowley J. A confidence interval for the median survival time. *Biometrics* 1982;38:29-41.
- Schoenfeld D. Partial residuals for the proportional hazards regression model. *Biometrika* 1982;69:239-241.
- Grambsch PM, Therneau TM. Proportional hazards tests and diagnostics based on weighted residuals. *Biometrika* 1994;81:515-526.
- Peduzzi P, Concato J, Feinstein AR, Holford TR. Importance of events per independent variable in proportional hazards regression analysis. II. Accuracy and precision of regression estimates. *Journal of Clinical Epidemiology* 1995;48:1503-1510.
- Harrell FE, Lee KL, Mark DB. Multivariable prognostic models: issues in developing models, evaluating assumptions and adequacy, and measuring and reducing errors. *Statistics in Medicine* 1996;15:361-387.
- Pocock SJ, Clayton TC, Altman DG. Survival plots of time-to-event outcomes in clinical trials: good practice and pitfalls. *Lancet* 2002;359:1686-1689.
