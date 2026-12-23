# Accord entre évaluateurs et fiabilité

Quand un diagnostic, un grade ou un score dépend du jugement d'une personne, un même sujet
peut recevoir des notes différentes selon l'évaluateur, ou selon le moment pour un même
évaluateur. De même, lorsqu'un questionnaire additionne plusieurs questions (items) pour
former un score de symptôme ou de trait, ces items doivent évoluer de manière cohérente. Ce
chapitre présente quatre analyses de fiabilité : **Kappa de Cohen (deux évaluateurs)** pour deux
évaluateurs qui classent des sujets dans des catégories, **Kappa de Fleiss (plusieurs évaluateurs)**
quand chaque sujet est classé par davantage d'évaluateurs, **Corrélation intraclasse (ICC)**
pour des notes quantitatives données par deux évaluateurs ou plus, et **Alpha de Cronbach et
oméga de McDonald** pour la cohérence interne d'une échelle ou d'un questionnaire à plusieurs
items. L'accord entre deux méthodes de mesure quantitatives (analyse de Bland-Altman,
concordance de Lin et régression de Passing-Bablok) est traité au chapitre 19 ; la
comparaison de deux proportions appariées (test de McNemar), au chapitre 15. Les notions
générales (intervalle de confiance, valeur P) sont exposées au chapitre 10. Les exemples
utilisent les données d'exemple de la fenêtre Démarrer ; les valeurs indiquées ont été
recalculées avec le code de Variance.

---

## Kappa de Cohen (deux évaluateurs)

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
  fois ; utilisez **Kappa de Fleiss (plusieurs évaluateurs)**, plus bas.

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

1. Créez une table **Contingence** avec autant de colonnes que de lignes : les lignes sont les
   catégories données par le premier évaluateur, les colonnes les mêmes catégories, dans le
   même ordre, données par le second. Chaque cellule compte les sujets qui ont reçu ce couple
   de notes, si bien que la diagonale contient les accords.
2. Choisissez **Analyse › Accord et diagnostic › Kappa de Cohen (deux évaluateurs)**.
3. Onglet **Options** :
   - « Pondération » : « Aucune : seules les notes identiques comptent comme un accord » (par défaut),
     « Linéaire : le crédit diminue avec l’écart entre les catégories » ou « Quadratique :
     le crédit diminue avec le carré de l’écart entre les catégories » ;
   - « Niveau de confiance (%) » (95 par défaut) : niveau de l'intervalle de confiance du kappa ;
   - « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**. Une ligne dont un effectif manque est écartée ; si la
   table n'est plus carrée, l'analyse s'arrête (« kappa needs a square table… »). Si les deux
   évaluateurs attribuent la même catégorie à tous les sujets, l’accord attendu par hasard vaut
   1 et le kappa est indéfini. Si les marges imposent κ = 0, par exemple lorsqu’un évaluateur
   utilise une seule catégorie et l’autre plusieurs, Variance donne κ = 0 et un intervalle de
   confiance [0, 0]. L’erreur type sous l’hypothèse nulle vaut zéro, donc la valeur P du test z
   reste vide.

### Calculs

Pour une table de k catégories et n sujets (nij sujets notés i par le premier évaluateur et j
par le second), Variance applique les formules de Fleiss, Cohen et Everitt (1969) :

```
proportions      pij = nij / n ;   marges des lignes pi. ;   marges des colonnes p.j
poids            wij = 1 si i = j, sinon
                   0                          « Aucune »
                   1 − |i − j| / (k − 1)      « Linéaire »
                   1 − (i − j)² / (k − 1)²    « Quadratique »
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
- Onglet « Résumé des résultats » : l'accord observé et attendu, le kappa avec son intervalle et
  la conclusion du test, en phrases.

### Exemple travaillé

Exemple « Deux évaluateurs notant les mêmes biopsies (kappa) » de la table **Contingence** : deux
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

Avec la pondération « Linéaire », l'accord observé devient 0,9028 et l'accord attendu par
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

## Kappa de Fleiss (plusieurs évaluateurs)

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

1. Créez une table **Variables multiples** : une ligne par sujet, une variable (colonne) par
   évaluateur. Chaque cellule contient la catégorie donnée par cet évaluateur, en texte
   (Normal, Pneumonia…) ou en nombre (un grade) ; chaque valeur distincte est une catégorie.
   Une colonne d'identifiants des sujets doit avoir le type Label (chapitre 03) : elle est
   alors ignorée.
2. Choisissez **Analyse › Accord et diagnostic › Kappa de Fleiss (plusieurs évaluateurs)**.
3. Onglet **Options** : « Niveau de confiance (%) » (95 par défaut), niveau de l'intervalle de
   confiance du kappa ; « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données** : cochez les variables des évaluateurs (toutes par défaut), puis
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
- Onglet « Résumé des résultats » : l'accord observé et attendu, le kappa avec son intervalle,
  la conclusion du test et les catégories sur lesquelles les évaluateurs s'accordent le plus
  et le moins.

### Exemple travaillé

Exemple « Quatre radiologues lisant les mêmes radiographies thoraciques (kappa de Fleiss) » de la table
**Variables multiples** : quatre radiologues ont classé les mêmes 20 radiographies thoraciques en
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
  décochez-la dans l'onglet **Jeux de données**, sinon elle compte comme un évaluateur.
- **Écrire la même catégorie de plusieurs façons** (« Normal », « normal », « N ») : chaque
  graphie devient une catégorie à part.
- **Ignorer les sujets écartés** : si les notes manquantes concernent les sujets difficiles,
  le kappa est surestimé.
- **Lire l'intervalle comme exact quand le kappa est élevé** : son erreur type est calculée
  sous κ = 0.

---

## Corrélation intraclasse (ICC)

Trois kinésithérapeutes mesurent l'angle de flexion du genou des mêmes quinze patients ;
quatre juges notent les mêmes prestations ; deux appareils répètent une mesure sur les mêmes
échantillons. Contrairement au r de Pearson — qui reste égal à 1 même si un évaluateur ajoute
toujours cinq degrés — le **coefficient de corrélation intraclasse (ICC)** rapporte la
variabilité entre sujets à la variabilité totale des notes (entre sujets, entre évaluateurs
et erreur résiduelle). Un ICC proche de 1 signifie que l'essentiel des écarts entre notes
reflète de vraies différences entre sujets plutôt que des désaccords entre évaluateurs ; un
ICC proche de 0 signifie que les notes d'un même sujet varient presque autant que celles de
sujets différents.

Il n'existe pas un seul ICC, mais une famille de coefficients (Shrout et Fleiss, 1979 ;
McGraw et Wong, 1996) déterminée par trois choix issus du protocole de l'étude :

- **Modèle** : *aléatoire à un facteur* quand chaque sujet est noté par des évaluateurs
  différents ; *aléatoire à deux facteurs* quand les mêmes évaluateurs notent tous les sujets
  et représentent un ensemble plus large d'évaluateurs possibles ; *mixte à deux facteurs*
  quand les mêmes évaluateurs sont les seuls qui comptent (par exemple, les deux appareils
  d'un laboratoire). Aléatoire et mixte à deux facteurs donnent les mêmes nombres, mais seul
  le modèle aléatoire généralise à d'autres évaluateurs.
- **Type** (modèles à deux facteurs) : l'*accord absolu* compte comme un désaccord un
  évaluateur qui note systématiquement plus haut ou plus bas que les autres ; la *cohérence*
  laisse de côté les décalages constants entre évaluateurs et vérifie seulement s'ils classent
  et espacent les sujets de la même façon. Le modèle à un facteur mesure toujours l'accord
  absolu.
- **Unité** : *un seul évaluateur* donne la fiabilité d'une note unique, pour un usage où
  chaque nouveau sujet sera noté une fois ; *moyenne des évaluateurs* donne la fiabilité de
  la moyenne de k notes, pour un usage où chaque sujet sera toujours noté par k évaluateurs
  dont on fera la moyenne.

### Quand l'utiliser

- Deux évaluateurs ou plus (observateurs, appareils ou séances) mesurent la **même variable
  quantitative** sur les mêmes sujets (fiabilité inter-évaluateurs, intra-évaluateur ou
  test-retest).
- Pas pour des catégories nominales : utilisez **Kappa de Cohen (deux évaluateurs)** ou **Kappa
  de Fleiss (plusieurs évaluateurs)** plus haut.
- Pour connaître l'ampleur des écarts entre deux méthodes dans l'unité de mesure (biais et
  limites de concordance), associez l'ICC à une analyse de **Bland-Altman** (chapitre 19).

### Hypothèses et vérifications

- **Sujets indépendants**, représentatifs de l'étendue des valeurs rencontrées en pratique :
  comme l'ICC est un rapport entre la variance inter-sujets et la variance totale, un
  échantillon plus homogène donne un ICC plus bas à erreur de mesure égale.
- **Notes indépendantes** pour un même sujet (évaluateurs en aveugle des notes des autres, ou
  séances répétées convenablement espacées).
- **Erreurs normales et homoscédastiques** (et, dans les modèles à deux facteurs, effets
  additifs des évaluateurs sans interaction sujet × évaluateur) : les intervalles de confiance
  et les tests F reposent sur l'analyse de variance ; vérifiez que la dispersion des écarts
  entre évaluateurs ne croît pas avec le niveau mesuré et qu'aucune valeur aberrante ne domine
  les carrés moyens.
- **Lignes complètes** : un sujet dont une note manque est écarté et compté. Si les valeurs
  manquantes touchent surtout les sujets difficiles à mesurer, la fiabilité est surestimée.

### Pas à pas dans Variance

1. Créez une table **Un facteur** : un jeu de données (colonne) par évaluateur, une
   ligne par sujet. Si une colonne comporte des réplicats, la moyenne de la ligne est utilisée.
2. Choisissez **Analyse › Accord et diagnostic › Corrélation intraclasse (ICC)**.
3. Onglet **Options** :
   - « Modèle » : « Aléatoire à un facteur : chaque sujet a ses propres évaluateurs », « Aléatoire à deux
     facteurs : les mêmes évaluateurs, tirés parmi beaucoup d'autres possibles » (par défaut) ou « Mixte à deux facteurs
     : les mêmes évaluateurs, les seuls qui comptent » ;
   - « Type » (grisé pour le modèle à un facteur) : « Accord absolu : les évaluateurs donnent
     les mêmes valeurs » (par défaut) ou « Cohérence : les évaluateurs varient ensemble, décalages permis » ;
   - « Unité » : « Un seul évaluateur » (par défaut) ou « Moyenne des évaluateurs » ;
   - « ICC sous l'hypothèse nulle » (r0, 0 par défaut, de 0 à 0,99) : valeur testée par le
     test F unilatéral de ICC > r0 ;
   - « Niveau de confiance (%) » (95 par défaut) ; « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données** : cochez les colonnes des évaluateurs (toutes par défaut), puis **OK**.
   Avec moins de deux évaluateurs, moins de deux sujets complets, ou des notes toutes égales,
   l'analyse s'arrête avec un message.

### Calculs

Pour n sujets complets et k évaluateurs (note xij du sujet i par l'évaluateur j), Variance
retranche la première valeur (opération exacte pour des valeurs proches, qui préserve les
chiffres en cas de grand décalage) et calcule les carrés moyens des analyses de variance à un
et à deux facteurs :

```
MSR = k · Σi (x̄i. − x̄..)² / (n − 1)                         entre sujets,      ddl = n − 1
MSW = Σi Σj (xij − x̄i.)² / [n (k − 1)]                     intra-sujets,      ddl = n (k − 1)
MSC = n · Σj (x̄.j − x̄..)² / (k − 1)                         entre évaluateurs, ddl = k − 1
MSE = Σi Σj (xij − x̄i. − x̄.j + x̄..)² / [(n − 1)(k − 1)]    résiduel,          ddl = (n − 1)(k − 1)
```

Une somme des carrés au niveau du bruit d'arrondi en double précision, (64ε)² · Σ x², est
ramenée à 0, si bien que des évaluateurs parfaitement identiques donnent un ICC égal à 1. À
partir de ces carrés moyens, les six formes de McGraw et Wong (1996) — avec entre crochets la
notation de Shrout et Fleiss (1979) — s'écrivent :

```
Aléatoire à un facteur (accord absolu)
  ICC(1)   [ICC(1,1)]  = (MSR − MSW) / [MSR + (k − 1) MSW]
  ICC(k)   [ICC(1,k)]  = (MSR − MSW) / MSR

Cohérence à deux facteurs
  ICC(C,1) [ICC(3,1)]  = (MSR − MSE) / [MSR + (k − 1) MSE]
  ICC(C,k) [ICC(3,k)]  = (MSR − MSE) / MSR

Accord absolu à deux facteurs
  ICC(A,1) [ICC(2,1)]  = (MSR − MSE) / [MSR + (k − 1) MSE + k (MSC − MSE) / n]
  ICC(A,k) [ICC(2,k)]  = (MSR − MSE) / [MSR + (MSC − MSE) / n]
```

Le **test F de ICC = r0 (unilatéral, ICC > r0)** et les **intervalles de confiance** suivent
McGraw et Wong (1996) :

- Pour le modèle à un facteur (MS = MSW, df2 = n (k − 1)) et la cohérence à deux facteurs
  (MS = MSE, df2 = (n − 1)(k − 1)), la loi de Fisher est exacte :
  ```
  F  = (MSR / MS) · (1 − r0) / [1 + (k − 1) r0]    (un évaluateur)
  F  = (MSR / MS) · (1 − r0)                       (moyenne de k)
  FL = (MSR / MS) / F(1 − α/2 ; n − 1, df2) ;   FU = (MSR / MS) · F(1 − α/2 ; df2, n − 1)
  IC = [(FL − 1)/(FL + k − 1), (FU − 1)/(FU + k − 1)]   (un évaluateur)
       [1 − 1/FL, 1 − 1/FU]                             (moyenne de k)
  ```
- Pour l'accord absolu à deux facteurs, soient r1 = r0 pour un évaluateur ou
  r1 = r0 / [k − r0 (k − 1)] pour la moyenne de k évaluateurs, a = k r1 / [n (1 − r1)] et
  b = 1 + k r1 (n − 1) / [n (1 − r1)]. Alors F = MSR / (a MSC + b MSE) avec df1 = n − 1 et
  degrés de liberté au dénominateur de Satterthwaite
  v = (a MSC + b MSE)² / [(a MSC)² / (k − 1) + (b MSE)² / ((n − 1)(k − 1))]. L'intervalle de
  confiance d'ICC(A,1) utilise les mêmes degrés de liberté de Satterthwaite évalués en
  ICC(A,1), avec C = k MSC + (k n − k − n) MSE :
  ```
  borne inf. = n (MSR − FL MSE) / (FL C + n MSR) ;   FL = F(1 − α/2 ; n − 1, v)
  borne sup. = n (FU MSR − MSE) / (C + n FU MSR) ;   FU = F(1 − α/2 ; v, n − 1)
  ```
  Pour ICC(A,k), l'intervalle de confiance est la transformée de Spearman-Brown
  k r / [1 + (k − 1) r] des bornes d'ICC(A,1) (Shrout et Fleiss, 1979), comme dans
  `DescTools::ICC` et `psych::ICC`.

La ligne « Reliability » situe l'ICC sur le repère de Koo et Li (2016) : sous 0,50 médiocre
(« Poor »), de 0,50 à 0,75 modérée (« Moderate »), de 0,75 à 0,90 bonne (« Good »), au-dessus
de 0,90 excellente (« Excellent »). Comme pour le kappa, Koo et Li recommandent de juger la
fiabilité sur l'**intervalle de confiance** plutôt que sur l'estimation ponctuelle seule.

### Lire les résultats

- Onglet « ICC » (colonne « Value ») : « Input table », « Model », « Type », « Unit »,
  « Form (McGraw and Wong, 1996) » et « Form (Shrout and Fleiss, 1979) » (quand la
  combinaison choisie correspond à l'une des six formes de Shrout et Fleiss) ;
  - « Intraclass correlation » : « ICC », « 95% CI of ICC » (le pourcentage suit le niveau de
    confiance) et « Reliability (Koo and Li, 2016) » ;
  - « Test of ICC = r0 » : « r0 », « F », « DFn », « DFd », « P value (one-tailed, ICC > r0) »
    et « Significance code » ;
  - « Analysis of variance » : « Mean square between subjects » et soit « Mean square within
    subjects » (un facteur), soit « Mean square between raters » et « Residual mean square »
    (deux facteurs) ;
  - « Sample size » : « Number of subjects », « Subjects left out (a value is missing) » et
    « Number of raters ».
- Onglet « All forms » : les six formes de Shrout et Fleiss (1979) côte à côte — ICC(1,1),
  ICC(2,1), ICC(3,1), ICC(1,k), ICC(2,k) et ICC(3,k) — chacune avec son intervalle de
  confiance et son test F de ICC = 0.
- Onglet « Résumé des résultats » : l'ICC choisi avec son intervalle de confiance sur l'échelle
  de Koo et Li et la conclusion du test contre r0, en phrases.

### Exemple travaillé

Exemple « Trois évaluateurs mesurant les mêmes angles du genou (ICC) » de la table **Un facteur** :
trois évaluateurs (A, B et C) ont mesuré l'angle de flexion du genou (en degrés) des mêmes 15
patients. L'évaluateur B lit systématiquement 4 à 5 degrés plus haut que les évaluateurs A et
C (moyennes par colonne : 121,5°, 125,9° et 120,2°). La table commence ainsi :

```
             Rater A   Rater B   Rater C
Patient 1      125       134       125
Patient 2      119       122       113
Patient 3      118       122       119
Patient 4      104       108       100
Patient 5      129       132       127
…
```

Avec les options par défaut (aléatoire à deux facteurs, accord absolu, un seul évaluateur,
r0 = 0), Variance affiche :

```
ICC                                             Value
Model                                           Two-way random effects
Type                                            Absolute agreement
Unit                                            Single rater
Form (McGraw and Wong, 1996)                    ICC(A,1)
Form (Shrout and Fleiss, 1979)                  ICC(2,1)
ICC                                             0.9222
95% CI of ICC                                   0.5873 to 0.9785
Reliability (Koo and Li, 2016)                  Excellent
r0                                              0
F                                               105.2
DFn                                             14
DFd                                             28
P value (one-tailed, ICC > r0)                  <0.0001
Mean square between subjects                    477.7
Mean square between raters                      136.1
Residual mean square                            4.543
Number of subjects                              15
Subjects left out (a value is missing)          0
Number of raters                                3

All forms                                                        ICC      95% CI               F       DFn   DFd   P value
ICC(1,1): one-way random, single rater                           0.9208   0.8271 to 0.97       35.89   14    30    <0.0001
ICC(2,1): two-way random, absolute agreement, single rater       0.9222   0.5873 to 0.9785     105.2   14    28    <0.0001
ICC(3,1): two-way mixed, consistency, single rater               0.972    0.9352 to 0.9897     105.2   14    28    <0.0001
ICC(1,k): one-way random, mean of the raters                     0.9721   0.9349 to 0.9898     35.89   14    30    <0.0001
ICC(2,k): two-way random, absolute agreement, mean of the raters 0.9726   0.8102 to 0.9927     105.2   14    28    <0.0001
ICC(3,k): two-way mixed, consistency, mean of the raters         0.9905   0.9774 to 0.9965     105.2   14    28    <0.0001
```

**À la main :**

```
MSR = 477,70,   MSC = 136,07,   MSE = 4,543,   MSW = 13,31   (n = 15, k = 3)
ICC(A,1) = (477,70 − 4,543) / [477,70 + 2 × 4,543 + 3 × (136,07 − 4,543) / 15]
         = 473,16 / (477,70 + 9,086 + 26,305) = 473,16 / 513,10 = 0,9222
ICC(C,1) = (477,70 − 4,543) / (477,70 + 2 × 4,543) = 473,16 / 486,79 = 0,9720
ICC(A,3) = (477,70 − 4,543) / [477,70 + (136,07 − 4,543) / 15] = 473,16 / 486,47 = 0,9726
F        = 477,70 / 4,543 = 105,2   (df1 = 14, df2 = 28, P < 0,0001)
```

**Interprétation.** Pour un seul évaluateur, l'accord absolu vaut ICC(A,1) = 0,92, ce qui
paraît excellent, mais son intervalle de confiance à 95 % descend jusqu'à 0,59 (fiabilité
modérée à excellente). La raison apparaît dans les carrés moyens : MSC = 136,1 est trente
fois plus grand que le carré moyen résiduel MSE = 4,54, ce qui reflète le décalage
systématique de +4° de l'évaluateur B. En cohérence, qui écarte ce décalage, ICC(C,1) monte à
0,97 (IC 95 % 0,94 à 0,99) : les évaluateurs suivent très finement les différences entre
patients, et réétalonner l'évaluateur B resserrerait nettement l'accord absolu.

### Rédiger les résultats

« Trois évaluateurs ont mesuré indépendamment l'angle de flexion du genou chez 15 patients.
Pour un seul évaluateur, l'accord absolu valait ICC(A,1) = 0,92 (modèle aléatoire à deux
facteurs ; IC 95 % 0,59 à 0,98 ; F(14, 28) = 105,2, P < 0,0001), tandis que la cohérence
valait ICC(C,1) = 0,97 (IC 95 % 0,94 à 0,99), traduisant un décalage systématique d'environ
4° chez un évaluateur. »

### Pièges fréquents

- **Donner un ICC sans préciser quelle forme a été calculée** : indiquez toujours le modèle
  (un facteur, deux facteurs aléatoire ou mixte), le type (accord absolu ou cohérence) et
  l'unité (un évaluateur ou moyenne de k), ou la notation de McGraw et Wong telle qu'ICC(A,1).
- **Choisir la plus grande valeur dans l'onglet « All forms »** : ICC(C,k) dépasse presque
  toujours ICC(A,1), parce que la moyenne de k évaluateurs réduit le bruit et que la cohérence
  ignore le biais ; décidez de la forme d'après l'usage réel de l'instrument, avant de voir
  les résultats.
- **Négliger l'intervalle de confiance** : avec peu d'évaluateurs (k = 2 ou 3) et un biais
  systématique entre eux, la borne inférieure d'ICC(A,1) peut rester très en dessous de
  l'estimation ponctuelle.
- **Comparer des ICC entre populations d'étendues différentes** : un échantillon plus
  hétérogène gonfle l'ICC sans que la mesure soit plus précise.
- **Ne tester que contre r0 = 0** : P < 0,0001 contre 0 montre seulement que la fiabilité n'est
  pas nulle ; fixez r0 à un seuil utile (par exemple 0,50 ou 0,75) ou lisez la borne
  inférieure de l'intervalle de confiance.
- **Utiliser le r de Pearson à la place d'un ICC** : r ignore les décalages constants et
  proportionnels entre évaluateurs et ne compare que deux évaluateurs à la fois.

---

## Alpha de Cronbach et oméga de McDonald

Un questionnaire clinique additionne huit items sur une échelle de Likert pour mesurer la
fatigue, l'anxiété ou la qualité de vie. Avant de se fier à ce score total, il faut vérifier
que les items mesurent bien le même construit de façon cohérente, qu'aucun item formulé en
sens inverse n'a été oublié au codage, et si le retrait d'un item bruité renforcerait
l'échelle.

L'**alpha de Cronbach** (Cronbach, 1951) compare la somme des variances individuelles des
items à la variance du score total. Quand les items varient de concert, leurs covariances
gonflent la variance totale bien au-delà de la somme des variances individuelles et alpha
tend vers 1 ; s'ils sont indépendants, alpha vaut 0. Variance fournit aussi l'**alpha
standardisé** (calculé sur la matrice de corrélation, chaque item étant ramené à variance 1)
et l'**intervalle de confiance exact de Feldt (1965)** pour l'alpha brut.

Parce que l'alpha de Cronbach suppose que tous les items ont la même saturation sur un
facteur commun unique (*équivalence tau essentielle*), il sous-estime la fiabilité lorsque
les saturations diffèrent. L'**oméga total de McDonald** (McDonald, 1999) lève cette
contrainte en ajustant un modèle factoriel à un facteur par maximum de vraisemblance sur la
matrice de corrélation et en calculant la part de variance du score total expliquée par ce
facteur commun.

### Quand l'utiliser

- Vous disposez de **deux items quantitatifs ou ordinaux ou plus** (échelles de Likert 1–5
  ou 0–10, ou items binaires 0/1) remplis par les mêmes répondants et combinés en un score
  total ou moyen.
- Vous souhaitez évaluer la **cohérence interne**, repérer des **items inversés** non
  recodés avant la somme, et inspecter les diagnostics par item (corrélation item-reste,
  alpha si l'item est retiré, saturations factorielles).
- Pas pour l'accord entre évaluateurs mesurant la même grandeur quantitative sur la même
  échelle : utilisez la **Corrélation intraclasse (ICC)** plus haut.
- Pas pour des catégories nominales notées par des observateurs : utilisez le **kappa de
  Cohen** ou le **kappa de Fleiss**.
- L'**oméga de McDonald** demande au moins trois items non colinéaires ; avec deux items
  seulement, Variance affiche l'alpha de Cronbach, l'intervalle de Feldt et les diagnostics
  par item, et indique que l'oméga n'est pas disponible.

### Hypothèses et vérifications

- **Unidimensionnalité** : alpha et oméga total résument un seul facteur commun. Une faible
  valeur P d'ajustement (à partir de quatre items) avertit que le questionnaire couvre
  peut-être plusieurs dimensions ; un alpha élevé seul ne **prouve pas** l'unidimensionnalité.
- **Répondants indépendants et erreurs non corrélées** : des erreurs corrélées (par exemple
  deux questions quasi redondantes) gonflent artificiellement alpha et oméga.
- **Même sens de codage** : un item formulé en sens inverse (ex. « Je me sens plein
  d'énergie » dans une échelle de fatigue) se corrèle négativement aux autres et fait chuter
  l'alpha de Cronbach. Laissez d'abord **Items à score inversé** sur *Conserver tels quels*
  pour repérer les items signalés, puis vérifiez leur libellé avant d'activer l'inversion
  automatique.
- **Lignes complètes** : un répondant ayant au moins une valeur manquante est écarté et
  compté. Chaque item doit avoir une variance non nulle sur les lignes complètes.
- **Borne de Heywood** : lorsqu'un item domine la solution à un facteur, son unicité atteint
  la borne inférieure (0,005). Variance émet alors un avertissement pour interpréter l'oméga
  avec prudence.

### Pas à pas dans Variance

1. Créez une table **Variables multiples** (ou une table **Un facteur**) : une ligne par répondant,
   une colonne numérique par item. Les colonnes d'étiquettes ou catégorielles d'une table
   Variables multiples sont ignorées.
2. Choisissez **Analyse › Accord et diagnostic › Alpha de Cronbach et oméga de McDonald**.
3. Onglet **Options** :
   - « Items à inclure » : laissez vide pour inclure toutes les colonnes numériques choisies,
     ou sélectionnez un sous-ensemble ;
   - « Items à score inversé » : « Conserver tels quels (signaler les items corrélés
     négativement) » (par défaut) ou « Inverser automatiquement les items corrélés
     négativement » (remplace chaque item signalé x par min(x) + max(x) − x, comme
     `psych::alpha(check.keys = TRUE)`) ;
   - « Niveau de confiance (%) » (95 par défaut) ; « Chiffres significatifs » et « Format de
     la valeur P ».
4. Onglet **Jeux de données**, puis **OK**. Variance produit deux tableaux de résultats, un
   résumé rédigé et une table de sortie (*Item diagnostics*) prête à tracer côte à côte
   les corrélations item-reste et l'alpha si retiré.

### Calculs

Pour n répondants complets et k items de matrice de covariance échantillonnale S (diviseur
n − 1), écarts types sj = √Sjj et matrice de corrélation R :

```
alpha brut               α     = [k / (k − 1)] · (1 − Σ Sjj / Σij Sij)
corrélation moyenne      r̄     = (Σi≠j Rij) / [k (k − 1)]
alpha standardisé        αstd  = k r̄ / [1 + (k − 1) r̄]

IC de Feldt (1965)       ddl1 = n − 1,   ddl2 = (n − 1)(k − 1)
                         borne inf. = 1 − (1 − α) · F(1 − γ/2 ; ddl1, ddl2)
                         borne sup. = 1 − (1 − α) · F(γ/2 ; ddl1, ddl2)
```

Pour chaque item j, la **corrélation item-total** est le r de Pearson entre l'item j et le
score total ; la **corrélation item-reste** relie l'item j à la somme des k − 1 autres items
(évitant le gonflement dû à la présence de l'item dans sa propre somme) ; l'**alpha si retiré**
recalcule l'alpha brut et standardisé sur les k − 1 items restants. Le signalement d'inversion
suit le signe du premier vecteur propre de R (orienté de somme positive), comme
`psych::alpha(check.keys = TRUE)`.

Pour k ≥ 3 items non colinéaires, l'**oméga total de McDonald** ajuste le modèle factoriel
à un facteur R ≈ λ λ' + diag(ψ) par maximum de vraisemblance avec ψ ∈ [0,005, 1] en
minimisant la divergence concentrée de Jöreskog (1967) par L-BFGS multi-départs (comme
`stats::factanal(factors = 1)`) :

```
oméga standardisé   ωstd = (Σ λj)² / [ (Σ λj)² + Σ ψj ]
oméga brut          ωraw = (Σ sj λj)² / [ (Σ sj λj)² + Σ sj² ψj ]
ajustement          χ²   = [ (n − 1) − (2k + 5)/6 − 2/3 ] · f(ψ̂),   ddl = k(k − 3)/2   (k ≥ 4)
```

### Lire les résultats

- Onglet « Fiabilité » (colonne « Value ») :
  - « Cronbach's alpha » : « Cronbach's alpha (raw) », « Standardized alpha », « 95% CI of
    alpha (Feldt) » et « Mean inter-item correlation » ;
  - « McDonald's omega (1-factor ML) » : « McDonald's omega total (raw) », « McDonald's omega
    total (standardized) », « One-factor model status », et (pour k ≥ 4) « Goodness-of-fit
    chi-square », « Goodness-of-fit df » et « Goodness-of-fit P value » ;
  - « Scale summary » : « Number of items », « Complete respondents », « Respondents left out
    (missing values) », « Total score mean », « Total score SD », et « Items flagged for
    reversal » (ou « Items reversed automatically »).
- Onglet « Diagnostics des items » : une ligne par item avec « Mean », « SD », « Item-total r »,
  « Item-rest r », « Alpha if dropped (raw) », « Alpha if dropped (std.) », « 1-factor
  loading », « Uniqueness » et « Status » (`OK`, `Check reversal`, ou `Reversed`).
- Onglet « Résumé des résultats » : l'alpha avec son intervalle de Feldt, l'oméga, les items
  signalés ou inversés, et l'éventuel gain d'alpha si un item était retiré.

### Exemple travaillé

Exemple « Questionnaire de fatigue à huit items avec un item inversé (alpha de Cronbach) »
de la table **Variables multiples** : 50 répondants ont coté huit items de fatigue (Q1 à Q8) sur
une échelle de Likert de 1 à 5. L'item Q5 (« Je me sens plein d'énergie ») est formulé en
sens inverse des sept autres et n'a pas encore été recodé dans la feuille brute.

Avec les options par défaut (*Conserver tels quels*), Variance signale aussitôt Q5 :

```
Reliability                                Value
Cronbach's alpha (raw)                     0.7882
Standardized alpha                         0.8016
95% CI of alpha (Feldt)                    0.6863 to 0.8665
Mean inter-item correlation                0.3356
McDonald's omega total (raw)               0.9159
McDonald's omega total (standardized)      0.9153
One-factor model status                    Converged
Goodness-of-fit chi-square                 16.04
Goodness-of-fit df                         20
Goodness-of-fit P value                    0.7143
Number of items                            8
Complete respondents                       50
Total score mean                           23.76
Total score SD                             4.976
Items flagged for reversal                 Q5
```

Dans l'onglet « Diagnostics des items », Q1–Q4 et Q6–Q8 présentent tous des corrélations
item-reste entre 0,684 et 0,880 et des saturations entre 0,752 et 0,906, tandis que **Q5**
affiche une corrélation item-reste de −0,8673, une saturation de −0,8847, le statut
`Check reversal`, et le retrait de Q5 seul ferait passer l'alpha brut de 0,7882 à 0,9414.

En passant **Items à score inversé** sur *Inverser automatiquement les items corrélés
négativement*, Q5 est recodé en 6 − Q5 (min 1 + max 5 − x) et l'on obtient :

```
Reliability                                Value
Cronbach's alpha (raw)                     0.9512
Standardized alpha                         0.9512
95% CI of alpha (Feldt)                    0.9278 to 0.9693
Mean inter-item correlation                0.7090
McDonald's omega total (raw)               0.9543
McDonald's omega total (standardized)      0.9520
Goodness-of-fit chi-square                 16.04   (ddl = 20, P = 0.7143)
Total score mean                           23.64
Total score SD                             6.770
Items reversed automatically               Q5
```

**Interprétation.** Laisser un seul item inversé sans recodage a fait chuter l'alpha brut de
0,95 à 0,79 et a divisé par deux la corrélation inter-items moyenne (de 0,71 à 0,34). Une
fois Q5 correctement inversé, les huit items affichent de fortes corrélations item-reste
positives (0,727 à 0,887), aucun retrait n'améliore alpha, l'alpha (0,951) et l'oméga de
McDonald (0,954) concordent étroitement, et le test d'ajustement à un facteur (χ² = 16,04,
ddl = 20, P = 0,71) est compatible avec une seule dimension de fatigue.

### Rédiger les résultats

« La cohérence interne de l'échelle de fatigue à 8 items a été évaluée chez 50 répondants
après inversion de l'item Q5 formulé positivement. L'alpha de Cronbach valait 0,951
(IC 95 % de Feldt 0,928 à 0,969 ; corrélation inter-items moyenne r = 0,709) et l'oméga total
de McDonald 0,954 (test d'ajustement du modèle à un facteur χ²(20) = 16,04, P = 0,71). Les
corrélations item-reste corrigées allaient de 0,73 à 0,89. »

### Pièges fréquents

- **Oublier d'inverser les items formulés en sens opposé** : un seul item non inversé annule
  des covariances et peut faire chuter alpha ou le rendre négatif.
- **Confondre un alpha élevé avec l'unidimensionnalité** : ajouter beaucoup d'items gonfle
  alpha même si le questionnaire mesure deux ou trois construits distincts. Examinez le test
  d'ajustement à un facteur et la corrélation inter-items moyenne à côté d'alpha.
- **Chercher un alpha supérieur à 0,95** : un alpha très élevé traduit souvent des questions
  redondantes plutôt qu'une meilleure couverture clinique.
- **Ne rapporter qu'alpha lorsque les saturations varient beaucoup** : donnez l'oméga total
  de McDonald en parallèle pour éviter une sous-estimation due à des saturations inégales.
- **Inverser automatiquement sans relire la formulation** : une corrélation négative peut
  aussi révéler un item mal formulé ou hors sujet plutôt qu'une inversion volontaire.

## Références

Ouvrages :

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Fleiss JL, Levin B, Paik MC. *Statistical Methods for Rates and Proportions*, 3rd ed.
  Wiley, 2003.
- McDonald RP. *Test Theory: A Unified Treatment*. Lawrence Erlbaum Associates, 1999.

Articles :

- Cronbach LJ. Coefficient alpha and the internal structure of tests. *Psychometrika*
  1951;16:297-334.
- Feldt LS. The approximate sampling distribution of Kuder-Richardson reliability coefficient
  twenty. *Psychometrika* 1965;30:357-370.
- Jöreskog KG. Some contributions to maximum likelihood factor analysis. *Psychometrika*
  1967;32:443-482.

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
- Shrout PE, Fleiss JL. Intraclass correlations: uses in assessing rater reliability.
  *Psychological Bulletin* 1979;86:420-428.
- McGraw KO, Wong SP. Forming inferences about some intraclass correlation coefficients.
  *Psychological Methods* 1996;1:30-46 (correction : 1996;1:390).
- Koo TK, Li MY. A guideline of selecting and reporting intraclass correlation coefficients
  for reliability research. *Journal of Chiropractic Medicine* 2016;15:155-163.
