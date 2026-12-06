# Accord entre évaluateurs et fiabilité

Quand un diagnostic, un grade ou un score dépend du jugement d'une personne, un même sujet
peut recevoir des notes différentes selon l'évaluateur, ou selon le moment pour un même
évaluateur. Ce chapitre présente les analyses qui mesurent jusqu'où des évaluateurs
s'accordent au-delà de ce que donnerait le seul hasard : **Cohen's Kappa (Two Raters)** pour
deux évaluateurs qui classent des sujets dans des catégories, et **Fleiss' Kappa (Several
Raters)** quand chaque sujet est classé par davantage d'évaluateurs. L'accord entre deux
méthodes de mesure quantitatives (analyse de Bland-Altman) est traité au chapitre 19 ; la
comparaison de deux proportions appariées (test de McNemar), au chapitre 15. Les notions
générales (intervalle de confiance, valeur P) sont exposées au chapitre 10. Les exemples
utilisent les données d'exemple de la fenêtre Démarrer ; les valeurs indiquées ont été
recalculées avec le code de Variance.

---

## Cohen's Kappa (Two Raters)

Deux anatomopathologistes gradent les mêmes biopsies, deux radiologues lisent les mêmes
images, un clinicien classe deux fois les mêmes patients à un mois d'intervalle. La
proportion de sujets qui reçoivent la même note surestime l'accord : deux évaluateurs qui
répondraient au hasard tomberaient d'accord sur une partie des sujets, d'autant plus souvent
qu'une catégorie est fréquente. Le **kappa de Cohen** retire cette part de hasard : il compare
l'accord observé po à l'accord pe attendu d'après la fréquence de chaque catégorie chez chaque
évaluateur. κ = 1 pour un accord parfait, κ = 0 pour un accord qui ne fait pas mieux que le
hasard, κ < 0 pour un accord pire que le hasard.

Quand les catégories sont **ordonnées** (grades, stades, échelle de gravité), un désaccord
d'un grade est moins grave qu'un désaccord de trois. Le **kappa pondéré** accorde un crédit
partiel aux désaccords proches : les poids linéaires diminuent en proportion de l'écart entre
catégories, les poids quadratiques en proportion de son carré.

### Quand l'utiliser

- Deux évaluateurs (deux observateurs, deux méthodes de classement, ou un même évaluateur à
  deux moments) rangent chaque sujet dans **une des mêmes catégories**, nominales (type de
  lésion) ou ordinales (grade 1 à 4).
- Kappa pondéré : catégories ordonnées, quand un désaccord proche compte moins qu'un
  désaccord lointain.
- Pas pour des mesures sur une échelle continue : utilisez la corrélation intraclasse, ou
  l'analyse de Bland-Altman pour deux méthodes (chapitre 19).
- Pas pour comparer les proportions de positifs des deux évaluateurs (déclarent-ils autant de
  sujets positifs ?) : c'est le test de McNemar (chapitre 15).
- Pas pour plus de deux évaluateurs : le kappa de Cohen compare une paire d'évaluateurs à la
  fois ; utilisez **Fleiss' Kappa (Several Raters)**, plus bas.

### Hypothèses et vérifications

- **Chaque sujet est noté une fois par chaque évaluateur**, les deux notes étant données
  indépendamment : un évaluateur qui voit la note de l'autre gonfle l'accord.
- **Sujets indépendants** : une ligne de l'expérience par sujet, et non plusieurs lames d'un
  même patient comptées comme des sujets différents.
- **Les mêmes catégories, dans le même ordre**, en lignes et en colonnes, exclusives et
  couvrant tous les cas. Avec un kappa pondéré, l'ordre des lignes définit l'écart entre
  catégories.
- **Le kappa dépend de la fréquence des catégories** (Feinstein et Cicchetti, 1990) : avec une
  catégorie très fréquente, l'accord attendu par hasard est élevé et le kappa peut être bas
  alors que les évaluateurs s'accordent sur la plupart des sujets ; il dépend aussi du nombre
  de catégories. Donnez toujours la table, l'accord observé et l'accord attendu à côté du
  kappa ; le kappa maximal permis par les marges montre la part du désaccord qui vient
  d'évaluateurs utilisant les catégories avec des fréquences différentes.
- **Erreurs types de grands échantillons** : avec peu de sujets (moins d'une trentaine) ou
  beaucoup de cellules vides, l'intervalle de confiance et le test ne sont qu'approchés.

### Pas à pas dans Variance

1. Créez une table **Contingency** avec autant de colonnes que de lignes : les lignes sont les
   catégories données par le premier évaluateur, les colonnes les mêmes catégories, dans le
   même ordre, données par le second. Chaque cellule compte les sujets qui ont reçu ce couple
   de notes, si bien que la diagonale contient les accords.
2. Choisissez **Analyse › Comparer des groupes › Kappa de Cohen (deux évaluateurs)**.
3. Onglet **Options** :
   - « Weights » : « None: only identical ratings count as agreement » (par défaut),
     « Linear: credit decreases with the distance between categories » ou « Quadratic: credit
     decreases with the squared distance between categories » ;
   - « Confidence level (%) » (95 par défaut) : niveau de l'intervalle de confiance du kappa ;
   - « Significant digits » et « P value format ».
4. Onglet **Data sets**, puis **OK**. Une ligne dont un effectif manque est écartée ; si la
   table n'est plus carrée, l'analyse s'arrête (« kappa needs a square table… »). Si les deux
   évaluateurs n'ont utilisé qu'une seule catégorie, l'accord attendu par hasard vaut 1 et le
   kappa n'est pas défini : l'analyse s'arrête avec un message.

### Calculs

Pour une table de k catégories et n sujets (nij sujets notés i par le premier évaluateur et j
par le second), Variance applique les formules de Fleiss, Cohen et Everitt (1969) :

```
proportions      pij = nij / n ;   marges des lignes pi. ;   marges des colonnes p.j
poids            wij = 1 si i = j, sinon
                   0                          « None »
                   1 − |i − j| / (k − 1)      « Linear »
                   1 − (i − j)² / (k − 1)²    « Quadratic »
accord observé              po = Σ wij pij
accord attendu par hasard   pe = Σ wij pi. p.j
kappa                       κ = (po − pe) / (1 − pe)

poids moyens     w̄i. = Σj p.j wij ;   w̄.j = Σi pi. wij
erreur type      ES  = √{ [ Σ pij (wij − (w̄i. + w̄.j)(1 − κ))² − (κ − pe (1 − κ))² ] / [ n (1 − pe)² ] }
intervalle       κ ± z · ES      (z = 1,96 pour 95 %)
ES si κ = 0      ES0 = √{ [ Σ pi. p.j (wij − (w̄i. + w̄.j))² − pe² ] / [ n (1 − pe)² ] }
test             z = κ / ES0, P bilatéral d'après la loi normale
kappa maximal    κmax = (Σ min(pi., p.i) − pe) / (1 − pe)      (sans pondération)
```

Sans pondération, ces formules donnent le kappa de Cohen (1960) ; po est alors la proportion
de sujets sur la diagonale. L'intervalle utilise l'erreur type de κ, le test l'erreur type
sous κ = 0 : les deux diffèrent, si bien qu'un test peut être significatif alors que
l'intervalle approche 0, ou l'inverse. Le kappa pondéré quadratique est proche du coefficient
de corrélation intraclasse des mêmes notes codées de 1 à k (Fleiss et Cohen, 1973).

La ligne « Strength of agreement » situe le kappa sur l'échelle proposée par Landis et Koch
(1977) : sous 0 médiocre (« Poor »), de 0 à 0,20 léger (« Slight »), de 0,21 à 0,40 passable
(« Fair »), de 0,41 à 0,60 modéré (« Moderate »), de 0,61 à 0,80 important (« Substantial »),
de 0,81 à 1 presque parfait (« Almost perfect »). Ces bornes sont conventionnelles : ce ne sont
ni un test ni une norme de qualité, et l'accord nécessaire dépend de l'usage des notes.

### Lire les résultats

- Onglet « Kappa » (colonne « Value ») : « Input table » ; « Weights » (None, Linear ou
  Quadratic) ;
  - « Agreement » : « Observed agreement » po, « Agreement expected by chance » pe, « Kappa »,
    « Standard error », « 95% CI of kappa » (le pourcentage suit le niveau de confiance),
    « Maximum kappa allowed by the margins » (sans pondération seulement) et « Strength of
    agreement (Landis and Koch, 1977) » ;
  - « Test of kappa = 0 » : « Standard error if kappa = 0 », « z », « P value (two-tailed) »,
    « Significance code » ;
  - « Sample size » : « Number of subjects » (somme de la table) et « Number of categories ».
- Onglet « Narrative results » : l'accord observé et attendu, le kappa avec son intervalle et
  la conclusion du test, en phrases.

### Exemple travaillé

Exemple « Two raters grading the same biopsies (kappa) » de la table **Contingency** : deux
anatomopathologistes, A et B, ont gradé les mêmes 120 biopsies du grade 1 au grade 4.

```
             B: Grade 1   B: Grade 2   B: Grade 3   B: Grade 4   Total
A: Grade 1       21            4            1            0          26
A: Grade 2        5           24            6            1          36
A: Grade 3        1            5           19            4          29
A: Grade 4        0            1            3           25          29
Total            27           34           29           30         120
```

Avec les options par défaut (sans pondération), Variance affiche :

```
Kappa                                           Value
Weights                                         None
Observed agreement                              0.7417
Agreement expected by chance                    0.2526
Kappa                                           0.6544
Standard error                                  0.05366
95% CI of kappa                                 0.5492 to 0.7595
Maximum kappa allowed by the margins            0.9777
Strength of agreement (Landis and Koch, 1977)   Substantial
Standard error if kappa = 0                     0.05286
z                                               12.38
P value (two-tailed)                            <0.0001
Number of subjects                              120
Number of categories                            4
```

**À la main :**

```
po = (21 + 24 + 19 + 25) / 120 = 89 / 120 = 0,7417
pe = (26 × 27 + 36 × 34 + 29 × 29 + 29 × 30) / 120² = 3637 / 14 400 = 0,2526
κ  = (0,7417 − 0,2526) / (1 − 0,2526) = 0,4891 / 0,7474 = 0,6544
κmax : Σ min(pi., p.i) = (26 + 34 + 29 + 29) / 120 = 0,9833 → (0,9833 − 0,2526) / 0,7474 = 0,9777
```

Avec la pondération « Linear », l'accord observé devient 0,9028 et l'accord attendu par
hasard 0,5951 : kappa = 0.7599 (IC 95 % 0.6785 to 0.8412). Avec « Quadratic » : 0,9602 et
0,7371, kappa = 0.8486 (IC 95 % 0.7833 to 0.9139).

**Interprétation.** Les anatomopathologistes ont donné le même grade à 74 % des biopsies, là
où le hasard en donnerait 25 % : kappa = 0,65, un accord important sur l'échelle de Landis et
Koch, estimé entre 0,55 et 0,76. Les deux anatomopathologistes utilisent les quatre grades
avec des fréquences voisines (kappa maximal 0,98) : les désaccords ne viennent pas d'habitudes
différentes mais de biopsies gradées autrement. La plupart portent sur un seul grade d'écart,
d'où des kappas pondérés plus élevés.

### Rédiger les résultats

« Deux anatomopathologistes ont gradé indépendamment 120 biopsies sur une échelle de quatre
grades. Ils ont donné le même grade à 89 biopsies (74,2 %, contre 25,3 % attendus par
hasard) ; le kappa de Cohen valait 0,65 (IC 95 % 0,55 à 0,76). Avec une pondération
linéaire, le kappa pondéré valait 0,76 (IC 95 % 0,68 à 0,84). »

### Pièges fréquents

- **Ne donner que le pourcentage d'accord**, qui compte les accords dus au hasard, ou **que le
  kappa**, qui dépend de la fréquence des catégories : donnez la table, po, pe et le kappa.
- **Comparer les kappas d'études** dont les catégories, le nombre de catégories ou les
  fréquences diffèrent : le kappa n'est pas une propriété des seuls évaluateurs.
- **Pondérer des catégories nominales** : les poids dépendent alors de l'ordre arbitraire des
  lignes.
- **Choisir la pondération après avoir vu les résultats** : les poids quadratiques donnent des
  valeurs plus fortes que les poids linéaires ; décidez dans le protocole.
- **Prendre les libellés de Landis et Koch pour un test** ou pour un seuil validé.
- **Se contenter du test de κ = 0** : montrer que les évaluateurs s'accordent plus que par
  hasard est une exigence faible ; l'intervalle de confiance dit si l'accord est suffisant.
- **Saisir une ligne par sujet** : la table compte les sujets par couple de notes ; des notes
  relevées sujet par sujet doivent d'abord être dénombrées.

---

## Fleiss' Kappa (Several Raters)

Quatre radiologues lisent les mêmes radiographies thoraciques, six psychiatres posent un
diagnostic sur les mêmes patients, un jury d'examinateurs classe les mêmes lésions. Le
**kappa de Fleiss** étend l'idée du kappa de Cohen à un nombre quelconque d'évaluateurs : pour
chaque sujet, il compte les paires de notes concordantes, fait la moyenne de cette proportion
sur les sujets (accord observé P̄) et la compare à l'accord P̄e attendu par hasard d'après la
fréquence globale de chaque catégorie. κ = 1 pour un accord parfait, κ = 0 pour un accord qui
ne fait pas mieux que le hasard. Les évaluateurs n'ont pas besoin d'être les mêmes personnes
pour tous les sujets : seul compte le nombre de notes dans chaque catégorie, à condition que
chaque sujet soit noté le même nombre de fois (Fleiss, 1971).

Un **kappa par catégorie** (cette catégorie contre toutes les autres) montre sur quelles
catégories les évaluateurs s'accordent et sur lesquelles ils hésitent.

### Quand l'utiliser

- Deux évaluateurs ou plus rangent chaque sujet dans **une des mêmes catégories**, nominales
  (diagnostic, type de lésion) ; chaque sujet est noté par le même nombre d'évaluateurs.
- Pas quand l'ordre des catégories compte (grades, échelle de gravité) : le kappa de Fleiss
  compte un désaccord d'un grade comme un désaccord de trois. Avec deux évaluateurs, utilisez
  le kappa de Cohen pondéré ; pour des scores, la corrélation intraclasse.
- Pas pour des mesures sur une échelle continue (chapitre 19 pour deux méthodes).
- Avec deux évaluateurs qui notent tous les sujets, on préfère en général le kappa de Cohen :
  le kappa de Fleiss de deux évaluateurs est le pi de Scott (Scott, 1955), qui met en commun
  les fréquences des deux évaluateurs au lieu d'utiliser celles de chacun.

### Hypothèses et vérifications

- **Chaque sujet est noté par le même nombre d'évaluateurs**, indépendamment : un évaluateur
  qui connaît les notes des autres gonfle l'accord.
- **Sujets indépendants** : une ligne par sujet.
- **Les mêmes catégories pour tous les évaluateurs**, exclusives et couvrant tous les cas.
  L'orthographe compte : « Normal » et « normal » sont deux catégories différentes.
- **Le kappa dépend de la fréquence des catégories**, comme le kappa de Cohen : une catégorie
  très fréquente élève l'accord attendu par hasard et abaisse le kappa.
- **Erreurs types de grands échantillons**, calculées sous κ = 0 (Fleiss, Nee et Landis,
  1979). Elles conviennent au test de κ = 0 ; Variance les utilise aussi pour l'intervalle de
  confiance, qui n'est donc qu'approché quand le kappa est loin de 0.

### Pas à pas dans Variance

1. Créez une table **Multivariable** : une ligne par sujet, une variable (colonne) par
   évaluateur. Chaque cellule contient la catégorie donnée par cet évaluateur, en texte
   (Normal, Pneumonia…) ou en nombre (un grade) ; chaque valeur distincte est une catégorie.
   Une colonne d'identifiants des sujets doit avoir le type Label (chapitre 03) : elle est
   alors ignorée.
2. Choisissez **Analyse › Comparer des groupes › Kappa de Fleiss (plusieurs évaluateurs)**.
3. Onglet **Options** : « Confidence level (%) » (95 par défaut), niveau de l'intervalle de
   confiance du kappa ; « Significant digits » et « P value format ».
4. Onglet **Data sets** : cochez les variables des évaluateurs (toutes par défaut), puis
   **OK**. Un sujet dont une note manque est écarté et compté dans « Subjects left out (a
   rating is missing) ». Avec moins de deux évaluateurs, ou si toutes les notes tombent dans
   la même catégorie, l'analyse s'arrête avec un message.

Les catégories sont présentées dans l'ordre des niveaux des variables (chapitre 03), ou dans
l'ordre numérique quand ce sont toutes des nombres.

### Calculs

Pour N sujets notés chacun m fois et k catégories (nij évaluateurs rangent le sujet i dans la
catégorie j), Variance applique les formules de Fleiss (1971) et, pour les erreurs types,
celles de Fleiss, Nee et Landis (1979) :

```
accord du sujet i               Pi = (Σj nij² − m) / [m (m − 1)]
accord observé                  P̄ = (1 / N) Σ Pi
proportion de la catégorie j    pj = Σi nij / (N m) ;   qj = 1 − pj
accord attendu par hasard       P̄e = Σ pj²
kappa                           κ = (P̄ − P̄e) / (1 − P̄e)

ES si κ = 0      ES0 = √{ 2 [ (Σ pj qj)² − Σ pj qj (qj − pj) ] / [ (Σ pj qj)² N m (m − 1) ] }
test             z = κ / ES0, P bilatéral d'après la loi normale
intervalle       κ ± z · ES0      (z = 1,96 pour 95 %)

kappa de la catégorie j   κj = 1 − Σi nij (m − nij) / [N m (m − 1) pj qj]
son ES si κj = 0          ESj = √{ 2 / [N m (m − 1)] } ;   zj = κj / ESj
```

Pi est la proportion de paires concordantes parmi les m (m − 1) paires ordonnées de notes du
sujet i. Le kappa d'une catégorie est le kappa de Fleiss des notes ramenées à deux
catégories, celle-ci et toutes les autres. La ligne « Strength of agreement » utilise
l'échelle de Landis et Koch (1977) décrite pour le kappa de Cohen.

### Lire les résultats

- Onglet « Kappa » (colonne « Value ») : « Input table » ;
  - « Agreement » : « Observed agreement » P̄, « Agreement expected by chance » P̄e,
    « Kappa », « 95% CI of kappa » (le pourcentage suit le niveau de confiance) et « Strength
    of agreement (Landis and Koch, 1977) » ;
  - « Test of kappa = 0 » : « Standard error if kappa = 0 », « z », « P value (two-tailed) »,
    « Significance code » ;
  - « Sample size » : « Number of subjects » (notés par tous les évaluateurs), « Subjects
    left out (a rating is missing) », « Number of raters » et « Number of categories ».
- Onglet « Each category » : une ligne par catégorie, avec « Proportion of ratings » pj,
  « Kappa » κj, « Standard error if kappa = 0 », « z », « P value (two-tailed) » et
  « Significance code ».
- Onglet « Narrative results » : l'accord observé et attendu, le kappa avec son intervalle,
  la conclusion du test et les catégories sur lesquelles les évaluateurs s'accordent le plus
  et le moins.

### Exemple travaillé

Exemple « Four radiologists reading the same chest X-rays (Fleiss' kappa) » de la table
**Multivariable** : quatre radiologues ont classé les mêmes 20 radiographies thoraciques en
Normal (normale), Pneumonia (pneumopathie) ou Other finding (autre anomalie). La table
commence ainsi :

```
           Radiologist 1   Radiologist 2   Radiologist 3   Radiologist 4
X-ray 1    Normal          Normal          Normal          Normal
X-ray 2    Normal          Normal          Normal          Normal
X-ray 3    Normal          Normal          Pneumonia       Normal
X-ray 4    Pneumonia       Pneumonia       Pneumonia       Pneumonia
X-ray 5    Pneumonia       Other finding   Pneumonia       Pneumonia
…
```

Avec les options par défaut, Variance affiche :

```
Kappa                                           Value
Observed agreement                              0.6583
Agreement expected by chance                    0.3478
Kappa                                           0.4761
95% CI of kappa                                 0.3478 to 0.6044
Strength of agreement (Landis and Koch, 1977)   Moderate
Standard error if kappa = 0                     0.06546
z                                               7.273
P value (two-tailed)                            <0.0001
Number of subjects                              20
Subjects left out (a rating is missing)         0
Number of raters                                4
Number of categories                            3

Each category    Proportion of ratings   Kappa    Standard error if kappa = 0   z       P value (two-tailed)
Normal           0.4                     0.5486   0.09129                       6.01    <0.0001
Pneumonia        0.3625                  0.4771   0.09129                       5.227   <0.0001
Other finding    0.2375                  0.3788   0.09129                       4.149   <0.0001
```

**À la main.** Nombre de radiologues qui ont choisi chaque catégorie (N = Normal,
P = Pneumonia, O = Other finding) et accord Pi = (Σ nij² − 4) / 12 de chaque radiographie :

```
X-ray   N  P  O   Pi         X-ray   N  P  O   Pi
  1     4  0  0   1            11    0  4  0   1
  2     4  0  0   1            12    1  1  2   0,1667
  3     3  1  0   0,5          13    3  0  1   0,5
  4     0  4  0   1            14    0  2  2   0,3333
  5     0  3  1   0,5          15    4  0  0   1
  6     1  3  0   0,5          16    0  4  0   1
  7     0  0  4   1            17    1  0  3   0,5
  8     0  1  3   0,5          18    3  1  0   0,5
  9     2  2  0   0,3333       19    0  3  1   0,5
 10     4  0  0   1            20    2  0  2   0,3333
Total : N 32, P 29, O 19 (80 notes)
```

```
P̄  = (8 × 1 + 8 × 0,5 + 3 × 0,3333 + 0,1667) / 20 = 13,1667 / 20 = 0,6583
pj = 32 / 80 = 0,4 ;   29 / 80 = 0,3625 ;   19 / 80 = 0,2375
P̄e = 0,4² + 0,3625² + 0,2375² = 0,16 + 0,1314 + 0,0564 = 0,3478
κ  = (0,6583 − 0,3478) / (1 − 0,3478) = 0,3105 / 0,6522 = 0,4761
κ(Normal) = 1 − Σ nij (4 − nij) / (20 × 4 × 3 × 0,4 × 0,6) = 1 − 26 / 57,6 = 0,5486
```

**Interprétation.** Deux lectures d'une même radiographie par deux radiologues différents
concordent dans 66 % des cas, là où le hasard en donnerait 35 % : kappa = 0,48, un accord
modéré, estimé entre 0,35 et 0,60. Les radiologues s'accordent le mieux sur les radiographies
normales (κ = 0,55) et le moins sur « Other finding » (κ = 0,38), une catégorie plus floue :
la définir plus précisément serait la première chose à faire pour améliorer l'accord.

### Rédiger les résultats

« Quatre radiologues ont classé indépendamment 20 radiographies thoraciques en normale,
pneumopathie ou autre anomalie. Le kappa de Fleiss valait 0,48 (IC 95 % 0,35 à 0,60 ;
z = 7,27, P < 0,0001) ; le kappa de chaque catégorie allait de 0,38 (autre anomalie) à 0,55
(normale). »

### Pièges fréquents

- **Prendre le kappa de Fleiss pour un kappa de Cohen à plus d'évaluateurs** : il met en
  commun les fréquences de tous les évaluateurs, si bien qu'il ne montre pas qu'un évaluateur
  utilise une catégorie plus souvent que les autres ; avec deux évaluateurs, c'est le pi de
  Scott, pas le kappa de Cohen.
- **L'utiliser pour des catégories ordonnées** quand l'ampleur des désaccords compte : tous
  les désaccords pèsent autant.
- **Laisser une colonne d'identifiants parmi les évaluateurs** : donnez-lui le type Label, ou
  décochez-la dans l'onglet **Data sets**, sinon elle compte comme un évaluateur.
- **Écrire la même catégorie de plusieurs façons** (« Normal », « normal », « N ») : chaque
  graphie devient une catégorie à part.
- **Ignorer les sujets écartés** : si les notes manquantes concernent les sujets difficiles,
  le kappa est surestimé.
- **Lire l'intervalle comme exact quand le kappa est élevé** : son erreur type est calculée
  sous κ = 0.

## Références

Ouvrages :

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Fleiss JL, Levin B, Paik MC. *Statistical Methods for Rates and Proportions*, 3rd ed.
  Wiley, 2003.

Articles :

- Cohen J. A coefficient of agreement for nominal scales. *Educational and Psychological
  Measurement* 1960;20:37-46.
- Cohen J. Weighted kappa: nominal scale agreement with provision for scaled disagreement or
  partial credit. *Psychological Bulletin* 1968;70:213-220.
- Fleiss JL, Cohen J, Everitt BS. Large sample standard errors of kappa and weighted kappa.
  *Psychological Bulletin* 1969;72:323-327.
- Fleiss JL, Cohen J. The equivalence of weighted kappa and the intraclass correlation
  coefficient as measures of reliability. *Educational and Psychological Measurement*
  1973;33:613-619.
- Fleiss JL. Measuring nominal scale agreement among many raters. *Psychological Bulletin*
  1971;76:378-382.
- Fleiss JL, Nee JCM, Landis JR. Large sample variance of kappa in the case of different sets
  of raters. *Psychological Bulletin* 1979;86:974-977.
- Scott WA. Reliability of content analysis: the case of nominal scale coding. *Public
  Opinion Quarterly* 1955;19:321-325.
- Cicchetti DV, Allison T. A new procedure for assessing reliability of scoring EEG sleep
  recordings. *American Journal of EEG Technology* 1971;11:101-110.
- Landis JR, Koch GG. The measurement of observer agreement for categorical data.
  *Biometrics* 1977;33:159-174.
- Feinstein AR, Cicchetti DV. High agreement but low kappa: I. The problems of two
  paradoxes. *Journal of Clinical Epidemiology* 1990;43:543-549.
- Sim J, Wright CC. The kappa statistic in reliability studies: use, interpretation, and
  sample size requirements. *Physical Therapy* 2005;85:257-268.
