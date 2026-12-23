# Comparaison de méthodes et courbes ROC

L’analyse de Bland-Altman et la concordance de Lin évaluent l’accord entre deux mesures sur les mêmes sujets. La régression de Passing-Bablok estime les biais systématiques. Les courbes ROC mesurent la capacité d’un marqueur à distinguer les malades des témoins, et le test de DeLong compare les aires sous deux courbes ou plus.

Ouvrez **Analyse › Accord et diagnostic** pour Bland-Altman, la concordance de Lin ou une courbe ROC sur une table **Un facteur**. Dans ce même menu, **Comparer des courbes ROC (DeLong)** utilise une table **Variables multiples**. La régression de Passing-Bablok utilise une table **XY** dans **Analyse › Courbes et régression**. Le chapitre 16 traite des courbes ROC construites à partir des probabilités prédites par régression logistique.

---

## Concordance de Bland-Altman

Quand une nouvelle méthode de mesure (appareil portable, dosage moins cher, estimation par imagerie) doit remplacer une méthode établie, la question n'est pas de savoir si les deux méthodes sont liées, mais si elles donnent des valeurs assez proches pour être utilisées l'une pour l'autre. L'analyse de Bland et Altman étudie pour cela les différences entre méthodes chez chaque sujet : leur moyenne, le **biais**, dit si une méthode donne en moyenne des valeurs plus hautes que l'autre ; les **limites d'agrément**, biais ± 1,96 écart-type des différences, encadrent environ 95 % des différences attendues chez un nouveau sujet. Le graphe des différences en fonction de la moyenne des deux méthodes montre si l'écart dépend du niveau mesuré.

### Quand l'utiliser

- Deux méthodes mesurent la **même grandeur, dans la même unité**, chez les mêmes sujets ou échantillons (deux appareils, deux laboratoires, une méthode de référence et une méthode simplifiée), et l'on veut savoir si leurs différences restent dans un écart acceptable en pratique.
- Le même graphe décrit la répétabilité d'une méthode (deux mesures par sujet, biais attendu nul).
- Pas pour un étalonnage, qui relie un signal à des concentrations connues (**Interpolation sur une courbe d’étalonnage**, chapitre 17).
- La régression de Deming (chapitre 16) complète l'analyse en décrivant la relation linéaire entre les méthodes (écart constant et écart proportionnel).

### Accord et corrélation

La corrélation et son test sont souvent présentés, à tort, comme une preuve d'accord (Bland et Altman, 1986) :

- r mesure l'intensité d'une relation **linéaire**, pas l'égalité des valeurs : si B vaut toujours le double de A, r = 1 sans qu'aucune valeur ne concorde. Un biais constant ou proportionnel ne change pas r.
- r augmente avec l'étendue des valeurs étudiées, sans que les différences entre méthodes changent.
- Le test de r = 0 est sans intérêt : deux méthodes qui mesurent la même grandeur sont forcément liées.
- Dans l'exemple travaillé, r = 0,94 (P < 0,0001), mais les deux appareils peuvent différer de plus de 70 l/min chez un même sujet.

De même, une pente de régression ordinaire de B sur A différente de 1 ne prouve pas un biais proportionnel : l'erreur de mesure de A atténue la pente (chapitre 16). Un graphe de B en fonction de A (table XY) se juge par rapport à la droite d'identité (**Format › Droite Y = X**), non à la droite de régression.

### Hypothèses et vérifications

- **Mesures appariées, sujets indépendants** : une paire de mesures par sujet, prises assez près dans le temps pour que la grandeur n'ait pas changé. Plusieurs paires d'un même sujet ne sont pas indépendantes et faussent les limites ; Bland et Altman (1999) décrivent des méthodes adaptées, que Variance ne propose pas.
- **Sujets représentatifs** de l'étendue des valeurs rencontrées en pratique : les limites ne valent que dans cette étendue.
- **Biais constant** (pas de biais proportionnel) : pas de tendance dans le nuage ; pente de la régression des différences sur les moyennes proche de 0 (onglet ⊞ « Difference vs. average », **Analyser ces résultats**, puis **Régression linéaire simple**). Si les deux méthodes n'ont pas la même précision, une pente peut apparaître sans vrai biais proportionnel ; la régression de Deming aide à trancher.
- **Dispersion constante** : un nuage qui s'évase quand la moyenne augmente rend les limites trop larges pour les petites valeurs et trop étroites pour les grandes ; travaillez alors sur le rapport, le pourcentage ou, mieux, les logarithmes (voir Calculs).
- **Différences de distribution à peu près normale**, pour que biais ± 1,96 s contienne environ 95 % des différences : le test t apparié sur les mêmes colonnes (chapitre 14) donne, dans son onglet « Residuals », des tests de normalité et le QQ plot des différences centrées.
- **Répétabilité** : deux méthodes ne peuvent pas mieux s'accorder que chacune avec elle-même ; deux mesures par sujet et par méthode permettent de connaître cette limite.

### Pas à pas dans Variance

1. Créez une table **Un facteur** : une colonne par méthode, une ligne par sujet. Une ligne où l'une des deux valeurs manque est ignorée.
2. Choisissez **Analyse › Accord et diagnostic › Concordance de Bland-Altman** (ou le bouton **Analyser** du ruban).
3. Onglet **Options** de la fenêtre « Concordance de Bland-Altman - Paramètres » :
  - « Méthode A » et « Méthode B » : les deux colonnes à comparer (par défaut, les deux premières colonnes cochées dans l'onglet « Jeux de données ») ;
  - « Calculer » : « A − B en fonction de la moyenne de A et B » (par défaut), « B − A en fonction de la moyenne de A et B », « A / B en fonction de la moyenne de A et B » ou « 100 × (A − B) / moyenne, en fonction de la moyenne » ;
  - « Limites d’agrément (%) » (95 par défaut, de 50 à 99,99) : proportion des différences attendue entre les limites, biais ± z·s avec z = 1,96 pour 95 % ;
  - « Niveau de confiance (%) » (95 par défaut) : niveau des intervalles de confiance du biais et des deux limites ;
  - « Chiffres significatifs » et « Format des valeurs p » (sans objet : l'analyse ne donne pas de P).
4. Onglet **Jeux de données**, puis **OK**. Avec moins de deux paires complètes, l'analyse s'arrête (« Bland-Altman needs at least two pairs »).
5. Variance crée la feuille de résultats et un graphe XY (points) de la table de sortie « Difference vs. average », avec la droite du biais (trait plein) et les deux limites d'agrément (tirets), d'un bord à l'autre des moyennes. **Formater le graphe** les présente comme les courbes ajustées : couleur, épaisseur, style, affichage. Un nouveau graphe de cette table (**Nouveau graphe**, case « Inclure les courbes ajustées ») les reprend aussi.

### Calculs

Pour chaque sujet i (i = 1 … n paires complètes) :

```
moyenne       mi = (Ai + Bi) / 2
différence    di = Ai − Bi                 « A − B en fonction de la moyenne de A et B »
              di = Bi − Ai                 « B − A en fonction de la moyenne de A et B »
              di = Ai / Bi                 « A / B en fonction de la moyenne de A et B »
              di = 100 · (Ai − Bi) / mi    « 100 × (A − B) / moyenne, en fonction de la moyenne »
biais         d̄ = Σ di / n
écart-type    s = √[ Σ (di − d̄)² / (n − 1) ]
limites d'agrément :   d̄ − z · s   et   d̄ + z · s
  z = quantile d'ordre (1 + L)/2 de la loi normale, L = « Limites d’agrément (%) »
  (z = 1,96 pour L = 95 %)
```

Le rapport et le pourcentage conviennent quand l'écart entre méthodes croît avec la valeur mesurée. Pour le rapport, Variance suit Bland et Altman (1999) : les calculs portent sur les logarithmes ln(Ai/Bi), puis le biais et les limites (et leurs intervalles) sont ramenés à l'échelle des rapports par l'exponentielle. Le biais est alors la **moyenne géométrique** des rapports A/B, et les limites sont des rapports (de x % de moins à y % de plus), asymétriques autour du biais. Un rapport qui n'est pas positif (une valeur nulle ou négative) n'a pas de logarithme : la paire est écartée et comptée. Le pourcentage, lui, est analysé tel quel (moyenne arithmétique des pourcentages).

**Intervalles de confiance** (Bland et Altman, 1986 et 1999 ; t est le quantile d'ordre (1 + C)/2 de la loi de Student à n − 1 degrés de liberté, C = « Niveau de confiance (%) », 0,975 pour 95 %) :

```
IC du biais            d̄ ± t · s / √n
erreur type d'une limite    ES = s · √( 1/n + z² / (2 (n − 1)) )      (≈ s · √(3/n) pour z = 1,96)
IC d'une limite        (d̄ ± z · s) ± t · ES
```

L'intervalle du biais est aussi celui du test t apparié (chapitre 14, ligne « 95% CI » sous « Mean of differences (B - A) », qui porte sur B − A). Le P de ce test importe peu : un biais non significatif ne prouve pas l'accord, et un biais significatif mais petit peut être sans conséquence, ou se corriger en le soustrayant.

### Lire les résultats

- Onglet « Bias & Agreement » (colonne « Value ») :
  - « Bias » : la moyenne d̄ des différences (ou des pourcentages) ; avec le rapport, « Bias (geometric mean ratio) », la moyenne géométrique des rapports A/B. Avec « Difference (A - B) », un biais négatif signifie que A donne en moyenne des valeurs plus basses que B.
  - « SD of bias » : l'écart-type s des différences (avec le rapport, « SD of ln(ratio) », celui des logarithmes). Malgré son libellé, ce n'est pas l'erreur type du biais (s/√n).
  - « 95% CI of bias » : l'intervalle de confiance du biais.
  - « 95% Limits of Agreement » : d̄ − z s « to » d̄ + z s ; la différence entre méthodes devrait tomber entre ces bornes chez environ 95 % des sujets semblables à ceux de l'étude (le pourcentage suit l'option « Limites d’agrément (%) »).
  - « 95% CI of lower limit » et « 95% CI of upper limit » : les intervalles de confiance des deux limites.
  - « Number of pairs » : nombre de lignes où les deux valeurs sont présentes.
- Table de sortie « Difference vs. average » : X = « Average » (moyenne des deux méthodes), Y = « Difference », « Ratio » ou « % Difference » selon l'option.

Variance ne conclut pas à votre place. Comparez les limites d'agrément, et de préférence les bornes extérieures de leurs intervalles de confiance, à l'écart maximal acceptable **fixé avant l'étude** sur des critères cliniques ou analytiques. Si les limites restent dans cet écart, les méthodes peuvent être utilisées l'une pour l'autre ; sinon, elles ne le peuvent pas, quels que soient r ou le P d'un test.

### Exemple travaillé

Bland et Altman (1986) ont mesuré le débit expiratoire de pointe (l/min) de 17 sujets avec un débitmètre de Wright et un mini-débitmètre de Wright. Saisissez la première mesure de chaque appareil dans une table Un facteur (colonne A « Wright », colonne B « Mini Wright » ; la moyenne et la différence sont calculées par l'analyse) :

```
Sujet   Wright   Mini Wright   Moyenne   A − B
  1      494        512         503,0     −18
  2      395        430         412,5     −35
  3      516        520         518,0      −4
  4      434        428         431,0       6
  5      476        500         488,0     −24
  6      557        600         578,5     −43
  7      413        364         388,5      49
  8      442        380         411,0      62
  9      650        658         654,0      −8
 10      433        445         439,0     −12
 11      417        432         424,5     −15
 12      656        626         641,0      30
 13      267        260         263,5       7
 14      478        477         477,5       1
 15      178        259         218,5     −81
 16      423        350         386,5      73
 17      427        451         439,0     −24
```

Avec les options par défaut, Variance affiche :

```
Bias & Agreement             Value
Bias                         -2.118
SD of bias                   38.77
95% CI of bias               -22.05 to 17.81
95% Limits of Agreement      -78.1 to 73.86
95% CI of lower limit        -112.9 to -43.34
95% CI of upper limit        39.1 to 108.6
Number of pairs              17
```

**À la main** (t à 16 ddl = 2,120 ; Variance prend z = 1,95996, d'où de petits écarts au-delà de la quatrième décimale) :

```
Σ di = −36                     d̄ = −36 / 17 = −2,118 l/min
Σ (di − d̄)² = 24 043,8         s² = 24 043,8 / 16 = 1 502,7        s = 38,77 l/min
1,96 · s = 75,98               limites : −2,118 − 75,98 = −78,10  et  −2,118 + 75,98 = 73,86

biais :     s/√n = 38,77 / √17 = 9,402        IC 95 % = −2,118 ± 2,120 × 9,402 = −22,05 à 17,81
limites :   ES = 38,77 × √(1/17 + 1,96²/32) = 38,77 × 0,4229 = 16,40      t · ES = 34,76
            limite basse −78,10 : IC 95 % −112,9 à −43,3
            limite haute  73,86 : IC 95 %   39,1 à 108,6
```

Le test t apparié sur les mêmes colonnes retrouve l'intervalle du biais au signe près (« Mean of differences (B - A) » 2.118, « 95% CI » -17.81 to 22.05) et ne met pas en défaut la normalité des différences (onglet « Residuals », Shapiro-Wilk, P = 0.5931). La régression des différences sur les moyennes donne une pente de 0.02869 (IC 95 % -0.1593 to 0.2167, P = 0.7495) : pas de biais proportionnel décelable.

**Interprétation.** Le biais est négligeable (−2,1 l/min, IC 95 % −22,0 à 17,8), mais chez un sujet donné le mini-débitmètre peut donner jusqu'à 78 l/min de plus ou 74 l/min de moins que le grand, et les intervalles des limites s'étendent jusqu'à −113 et +109 l/min. Seul le sujet 15 (−81) sort des limites. Pourtant r = 0,94 (P < 0,0001, analyse **Corrélation**) : la corrélation est forte, l'accord médiocre. Avec un écart acceptable de ± 50 l/min fixé avant l'étude (valeur choisie pour l'exemple), les appareils ne sont pas interchangeables.

Avec « A / B en fonction de la moyenne de A et B », Variance travaille sur les logarithmes : la moyenne des ln(A/B) vaut −0,01178 et leur écart-type 0,1219, d'où « Bias (geometric mean ratio) » 0.9883 (= exp(−0,01178)), « 95% CI of bias » 0.9283 to 1.052 et « 95% Limits of Agreement » 0.7783 to 1.255 (exp(−0,01178 ± 1,96 × 0,1219)) : le rapport Wright/Mini Wright vaut en moyenne géométrique 0,988, et chez un sujet donné il va de 22 % de moins à 25 % de plus. Les limites ont pour intervalles 0.6977 to 0.8681 et 1.125 to 1.4.

### Rédiger les résultats

« Chez 17 sujets, le débit expiratoire de pointe mesuré au débitmètre de Wright différait en moyenne de −2,1 l/min de celui du mini-débitmètre (Wright − mini ; IC 95 % −22,0 à 17,8). Les limites d'agrément à 95 % allaient de −78,1 l/min (IC 95 % −112,9 à −43,3) à 73,9 l/min (IC 95 % 39,1 à 108,6), sans biais proportionnel apparent. Ces limites dépassant l'écart de ± 50 l/min jugé acceptable avant l'étude, les deux appareils ne peuvent pas être utilisés l'un pour l'autre. »

### Pièges fréquents

- **Conclure à l'accord sur r ou sur son P** (voir « Accord et corrélation »).
- **Fixer l'écart acceptable après avoir vu les résultats** : il se décide dans le protocole.
- **Oublier l'imprécision des limites** : leur IC 95 % vaut environ ± 0,90 s avec 17 sujets, ± 0,49 s avec 50 et ± 0,34 s avec 100.
- **Ignorer un biais proportionnel ou une dispersion croissante** : des limites constantes ne décrivent alors aucun niveau de mesure ; regardez le graphe avant les chiffres.
- **Confondre absence de biais significatif et accord** (voir Calculs).
- **Compter plusieurs mesures d'un sujet comme des sujets différents** : les limites et leur précision sont faussées.
- **Tracer les différences en fonction d'une seule des méthodes**, même de référence : la différence contient l'erreur de cette méthode, d'où une fausse tendance (Bland et Altman, 1995). Variance utilise à juste titre la moyenne des deux.
- **Rapport non positif** : avec « A / B en fonction de la moyenne de A et B », une valeur nulle ou négative rend le rapport (ou son logarithme) indéfini, de même une moyenne nulle avec le pourcentage : la paire est écartée, et la ligne « Pairs left out » en donne le nombre.

---

## Concordance de Lin

Le coefficient de corrélation r de Pearson mesure l'alignement des paires de mesures autour de **n'importe quelle** droite, même décalée ou inclinée loin de Y = X. Le **coefficient de corrélation de concordance de Lin (ρc)** mesure l'alignement autour de la **droite d'identité Y = X** (Lin, 1989 ; erratum Lin, 2000). Il s'écrit ρc = r × Cb, séparant la **précision** (le r de Pearson, dispersion autour de la meilleure droite) de l'**exactitude** (le facteur de correction de biais Cb, proximité de cette droite avec la bissectrice à 45°). On a ρc = 1 seulement quand toutes les paires sont identiques (A = B) ; tout décalage constant (décalage de position) ou proportionnel (décalage d'échelle) abaisse Cb — et donc ρc — en dessous de r.

### Quand l'utiliser

- Deux méthodes mesurent la **même grandeur continue, dans la même unité**, chez les mêmes sujets ou échantillons, et l'on souhaite un indice sans dimension de l'accord autour de Y = X accompagné de sa décomposition en précision et exactitude.
- Complète **Concordance de Bland-Altman** (qui exprime les écarts dans l'unité de mesure) et la régression de **Deming** ou de **Passing-Bablok** (qui estiment la pente et l'ordonnée à l'origine).
- Pour plus de deux évaluateurs ou appareils à la fois, utilisez **Corrélation intraclasse (ICC)** (chapitre 22).

### Hypothèses et vérifications

- **Mesures appariées, sujets indépendants** : une paire (Ai, Bi) par sujet. Les paires où l'une des deux valeurs manque sont écartées et comptées.
- **Variabilité dans les deux méthodes** : si toutes les mesures de la méthode A ou de la méthode B sont identiques, ni r ni ρc ne sont définis.
- **Normalité bivariée pour l'intervalle de confiance** : l'erreur type asymptotique et l'intervalle par transformation z de Fisher supposent des mesures approximativement normales bivariées et conviennent surtout à partir d'une dizaine ou vingtaine de paires ; vérifiez sur le nuage « B vs. A » l'absence de valeurs aberrantes extrêmes ou de courbure.
- **Dépendance à l'étendue** : comme le r de Pearson et l'ICC, ρc augmente quand l'étendue des valeurs de l'échantillon s'élargit, même à erreur de mesure inchangée. Associez toujours ρc aux limites d'agrément de Bland-Altman.

### Pas à pas dans Variance

1. Créez une table **Un facteur** : une colonne par méthode, une ligne par sujet (même disposition que Bland-Altman).
2. Choisissez **Analyse › Accord et diagnostic › Concordance de Lin**.
3. Onglet **Options** :
   - « Méthode A » et « Méthode B » : les deux colonnes à comparer (X et Y sur le graphe ; par défaut, les deux premières colonnes cochées) ;
   - « Niveau de confiance (%) » (95 par défaut) : niveau de l'intervalle de confiance de ρc ;
   - « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**. Avec moins de trois paires complètes ou une variance nulle dans l'une des colonnes, l'analyse s'arrête avec un message.
5. Variance crée la feuille de résultats et un graphe XY (points) de la table de sortie « B vs. A », avec la **droite d'identité (Y = X)** tracée sur l'étendue des données.

### Calculs

Pour n paires complètes (Ai, Bi), Variance retranche A1 à chaque Ai et chaque Bi (opération exacte pour des valeurs proches, qui préserve les chiffres en cas de grand décalage sans modifier aucun moment) et calcule les variances et la covariance de population (en 1/n), d'après Lin (1989 ; erratum Lin, 2000) :

```
moyennes               Ā = Σ Ai / n ;   B̄ = Σ Bi / n
variances & cov.       sA² = Σ (Ai − Ā)² / n ;   sB² = Σ (Bi − B̄)² / n
                       sAB = Σ (Ai − Ā)(Bi − B̄) / n
précision              r   = sAB / (sA · sB)
décalage d'échelle     v   = sB / sA
décalage de position   u   = (B̄ − Ā) / √(sA · sB)
exactitude             Cb  = 2 / (v + 1/v + u²)
concordance            ρc  = 2 sAB / [ sA² + sB² + (B̄ − Ā)² ] = r · Cb
```

Un décalage d'échelle v = 1 signifie des dispersions égales (v > 1 : B est plus dispersée que A) ; un décalage de position u = 0 signifie des moyennes égales (u > 0 : B donne en moyenne des valeurs plus élevées que A).

**Erreur type asymptotique et intervalle de confiance par transformation z de Fisher** (Lin, 1989 ; corrigé dans Lin, 2000 ; z = quantile d'ordre (1 + C)/2 de la loi normale centrée réduite, 1,96 pour 95 %) :

```
ES(ρc) = √{ [ (1 − r²) Cb² (1 − ρc²) + 2 Cb ρc² (1 − ρc) u² − 0,5 Cb² ρc² u⁴ ] / (n − 2) }
Z      = atanh(ρc) = ½ ln[ (1 + ρc) / (1 − ρc) ]
ES(Z)  = ES(ρc) / (1 − ρc²)
IC     = [ tanh(Z − z · ES(Z)),  tanh(Z + z · ES(Z)) ]
```

Écrire ES(ρc) avec Cb = ρc / r évite de diviser par r quand r est proche de 0. Quand toutes les paires sont identiques (ρc = 1), l'intervalle vaut 1 à 1.

### Lire les résultats

- Onglet « Concordance » (colonne « Value ») : « Input table », « Method A (X) », « Method B (Y) » ;
  - « Concordance correlation » : « Concordance correlation (ρc) », « 95% CI of ρc » et « Standard error (asymptotic) » ;
  - « Components (ρc = r × Cb) » : « Pearson r (precision) », « Bias correction factor Cb (accuracy) », « Scale shift (SD B / SD A) » et « Location shift » ;
  - « Sample size » : « Number of pairs » et « Pairs left out (a value is missing) ».
- Onglet « Résumé des résultats » : ρc avec son intervalle, r, Cb et l'origine principale de l'écart par rapport à l'accord parfait (dispersion aléatoire ou biais systématique / d'échelle).
- Table de sortie « B vs. A » : X = Méthode A, Y = Méthode B, tracée avec la droite d'identité Y = X.

### Exemple travaillé

Sur la table de Bland et Altman (1986) comparant Wright et Mini Wright ci-dessus (n = 17 sujets), avec les options par défaut (Méthode A = Wright, Méthode B = Mini Wright), Variance affiche :

```
Concordance                             Value
Concordance correlation (ρc)            0.9427
95% CI of ρc                            0.8505 to 0.9787
Standard error (asymptotic)             0.02862
Pearson r (precision)                   0.9433
Bias correction factor Cb (accuracy)    0.9994
Scale shift (SD B / SD A)               0.9725
Location shift                          0.01903
Number of pairs                         17
Pairs left out (a value is missing)     0
```

**À la main :**

```
Ā = 450,35,  B̄ = 452,47,  sA² = 12 732,82 (sA = 112,84),  sB² = 12 042,37 (sB = 109,74),  sAB = 11 680,42
r  = 11 680,42 / (112,84 × 109,74) = 0,9433
v  = 109,74 / 112,84 = 0,9725 ;   u = (452,47 − 450,35) / √(112,84 × 109,74) = 0,01903
Cb = 2 / (0,9725 + 1/0,9725 + 0,01903²) = 2 / 2,0011 = 0,9994
ρc = 0,9433 × 0,9994 = 0,9427
```

**Interprétation.** L'exactitude est presque parfaite (Cb = 0,9994, décalage de position minuscule u = 0,019 et décalage d'échelle v = 0,97) : les deux débitmètres s'accordent en moyenne et ont presque la même dispersion. Presque tout l'écart à ρc = 1 vient de la dispersion aléatoire entre sujets (r = 0,943). Même avec ρc = 0,94, les limites de Bland-Altman ci-dessus (−78 à +74 l/min) montrent que deux mesures individuelles peuvent encore beaucoup différer : ρc résume l'accord relatif, pas la taille absolue des écarts individuels.

### Rédiger les résultats

« Chez 17 sujets, le coefficient de corrélation de concordance de Lin entre le débitmètre de Wright et le mini-débitmètre valait ρc = 0,943 (IC 95 % 0,851 à 0,979), associant une précision r = 0,943 et une exactitude Cb = 0,999 (décalage d'échelle 0,97, décalage de position 0,02). »

### Pièges fréquents

- **Juger l'interchangeabilité clinique sur ρc seul** : un ρc élevé (comme 0,94 ci-dessus) peut coexister avec des écarts individuels inacceptables en pratique ; examinez toujours aussi les limites d'agrément de Bland-Altman.
- **Comparer ρc entre études d'étendues différentes** : élargir l'étendue des sujets élève ρc sans améliorer la méthode.
- **Ignorer Cb, v et u** : ρc = 0,70 dû au bruit aléatoire (r = 0,70, Cb = 1,00) n'appelle pas le même remède que ρc = 0,70 dû à un biais d'étalonnage (r = 0,99, Cb = 0,71).
- **Se fier à l'intervalle asymptotique avec très peu de paires** : pour n < 10, l'intervalle par transformation z n'est qu'approché.

---

## Régression de Passing-Bablok

Quand on compare un nouveau dosage ou appareil (Y) à une méthode de référence (X), les deux mesures comportent une erreur et les données cliniques contiennent souvent des valeurs asymétriques ou quelques valeurs aberrantes. La régression ordinaire par moindres carrés sous-estime la pente dès que X a une erreur de mesure, et les moindres carrés comme la régression de Deming peuvent être fortement tirés par une seule mesure aberrante. La régression de Passing-Bablok (Passing et Bablok, 1983) est une méthode non paramétrique qui estime la droite Y = a + b X par la **médiane des pentes** entre toutes les paires de points, avec des intervalles de confiance sans hypothèse de distribution pour la pente et l'ordonnée à l'origine et un **test cusum de linéarité**.

### Quand l'utiliser

- Deux méthodes de mesure continues sont comparées sur les mêmes échantillons (table XY : X = méthode de référence, Y = nouvelle méthode), toutes deux comportent une erreur de mesure, et l'on souhaite tester un **biais constant** (ordonnée à l'origine ≠ 0) et un **biais proportionnel** (pente ≠ 1) sans supposer la normalité des erreurs ni une variance constante.
- Particulièrement utile en biologie clinique et en validation de méthodes lorsqu'il peut y avoir quelques valeurs aberrantes ou que la dispersion augmente avec la concentration (hétéroscédasticité).
- Complète **Concordance de Bland-Altman** (ampleur des écarts individuels), **Concordance de Lin** (concordance globale ρc) et **Régression de Deming** (chapitre 16, régression paramétrique avec erreurs sur X et Y quand les écarts-types d'erreur sont connus ou égaux et sans valeurs aberrantes).

### Hypothèses et vérifications

- **Mesures continues et relation linéaire** : la méthode suppose une relation sous-jacente linéaire entre X et Y ; examinez le nuage de points, la table de sortie « Residuals » et le **test cusum de linéarité** avant d'interpréter la pente et l'ordonnée à l'origine.
- **Aucune hypothèse de loi sur les erreurs** : ni X ni Y n'ont besoin de suivre une loi normale, et la variance d'erreur n'a pas à être constante sur toute l'étendue.
- **Au moins trois paires, deux variables non constantes** : en dessous d'une dizaine de paires, les intervalles de confiance non paramétriques deviennent très larges (et non bornés si n est trop petit pour le niveau choisi, par exemple n = 3 ou 4 à 95 %).
- **Symétrie entre X et Y** : échanger X et Y inverse la pente (1/b) et transforme l'ordonnée à l'origine (−a/b) de façon cohérente, contrairement aux moindres carrés ordinaires.

### Pas à pas dans Variance

1. Créez une table **XY** : X = méthode de référence, Y = nouvelle méthode (une ou plusieurs séries ; les réplicats sont traités comme des paires individuelles). Ou choisissez l'exemple intégré **Deux dosages du glucose avec une valeur aberrante (Passing-Bablok)**.
2. Choisissez **Analyse › Régression et courbes › Régression de Passing-Bablok**.
3. Onglet **Options** :
   - « Niveau de confiance (%) » (95 par défaut) : niveau des intervalles de confiance analytiques de la pente et de l'ordonnée à l'origine ;
   - « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**.
5. Variance crée la feuille de résultats, superpose la droite de Passing-Bablok sur le graphe XY d'entrée et produit une table XY de sortie **Residuals** (`Y − (a + b X)` en fonction de `X`).

### Calculs

Selon Passing et Bablok (1983, formulation tangente, identique à `mcr::mcreg(..., method.reg = "PaBa", method.ci = "analytical", slope.measure = "tangent")` dans R), Variance vérifie d'abord le signe de la corrélation de Kendall entre X et Y. Si la corrélation est strictement négative, Y est remplacé par −Y le temps du calcul, puis la droite et les intervalles sont symétrisés à la fin.

Pour chaque paire de points i < j, en écartant les paires identiques (`xi = xj` et `yi = yj`) :

```
S_ij = (yj − yi) / (xj − xi)        (S_ij = +∞ si xj = xi et yj ≠ yi)
```

Les pentes égales à −1 sont écartées (pour préserver la symétrie entre X et Y). Soit N le nombre de pentes restantes, rangées par ordre croissant `S_(1) ≤ … ≤ S_(N)`, et K le nombre de pentes strictement inférieures à −1 (décalage compensant la coupure en −1) :

```
pente              b = S à la position (N + 1)/2 + K
ordonnée origine   a = médiane( yi − b · xi )
abscisse origine     = −a / b
```

où une position demi-entière `m + 0,5` vaut la moyenne `½ (S_(m) + S_(m+1))`.

Un nombre décimal comme 36,6 n'est pas exact dans les nombres binaires d'un ordinateur : 36,9 − 36,6 et 37,1 − 36,8 diffèrent par leurs derniers chiffres. Avec des mesures au pas de 0,1 ou de 0,01, les pentes égales à −1 tomberaient alors au hasard d'un côté ou de l'autre de −1, ce qui décalerait un peu la pente et son intervalle. Variance calcule donc les pentes sur des nombres entiers (36,6 et 37,15 deviennent 3660 et 3715). Quand les valeurs ont trop de chiffres pour cela (des moyennes de trois réplicats, par exemple), deux valeurs plus proches que 10⁻¹² de leur taille comptent comme égales, et une pente compte comme égale à −1 quand `(xj − xi) + (yj − yi)` est nul à cette même précision. `mcr` ne prend pas cette précaution : avec des décimales, ses résultats peuvent différer légèrement de ceux de Variance. Multipliez les deux colonnes par 10, 100, etc. pour lui donner des nombres entiers, et les pentes concordent.

**Intervalles de confiance analytiques** (Passing et Bablok, 1983 ; z = quantile d'ordre (1 + C)/2 de la loi normale centrée réduite, 1,96 pour 95 %) :

```
C     = round( z · √[ n (n − 1) (2n + 5) / 18 ] )
lo,hi = (N − C + 1)/2 + K ,  (N + C + 1)/2 + K
IC(b) = [ S en lo,  S en hi ]              (non borné si lo < 1 ou hi > N)
IC(a) = [ médiane(yi − b_hi · xi),  médiane(yi − b_lo · xi) ]
```

**Test cusum de linéarité.** Les résidus sont calculés par `ri = (yi − b · xi) − a` (les valeurs à l'intérieur du bruit d'arrondi en virgule flottante, 10⁻¹² de l'échelle des données, sont traitées comme nulles afin qu'un point situé mathématiquement sur la droite ne reçoive pas de signe parasite). Soient `n+` et `n−` les nombres de résidus strictement positifs et strictement négatifs ; chaque point reçoit le score `+√(n− / n+)` si `ri > 0`, `−√(n+ / n−)` si `ri < 0`, et `0` si `ri = 0`. Les points de résidu non nul sont ordonnés selon leur projection sur la droite ajustée `Di = (xi − x1) + b (yi − y1)`. La somme cumulée des scores est évaluée à chaque valeur distincte de `Di` (des valeurs plus proches que 10⁻¹² de l'échelle des données comptent comme égales, si bien que le résultat ne dépend pas de l'ordre des lignes) :

```
H = max |cumsum(scores)| / √(n+ + n−)
```

ce qui coïncide avec la statistique de Kolmogorov-Smirnov à deux échantillons comparant les projections `Di` des points au-dessus et en dessous de la droite. La valeur P bilatérale est calculée par la loi asymptotique de Kolmogorov `P(K ≥ H)`. Une petite valeur P (P < 0,05) signale une courbure significative : une droite ne décrit pas bien la comparaison.

### Lire les résultats

- Onglet « Main results » (une colonne par série XY) :
  - « Fitted parameters » : « Slope », « Y-intercept », « X-intercept » ;
  - « 95% CI » : « Slope » et « Y-intercept ». Si l'intervalle de confiance de la pente exclut 1, il existe un **biais proportionnel** ; si l'intervalle de l'ordonnée à l'origine exclut 0, il existe un **biais constant**. Lorsque l'échantillon est trop petit pour borner l'intervalle, Variance affiche « (Very wide) » ;
  - « Linearity (cusum test) » : « Cusum statistic H », « P value », « Significance » ;
  - « Data » : « Number of XY pairs », « Valid pairwise slopes ».
- Onglet « Résumé des résultats » : résume le biais proportionnel (pente vs 1), le biais constant (ordonnée à l'origine vs 0) et le test cusum de linéarité.
- Table de sortie « Residuals » : résidus verticaux `y − (a + b x)` en fonction de X, prêts à tracer.

### Exemple travaillé

Jeu d'exemple XY intégré **Deux dosages du glucose avec une valeur aberrante (Passing-Bablok)** : glycémie (mg/dL) mesurée chez 20 patients par une méthode de référence de laboratoire (X, 68 à 265 mg/dL) et un lecteur portable (Y), où le patient 19 (250 vs 298 mg/dL) est nettement aberrant. Avec les options par défaut (IC à 95 %), Variance affiche :

```
Main results                 Point-of-care meter (mg/dL)
Fitted parameters
Slope                        1.061
Y-intercept                  -4.574
X-intercept                  4.312
95% CI
Slope                        1.041 to 1.09
Y-intercept                  -7.757 to -1.756
Linearity (cusum test)
Cusum statistic H            0.4472
P value                      0.9883
Significance                 ns
Data
Number of XY pairs           20
Valid pairwise slopes        190
```

**Comparaison avec les moindres carrés ordinaires.** Sur les mêmes 20 patients, la régression linéaire simple donne une pente de 1,105 et une ordonnée à l'origine de −9,354 : la seule valeur aberrante en (250, 298) fait nettement basculer la droite des moindres carrés vers le haut. La régression de Passing-Bablok (pente 1,061, ordonnée −4,574) est à peine déplacée, car seules 19 des 190 pentes entre paires font intervenir le patient 19.

**Interprétation.** La linéarité est bien compatible avec les données (cusum H = 0,447, P = 0,99). L'IC à 95 % de la pente (1,041 à 1,090) exclut 1 et celui de l'ordonnée à l'origine (−7,76 à −1,76 mg/dL) exclut 0 : le lecteur portable présente un léger décalage constant négatif (−4,6 mg/dL) associé à un biais proportionnel de +6,1 % sur toute l'étendue des glycémies.

### Rédiger les résultats

« Chez 20 patients (68 à 265 mg/dL), la régression de Passing-Bablok comparant le lecteur portable au dosage de référence du glucose a donné Y = −4,57 + 1,061 X (IC 95 % de la pente : 1,041 à 1,090 ; IC 95 % de l'ordonnée à l'origine : −7,76 à −1,76 mg/dL), indiquant à la fois un faible décalage constant et un biais proportionnel de 6 %, sans écart à la linéarité (test cusum H = 0,45, P = 0,99). »

### Pièges fréquents

- **Négliger un test cusum significatif** : si la relation est courbe (P < 0,05), la pente et l'ordonnée à l'origine d'une droite sont trompeuses ; examinez le nuage de points et la table de sortie Residuals.
- **Attendre un IC étroit sur un petit échantillon** : avec moins de 10 paires, les intervalles non paramétriques sont très larges (et non bornés pour n = 3 ou 4 à 95 %) ; Passing et Bablok (1984) recommandent au moins 30 à 50 paires pour une comparaison de méthodes de routine.
- **Confondre Passing-Bablok et Bland-Altman** : Passing-Bablok détecte les biais systématiques constant et proportionnel, tandis que Bland-Altman quantifie jusqu'où deux mesures individuelles peuvent diverger. Utilisez les deux ensemble.
- **L'appliquer à des variables discrètes ou fortement ex aequo** : lorsque X et Y ne prennent que quelques valeurs discrètes, de nombreuses pentes valent 0, ∞ ou sont indéfinies ; pour des notes ordinales, utilisez le kappa pondéré (chapitre 22).

---

## Courbe ROC

Un test diagnostique quantitatif (dosage d'un marqueur, score) déclare un sujet positif quand sa valeur dépasse un seuil. Chaque seuil a sa sensibilité (proportion des malades déclarés positifs) et sa spécificité (proportion des non-malades déclarés négatifs) ; abaisser le seuil augmente la première et diminue la seconde. La courbe ROC (« receiver operating characteristic ») trace la sensibilité en fonction de 1 − spécificité pour tous les seuils possibles ; son aire résume la capacité du test à séparer les deux populations. Variance calcule la courbe, son aire (avec erreur type, intervalle de confiance et P) et, pour chaque seuil, la sensibilité, la spécificité et le rapport de vraisemblance.

### Quand l'utiliser

- Évaluer un marqueur continu ou ordinal qui doit distinguer deux états connus par une **méthode de référence** : malades et non-malades, répondeurs et non-répondeurs.
- Décrire tous les compromis entre sensibilité et spécificité avant de choisir un seuil.
- Pour un score qui combine plusieurs variables, utilisez la régression logistique, qui donne sa propre courbe ROC (chapitre 16) ; pour un test déjà binaire, une table de contingence 2 × 2 donne sensibilité, spécificité et valeurs prédictives (chapitre 15).

### Sensibilité, spécificité et valeurs prédictives

Pour un seuil c, un sujet est déclaré positif si sa valeur est > c :

```
                       patients (malades)       contrôles (non-malades)
test positif (> c)     VP  vrais positifs       FP  faux positifs
test négatif (≤ c)     FN  faux négatifs        VN  vrais négatifs

sensibilité   Se = VP / (VP + FN)              spécificité   Sp = VN / (VN + FP)
rapports de vraisemblance     RV+ = Se / (1 − Sp)        RV− = (1 − Se) / Sp
```

Le clinicien a besoin des **valeurs prédictives** : probabilité d'être malade si le test est positif (VPP), de ne pas l'être s'il est négatif (VPN). Contrairement à Se et Sp, elles dépendent de la prévalence p de la maladie dans la population où le test sera employé :

```
VPP = Se · p / [ Se · p + (1 − Sp) · (1 − p) ]
VPN = Sp · (1 − p) / [ Sp · (1 − p) + (1 − Se) · p ]
cote après le test = cote avant le test × RV      (cote = p / (1 − p) ; RV+ si positif, RV− si négatif)
```

Quand la maladie est rare, même un bon test donne surtout des faux positifs (voir l'exemple). Variance donne RV+ et RV− pour chaque seuil, mais pas les valeurs prédictives, qui dépendent de la prévalence : calculez-les à partir du tableau des seuils. La proportion de patients dans vos données n'estime la prévalence que pour une série consécutive de sujets, pas pour des malades et des témoins recrutés séparément.

### Hypothèses et vérifications

- **Référence fiable, appliquée à tous** : l'état de chaque sujet est établi par une méthode de référence indépendante du test étudié, appliquée quel que soit son résultat (sinon, biais de vérification).
- **Spectre représentatif** : comparer des malades graves à des témoins sains surestime la discrimination (biais de spectre).
- **Une valeur par sujet**, sujets indépendants.
- **Sens du test** : par défaut, Variance suppose que les patients ont des valeurs **plus élevées** que les contrôles (positif = valeur > seuil). Si le marqueur baisse avec la maladie, choisissez « Des valeurs plus basses que les témoins » dans la liste « Les patients ont » : un sujet est alors positif sous le seuil, et les seuils s'affichent « < c ». Sans cela, l'aire serait inférieure à 0,5.
- **Effectifs suffisants** : la précision de la sensibilité dépend du nombre de patients, celle de la spécificité du nombre de contrôles ; l'erreur type de l'aire, approximation normale, est fragile avec de petits groupes ou une aire proche de 1.

### Pas à pas dans Variance

1. Créez une table **Un facteur** à deux colonnes : les valeurs des contrôles (non-malades) et celles des patients (malades). Les colonnes peuvent avoir des longueurs différentes ; les cellules vides sont ignorées.
2. Choisissez **Analyse › Accord et diagnostic › Courbe ROC**.
3. Onglet **Options** de la fenêtre « Courbe ROC - Paramètres » :
  - « Valeurs des témoins » et « Valeurs des patients » : les deux colonnes (par défaut, la première et la deuxième colonne cochées) ;
  - « Les patients ont » : « Des valeurs plus élevées que les témoins » (par défaut) ou « Des valeurs plus basses que les témoins » (voir Hypothèses) ;
  - « IC de l’aire » : « Type score (recommandé) » (par défaut) ou « Wald : aire ± z·ES » (voir Calculs) ;
  - « Intervalles de confiance de la sensibilité et de la spécificité » : « Score de Wilson » (par défaut) ou « Clopper-Pearson » ;
  - « Présenter les résultats en pourcentages » (cochée) : sensibilité, spécificité et courbe en pourcentages plutôt qu'en fractions (l'aire reste une fraction) ;
  - « Niveau de confiance (%) » (95 par défaut) : niveau de tous les intervalles de confiance ;
  - « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données**, puis **OK**. Un groupe sans valeur arrête l'analyse (« not enough data: both controls and patients are needed »).
5. Variance crée la feuille de résultats et un graphe XY (lignes) de la table de sortie « ROC curve », avec la diagonale du hasard (de 0 à 100 %), où l'aire vaut 0,5.

### Calculs

**Seuils.** Les valeurs des deux groupes sont réunies, triées et dédoublonnées. Les seuils sont les milieux de deux valeurs distinctes consécutives, plus un seuil sous la plus petite valeur et un au-dessus de la plus grande. Pour chaque seuil c :

```
Se(c)  = (nombre de patients de valeur > c) / nP
Sp(c)  = (nombre de contrôles de valeur ≤ c) / nC
RV+(c) = Se(c) / (1 − Sp(c))            (non défini si Sp = 1 : cellule vide)
```

**Intervalles de Se et Sp.** Chaque proportion x/n reçoit un intervalle binomial (z = quantile d'ordre (1 + C)/2 de la loi normale, 1,96 pour C = 95 % ; α = 1 − C) :

```
« Score de Wilson » : intervalle du score de Wilson, sans correction de continuité
    p = x/n      centre = (p + z²/(2n)) / (1 + z²/n)
    demi-largeur = z / (1 + z²/n) · √( p(1 − p)/n + z²/(4n²) )
« Clopper-Pearson » (exact) :
    borne basse = quantile α/2 de la loi Bêta(x, n − x + 1)        (0 si x = 0)
    borne haute = quantile 1 − α/2 de la loi Bêta(x + 1, n − x)    (1 si x = n)
```

L'intervalle de Wilson, recommandé par Brown, Cai et DasGupta (2001), a une couverture proche du niveau annoncé ; celui de Clopper-Pearson garantit au moins ce niveau, mais il est plus large.

**Aire sous la courbe.** L'aire A est la statistique de Mann-Whitney : la proportion des paires (patient, contrôle) où le patient a la valeur la plus élevée, les ex aequo comptant pour ½. Elle égale l'aire sous la courbe ROC empirique calculée par la méthode des trapèzes, et c'est la probabilité qu'un patient tiré au hasard ait une valeur plus élevée qu'un contrôle tiré au hasard. Le U du test de Mann-Whitney (chapitre 14), le plus petit des deux, vaut nP · nC · (1 − A) quand A ≥ 0,5.

**Erreur type, intervalle et P** (Hanley et McNeil, 1982) :

```
Q1 = A / (2 − A)          Q2 = 2A² / (1 + A)
ES(A) = √{ [ A(1 − A) + (nP − 1)(Q1 − A²) + (nC − 1)(Q2 − A²) ] / (nP · nC) }
IC de type score (par défaut) : les deux aires θ telles que |A − θ| = z · ES(θ),
      ES(θ) étant la formule ci-dessus évaluée en θ (et non en A) ; θ < A et θ > A
IC de Wald (option) :  A ± z · ES(A), ramené dans [0 ; 1]
P :   z = (A − 0,5) / ES0       P bilatéral = 2 · [1 − Φ(|z|)]
      ES0² = [ (N + 1) − Σ(t³ − t) / (N(N − 1)) ] / (12 · nP · nC)      N = nP + nC
      (variance de l'aire sous l'hypothèse A = 0,5 ; t : effectif de chaque groupe d'ex aequo)
```

Q1 et Q2 sont des approximations de Hanley et McNeil, établies pour des distributions exponentielles et raisonnables pour d'autres formes. L'intervalle de Wald, symétrique, couvre mal la vraie aire quand A est proche de 1 avec de petits effectifs : l'erreur type, calculée en A, y est trop petite, et l'intervalle se réduit à « 1 to 1 » quand A = 1. L'intervalle de type score (dans l'esprit des méthodes étudiées par Newcombe, 2006) évalue l'erreur type à chaque borne : il reste dans [0 ; 1], il est asymétrique (plus long du côté de 0,5) et garde une largeur quand A = 1 (borne haute 1, borne basse < 1). Variance ne propose ni la variance non paramétrique de DeLong et al. (1988), ni intervalle par bootstrap. Le P, lui, utilise la variance de l'aire sous l'hypothèse A = 0,5 : c'est exactement l'approximation normale du test de Mann-Whitney (chapitre 14), correction des ex aequo comprise, qui éprouve la même absence de discrimination. Avec de petits effectifs, le P exact de Mann-Whitney (chapitre 14) est plus précis.

### Lire les résultats

- Onglet « Area under the ROC curve » : « Area » (0,5 : pas de discrimination ; 1 : séparation parfaite ; moins de 0,5 : test inversé, voir Hypothèses), « Std. Error », « 95% CI », « P value » (hypothèse A = 0,5) ; sous « Data », « Controls (Negative) » et « Patients (Positive) », les effectifs nC et nP ; sous « Youden index », « Maximum Youden index » et le « Cutoff » où il est atteint.
- Onglet « Sensitivity and specificity » : une ligne par seuil, libellée « > c », du seuil le plus élevé (sensibilité faible, spécificité élevée) au plus bas ; colonnes « Sensitivity », « 95% CI », « Specificity », « 95% CI » (en pourcentages si l'option est cochée) « Likelihood ratio » (RV+, vide quand la spécificité vaut 100 %), « Likelihood ratio (negative) » (RV−) et « Youden index » (J = Se + Sp − 1, en fraction). Les deux seuils extrêmes, au-delà de toutes les valeurs, n'y figurent pas.
- Table de sortie « ROC curve » : X = « 100% - Specificity% », Y = « Sensitivity% » (« 1 - Specificity » et « Sensitivity » en fractions), de (0, 0) à (100, 100).

Hosmer, Lemeshow et Sturdivant (2013) qualifient une aire de 0,7 à 0,8 d'acceptable, de 0,8 à 0,9 d'excellente et de 0,9 ou plus d'exceptionnelle. Ces repères sont conventionnels : l'utilité d'un test se juge dans la zone de la courbe qui compte pour l'usage prévu.

Le dernier onglet, « Résumé des résultats », énonce en phrases l'aire sous la courbe avec son intervalle de confiance (0,5 : aucune discrimination, 1 : discrimination parfaite), la valeur P du test d'une aire de 0,5 et, quand il est calculé, le seuil qui maximise l'indice de Youden.

### Choisir un seuil

Variance donne l'indice de Youden de chaque seuil et son maximum, mais aucun seuil n'est « optimal » dans l'absolu ; le choix dépend de l'usage :

- **Indice de Youden** (1950) : J = Se + Sp − 1 (colonne « Youden index ») ; le seuil qui maximise J correspond au point de la courbe le plus éloigné de la diagonale. Il pèse également faux positifs et faux négatifs, quelle que soit la prévalence.
- **Conséquences des erreurs** : on privilégie la sensibilité quand manquer un malade est grave (dépistage d'une maladie curable), la spécificité quand un faux positif entraîne un traitement lourd (confirmation). Zweig et Campbell (1993) montrent que le seuil le plus favorable se situe là où la pente de la courbe vaut (1 − p)/p × (coût d'un faux positif / coût d'un faux négatif).
- **Seuil fixé a priori ou validé** : un seuil choisi sur les données mêmes, par exemple celui qui maximise J, surestime la sensibilité et la spécificité qu'on observera chez de nouveaux sujets, surtout dans un petit échantillon. Prenez un seuil fixé à l'avance (littérature, protocole), ou validez le vôtre sur d'autres données (second échantillon, validation croisée), et donnez sa sensibilité et sa spécificité avec leurs intervalles.

### Exemple travaillé

Exemple « Deux groupes (test t) » (fenêtre Démarrer, type **Un facteur**, « Exemple ») : une variable mesurée chez 12 souris « Wild type » et 10 souris « Knock-out ». Peut-on reconnaître les knock-out par cette mesure ? Réglages par défaut (contrôles = Wild type, patients = Knock-out) ; valeurs triées :

```
Wild type   4.432  4.836  5.128  5.206  5.235  5.238  5.303  5.348  5.378  5.584  5.605  5.718
Knock-out   5.578  5.928  6.113  6.222  6.26   6.778  7.028  7.034  7.058  7.277
```

Variance affiche :

```
Area under the ROC curve
Area                   0.975
Std. Error             0.03675
95% CI                 0.7688 to 0.9976
P value                0.0002
Data
Controls (Negative)    12
Patients (Positive)    10
```

et, dans l'onglet « Sensitivity and specificity » (extrait ; 21 seuils en tout) :

```
           Sensitivity  95% CI          Specificity  95% CI          Likelihood ratio
> 6.0205   80           49.02 to 94.33  100          75.75 to 100
> 5.823    90           59.58 to 98.21  100          75.75 to 100
> 5.6615   90           59.58 to 98.21  91.67        64.61 to 98.51  10.8
> 5.5945   90           59.58 to 98.21  83.33        55.2 to 95.3    5.4
> 5.581    90           59.58 to 98.21  75           46.77 to 91.11  3.6
> 5.478    100          72.25 to 100    75           46.77 to 91.11  4
```

**À la main.** Seul le knock-out 5,578 est dépassé par des souris sauvages (5,584, 5,605 et 5,718) : 3 paires perdues sur 12 × 10 = 120, donc A = 117/120 = 0,975.

```
Q1 = 0,975 / 1,025 = 0,95122       Q2 = 2 × 0,950625 / 1,975 = 0,96266       A² = 0,950625
ES = √{ [0,024375 + 9 × 0,000595 + 11 × 0,012033] / 120 } = √(0,16209 / 120) = 0,03675
IC 95 % de type score : θ = 0,7688 (ES(θ) = 0,10519 ; 0,975 − 0,7688 = 1,96 × 0,10519)
                        et θ = 0,9976 (ES(θ) = 0,01151 ; 0,9976 − 0,975 = 1,96 × 0,01151)
IC de Wald (option) = 0,975 ± 1,96 × 0,03675 = 0,903 à 1,047, ramené à 0,903 à 1
ES0 = √(23 / (12 × 10 × 12)) = 0,1264 (pas d'ex aequo)
z = 0,475 / 0,1264 = 3,76           P = 0,00017

seuil 5,823 (milieu de 5,718 et 5,928) :  Se = 9/10 = 0,90      Sp = 12/12 = 1
Wilson pour 9/10 :  centre = (0,9 + 0,19207) / 1,38415 = 0,78899
                    demi-largeur = 1,41601 × √(0,009 + 0,0096036) = 0,19314
                    IC 95 % = 0,5958 à 0,9821
```

Indice de Youden : J = 90 + 100 − 100 = 90 % au seuil 5,823, le maximum du tableau (80 % à 6,0205 ; 81,7 % à 5,6615 ; 75 % à 5,478).

**Interprétation.** Les deux distributions se recouvrent à peine (A = 0,975). Mais le seuil 5,823, choisi sur ces 22 souris, reste à valider : sa spécificité de 100 % ne repose que sur 12 contrôles (IC 95 % 75,8 à 100 %). Le P de Variance (z = 12,9) exagère la certitude ; le test de Mann-Whitney sur les mêmes colonnes (U = 3) donne un P exact de 0,00002, à rapporter.

**Valeurs prédictives.** Au seuil 5,6615 (Se = 0,90 ; Sp = 0,917 ; RV+ = 10,8 ; RV− = 0,10 / 0,917 = 0,109) :

```
prévalence 45 % (10/22, comme dans l'échantillon) :   VPP = 0,90      VPN = 0,917
prévalence 5 % :   cote avant = 0,05 / 0,95 = 0,0526     cote après = 0,0526 × 10,8 = 0,568
                   VPP = 0,568 / 1,568 = 0,362           VPN = 0,994
```

Avec 5 % de knock-out parmi les animaux testés, un résultat positif ne serait juste qu'une fois sur trois environ.

### Rédiger les résultats

« La mesure distinguait les souris knock-out (n = 10) des souris sauvages (n = 12) : aire sous la courbe ROC 0,975 (IC 95 % de type score 0,77 à 0,998, erreur type de Hanley et McNeil), test de Mann-Whitney P = 0,0002 (approximation normale). Au seuil de 5,82, choisi sur ces données par l'indice de Youden et donc à valider, la sensibilité était de 90 % (IC 95 % de Wilson 60 à 98 %) et la spécificité de 100 % (76 à 100 %). »

### Pièges fréquents

- **Confondre sensibilité et valeur prédictive positive** : la seconde dépend de la prévalence et chute quand la maladie est rare.
- **Optimiser le seuil sur les données qui servent à l'évaluer** (voir « Choisir un seuil »).
- **Aire inférieure à 0,5** : le sens du test est inversé (voir Hypothèses) ; ce n'est pas un test « significatif ».
- **Se contenter du P de l'aire** : « mieux que le hasard » ne rend pas un test utile ; ce P est en outre trop petit (voir Calculs).
- **Comparer deux tests par le chevauchement des IC de leurs aires** : utilisez **Comparer des courbes ROC (DeLong)** (ci-dessous), qui tient compte de la corrélation quand les marqueurs sont mesurés chez les mêmes sujets.
- **Juger un test sur sa seule aire** : deux courbes de même aire peuvent différer dans la zone utile (haute sensibilité pour un dépistage, haute spécificité pour une confirmation).

---

## Comparer des courbes ROC (DeLong)

Lorsque deux marqueurs diagnostiques ou plus sont mesurés chez les mêmes patients — ou qu'un marqueur est évalué dans des groupes indépendants —, comparer leurs aires sous la courbe ROC (AUC) en regardant si leurs intervalles de confiance se chevauchent n'est pas valide. Chez les mêmes sujets, les marqueurs sont généralement corrélés : leur différence a une erreur type plus petite que s'ils provenaient de cohortes distinctes. Le **test de DeLong** (DeLong, DeLong et Clarke-Pearson, 1988) estime de manière non paramétrique la matrice de variance-covariance des AUC empiriques, sans hypothèse de distribution sur les marqueurs.

### Quand l'utiliser

- **Courbes ROC corrélées (appariées)** : deux biomarqueurs, scores ou modèles ou plus mesurés chez les **mêmes sujets**, avec une colonne binaire de diagnostic.
- **Courbes ROC indépendantes (non appariées)** : un même marqueur comparé entre **deux groupes indépendants ou plus** (centres hospitaliers, tranches d'âge, sexes).
- À partir de trois courbes, Variance ajoute le test global du khi-deux de DeLong (égalité de toutes les AUC) aux comparaisons par paires avec la correction de multiplicité choisie.

### Hypothèses et vérifications

- **Diagnostic binaire** : la colonne de diagnostic contient 0 (témoin) et 1 (malade), ou deux catégories.
- **Cas complets en plan apparié** : un sujet à qui il manque l'un des marqueurs sélectionnés (ou le diagnostic) est écarté de **toutes** les courbes, afin que chaque AUC porte sur la même cohorte. Le nombre de sujets écartés est affiché.
- **Au moins deux témoins et deux malades par courbe** : la variance de DeLong divise par `n_témoins − 1` et `n_malades − 1`. Avec un seul témoin ou un seul malade, l'AUC reste calculée, mais l'erreur type, les intervalles et les P ne sont pas définis.
- **Sens fixé à l'avance** : précisez si les malades ont des valeurs plus élevées ou plus basses. Le réglage « Automatique par courbe » choisit le sens donnant une AUC ≥ 0,5 pour chaque courbe ; sur les mêmes données, ce choix est optimiste et signalé dans les résultats.
- **Cas limite AUC = 1 ou 0** : lorsque malades et témoins ne se recouvrent pas du tout (AUC = 1), la variance empirique de DeLong vaut 0 et l'intervalle de Wald se réduit à 1 à 1 ; interprétez avec prudence.

### Pas à pas dans Variance

1. Créez une table **Variables multiples** : une ligne par sujet, une colonne pour le diagnostic binaire (0/1 ou deux catégories) et soit une colonne numérique par marqueur (plan apparié), soit une colonne marqueur et une colonne de groupe (groupes indépendants). Vous pouvez aussi ouvrir l'exemple intégré **Trois biomarqueurs cardiaques chez les mêmes patients (comparaison de courbes ROC)**.
2. Choisissez **Analyse › Accord et diagnostic › Comparer des courbes ROC (DeLong)**.
3. Onglet **Plan expérimental** :
   - « Plan expérimental » : « Plusieurs marqueurs mesurés chez les mêmes sujets » (par défaut) ou « Un marqueur dans des groupes indépendants » ;
   - « Variable de diagnostic (0 = témoin, 1 = malade) » ;
   - Plan apparié : « Marqueurs à comparer » (laissez vide pour inclure toutes les autres variables numériques) ;
   - Groupes indépendants : « Variable marqueur » et « Variable de groupe ».
4. Onglet **Options** :
   - « Les patients ont » : « Des valeurs plus élevées que les témoins » (par défaut), « Des valeurs plus basses que les témoins », ou « Automatique par courbe (optimiste) » ;
   - « Correction des comparaisons multiples » pour les P par paires : Holm (par défaut), Bonferroni, Holm-Šídák, Benjamini-Hochberg (FDR) ou Aucune ;
   - « Tracer la sensibilité et la spécificité en pourcentages », « Niveau de confiance (%) », « Seuil de significativité (alpha) ».
5. Cliquez sur **OK**. Variance crée la feuille de résultats et un graphe XY superposant toutes les courbes ROC avec la diagonale de référence.

### Calculs

Pour chaque courbe comptant `n_P` malades (`x_1, …, x_{nP}`) et `n_C` témoins (`y_1, …, y_{nC}`), Variance calcule les valeurs de placement de DeLong (Sun et Xu, 2014) :

```
V10(x_i) = (1 / n_C) Σ_j ψ(x_i, y_j)       V01(y_j) = (1 / n_P) Σ_i ψ(x_i, y_j)
avec ψ(x, y) = 1 si x > y,  0,5 si x = y,  0 si x < y
AUC = θ = moyenne(V10) = moyenne(V01)
```

Avec au moins deux témoins et deux malades, la covariance entre les courbes `r` et `s` chez les mêmes sujets vaut :

```
S10[r, s] = Σ_i (V10_r[i] − θ_r)(V10_s[i] − θ_s) / (n_P − 1)
S01[r, s] = Σ_j (V01_r[j] − θ_r)(V01_s[j] − θ_s) / (n_C − 1)
S[r, s]   = S10[r, s] / n_P + S01[r, s] / n_C
```

L'erreur type de DeLong de la courbe `r` est `ES_r = √S[r, r]`, avec l'intervalle de Wald `θ_r ± z · ES_r` borné à `[0, 1]`.

**Comparaisons par paires (`θ_i − θ_j`) :**

- **Courbes appariées** : `ES(θ_i − θ_j) = √(S[i, i] + S[j, j] − 2 S[i, j])` (calculée directement sur les différences de placements `V10_i − V10_j` et `V01_i − V01_j` afin que deux marqueurs identiques donnent exactement 0), `z = (θ_i − θ_j) / ES`, valeur P normale bilatérale `2 · Φ(−|z|)` et IC de Wald `(θ_i − θ_j) ± z* · ES`.
- **Courbes indépendantes** : `v_i = S[i, i]`, `v_j = S[j, j]`, `ES = √(v_i + v_j)`, `t = (θ_i − θ_j) / ES`, comparé à une loi de Student aux degrés de liberté de Welch-Satterthwaite `ddl = (v_i + v_j)² / [ v_i² / (N_i − 1) + v_j² / (N_j − 1) ]`, avec `N_i = n_{Ci} + n_{Pi}`, comme `pROC::roc.test(..., method = "delong", paired = FALSE)` dans R.

**Test global (trois courbes ou plus).** Avec la matrice de contrastes `L` de taille `(k − 1) × k` comparant la courbe 1 aux courbes `2, …, k`, `d = L θ` et `C = L S Lᵀ` :

```
χ² = dᵀ C⁺ d       ddl = rang(C)       P = P(χ²_ddl ≥ χ²)
```

où `C⁺` est la pseudo-inverse de Moore-Penrose de `C`, afin que deux marqueurs identiques réduisent proprement le rang sans faire échouer le test.

### Lire les résultats

- Onglet « Aires sous les courbes ROC » : AUC, erreur type de DeLong, intervalle de confiance, effectifs témoins et malades, sens retenu, nombre de sujets analysés et écartés, et avertissements éventuels.
- Onglet « Comparaisons par paires » : différence d'AUC, erreur type, intervalle de confiance, z (ou t et ddl en plan indépendant), P brut, P ajusté et résumé de significativité.
- Onglet « Test global » (à partir de trois courbes) : statistique χ² de DeLong, ddl et valeur P.
- Onglet « Matrice de covariance » (plan apparié) : matrice de covariance complète `S`.
- Table de sortie et graphe « ROC curves » : toutes les courbes superposées avec la diagonale du classifieur aléatoire.

### Exemple travaillé

Exemple Variables multiples intégré **Trois biomarqueurs cardiaques chez les mêmes patients (comparaison de courbes ROC)** : 48 patients évalués pour un syndrome coronarien aigu (24 témoins, 24 malades), avec `Troponin`, `Copeptin` et `CRP` dosés chez chacun. Avec les options par défaut (plan apparié, valeurs plus élevées chez les malades, correction de Holm, IC 95 %), Variance affiche :

```
Marqueur    AUC      Erreur type   IC 95 %              Témoins   Malades
Troponin    0,9566   0,02677       0,9041 à 1           24        24
Copeptin    0,8837   0,04908       0,7875 à 0,9799      24        24
CRP         0,6615   0,07985       0,5050 à 0,8180      24        24

Test global (DeLong) :  χ² = 14,74,  ddl = 2,  P = 0,0006

Comparaisons par paires (Holm)
Paire                    Diff     ES       IC 95 %              z       P        P adj.
Troponin vs. Copeptin    0,0729   0,0568   −0,0384 à 0,1842     1,284   0,1991   0,1991  ns
Troponin vs. CRP         0,2951   0,0793    0,1398 à 0,4505     3,723   0,0002   0,0006  ***
Copeptin vs. CRP         0,2222   0,0930    0,0399 à 0,4045     2,389   0,0169   0,0338  *
```

**Vérification depuis la matrice de covariance :** `Var(Troponin) = 0,0007168`, `Var(CRP) = 0,006376`, `Cov(Troponin, CRP) = 0,0004049`, d'où `ES(Troponin − CRP) = √(0,0007168 + 0,006376 − 2 × 0,0004049) = 0,07926` et `z = 0,2951 / 0,07926 = 3,723` (`P = 0,0002`).

**Interprétation.** La performance diagnostique varie nettement entre les trois marqueurs (P = 0,0006). La troponine (AUC 0,957) et la copeptine (AUC 0,884) dépassent toutes deux significativement la CRP (AUC 0,661 ; P ajustés par Holm = 0,0006 et 0,034). Avec 48 patients, l'avantage de la troponine sur la copeptine (+0,073 ; IC 95 % −0,038 à +0,184) n'est pas significatif (P = 0,20).

### Rédiger les résultats

« Chez 48 patients (24 malades, 24 témoins), les aires sous la courbe ROC différaient entre les trois biomarqueurs (test global de DeLong, χ² = 14,74, ddl = 2, P = 0,0006). La troponine (AUC = 0,957 ; IC 95 % 0,904 à 1,000) et la copeptine (0,884 ; 0,787 à 0,980) surpassaient toutes deux la CRP (0,661 ; 0,505 à 0,818 ; tests de DeLong appariés, P ajustés par Holm = 0,0006 et 0,034), tandis que la différence entre troponine et copeptine n'était pas significative (+0,073 ; IC 95 % −0,038 à +0,184 ; P = 0,20). »

### Pièges fréquents

- **Utiliser le test indépendant sur des marqueurs appariés** : négliger la corrélation intra-sujet fait perdre de la puissance et élargit inutilement les intervalles.
- **Laisser « Automatique par courbe » orienter des marqueurs bruités** : imposer AUC ≥ 0,5 sur les mêmes données biaise les aires vers le haut, surtout sur petits échantillons.
- **Comparer deux modèles ajustés et évalués sur le même échantillon** : le test de DeLong compare des marqueurs fixés ; comparer des modèles emboîtés ajustés sur les mêmes données relève plutôt de tests de vraisemblance ou d'une validation croisée.
- **Se fier à l'intervalle de Wald quand AUC = 1** : sans recouvrement entre malades et témoins, la variance de DeLong est identiquement nulle, quelle que soit la taille d'échantillon.

## Références

Ouvrages :

- Altman DG. *Practical Statistics for Medical Research*. Chapman & Hall, 1991.
- Hosmer DW, Lemeshow S, Sturdivant RX. *Applied Logistic Regression*, 3e éd. Wiley, 2013.
- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Pepe MS. *The Statistical Evaluation of Medical Tests for Classification and Prediction*. Oxford University Press, 2003.
- Zhou XH, Obuchowski NA, McClish DK. *Statistical Methods in Diagnostic Medicine*, 2e éd. Wiley, 2011.

Articles :

- Altman DG, Bland JM. Measurement in medicine: the analysis of method comparison studies. *The Statistician* 1983;32:307-317.
- Bland JM, Altman DG. Statistical methods for assessing agreement between two methods of clinical measurement. *Lancet* 1986;1:307-310.
- Bland JM, Altman DG. Comparing methods of measurement: why plotting difference against standard method is misleading. *Lancet* 1995;346:1085-1087.
- Bland JM, Altman DG. Measuring agreement in method comparison studies. *Statistical Methods in Medical Research* 1999;8:135-160.
- Lin LI-K. A concordance correlation coefficient to evaluate reproducibility. *Biometrics* 1989;45:255-268 (correction : *Biometrics* 2000;56:324-325).
- Passing H, Bablok W. A new biometrical procedure for testing the equality of measurements from two different analytical methods. Application of linear regression procedures for method comparison studies in clinical chemistry, Part I. *Journal of Clinical Chemistry and Clinical Biochemistry* 1983;21:709-720.
- Passing H, Bablok W. Comparison of several regression procedures for method comparison studies and determination of sample sizes. Application of linear regression procedures for method comparison studies in clinical chemistry, Part II. *Journal of Clinical Chemistry and Clinical Biochemistry* 1984;22:431-445.
- Altman DG, Bland JM. Diagnostic tests 1: sensitivity and specificity. *BMJ* 1994;308:1552.
- Altman DG, Bland JM. Diagnostic tests 2: predictive values. *BMJ* 1994;309:102.
- Altman DG, Bland JM. Diagnostic tests 3: receiver operating characteristic plots. *BMJ* 1994;309:188.
- Youden WJ. Index for rating diagnostic tests. *Cancer* 1950;3:32-35.
- Hanley JA, McNeil BJ. The meaning and use of the area under a receiver operating characteristic (ROC) curve. *Radiology* 1982;143:29-36.
- DeLong ER, DeLong DM, Clarke-Pearson DL. Comparing the areas under two or more correlated receiver operating characteristic curves: a nonparametric approach. *Biometrics* 1988;44:837-845.
- Zweig MH, Campbell G. Receiver-operating characteristic (ROC) plots: a fundamental evaluation tool in clinical medicine. *Clinical Chemistry* 1993;39:561-577.
- Wilson EB. Probable inference, the law of succession, and statistical inference. *Journal of the American Statistical Association* 1927;22:209-212.
- Clopper CJ, Pearson ES. The use of confidence or fiducial limits illustrated in the case of the binomial. *Biometrika* 1934;26:404-413.
- Brown LD, Cai TT, DasGupta A. Interval estimation for a binomial proportion. *Statistical Science* 2001;16:101-133.
- Newcombe RG. Confidence intervals for an effect size measure based on the Mann-Whitney
  statistic. Part 2: asymptotic methods and evaluation. *Statistics in Medicine*
  2006;25:559-573.
