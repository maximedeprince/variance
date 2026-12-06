# Accord entre évaluateurs et fiabilité

Quand un diagnostic, un grade ou un score dépend du jugement d'une personne, un même sujet
peut recevoir des notes différentes selon l'évaluateur, ou selon le moment pour un même
évaluateur. Ce chapitre présente les analyses qui mesurent jusqu'où des évaluateurs
s'accordent au-delà de ce que donnerait le seul hasard : **Cohen's Kappa (Two Raters)** pour
deux évaluateurs qui classent des sujets dans des catégories. L'accord entre deux méthodes
de mesure quantitatives (analyse de Bland-Altman) est traité au chapitre 19 ; la comparaison
de deux proportions appariées (test de McNemar), au chapitre 15. Les notions générales
(intervalle de confiance, valeur P) sont exposées au chapitre 10. Les exemples utilisent les
données d'exemple de la fenêtre Démarrer ; les valeurs indiquées ont été recalculées avec le
code de Variance.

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
  fois.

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
- Cicchetti DV, Allison T. A new procedure for assessing reliability of scoring EEG sleep
  recordings. *American Journal of EEG Technology* 1971;11:101-110.
- Landis JR, Koch GG. The measurement of observer agreement for categorical data.
  *Biometrics* 1977;33:159-174.
- Feinstein AR, Cicchetti DV. High agreement but low kappa: I. The problems of two
  paradoxes. *Journal of Clinical Epidemiology* 1990;43:543-549.
- Sim J, Wright CC. The kappa statistic in reliability studies: use, interpretation, and
  sample size requirements. *Physical Therapy* 2005;85:257-268.
