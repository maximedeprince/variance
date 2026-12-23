# Traitement des données

Ce chapitre présente les analyses de la famille **Analyse › Préparer les données** : transformer des valeurs (**Transformation**, **Remise à l’échelle de X (concentrations)**), les normaliser (**Normalisation**), réduire le nombre de lignes (**Sous-échantillonnage des lignes**), soustraire une ligne de base ou combiner des colonnes (**Soustraction d’une ligne de base et calculs entre colonnes**), permuter lignes et jeux de données (**Transposition de la table**), exprimer chaque valeur en fraction d'un total (**Part du total**), repérer les valeurs aberrantes (**Détection des valeurs aberrantes**), et réorganiser une table à variables multiples (**Restructuration de la table**, **Filtrage des lignes et calcul de variables**). Ces analyses ne font presque aucun test statistique, mais elles décident de ce qui sera testé ensuite : une transformation, une normalisation ou le retrait d'un point changent les conclusions. Chaque section dit donc précisément ce que fait Variance, puis quand l'opération est justifiée.

Les exemples utilisent les données d'exemple de la fenêtre Démarrer (« Exemple ») : tables XY « Vitesse enzymatique vs substrat », « Dose-réponse (log de la dose, réplicats) » et « Décroissance exponentielle (cinétique) », tables Un facteur « Données appariées (avant/après) » et « Deux groupes (test t) », table Deux facteurs « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) », table Proportions « Répartition de catégories », table Variables multiples « Étude clinique (variables continues, catégorielles et issue) ».

## Principes communs

- **Les données ne sont jamais modifiées.** Chaque analyse crée une feuille de résultats qui contient un onglet de résumé et une **table de sortie** (onglet précédé de ⊞) : la table transformée, normalisée, nettoyée… Ouvrez son onglet : le bouton **Analyser ces résultats** l'analyse (elle figure aussi dans la liste **Table** de la fenêtre « Choisir une analyse », sous la forme « nom des résultats › nom de la table de sortie ») et **Tracer ces résultats** la trace ; certaines analyses (Transformation, Remise à l’échelle de X (concentrations), Normalisation, Sous-échantillonnage des lignes, Soustraction d’une ligne de base et calculs entre colonnes, Détection des valeurs aberrantes) créent ce graphe d'elles-mêmes.
- **Le lien avec les données est conservé.** Si vous corrigez une valeur de la table d'origine, la table de sortie est recalculée, ainsi que les analyses qui en dépendent (sauf si la case « Verrouiller les résultats (sans recalcul) » est cochée). Une chaîne « données › transformation › test » reste donc à jour, et la feuille de résultats garde la trace de chaque étape et de ses options (**Format › Paramètres d’analyse…**, Ctrl+Maj+A).
- **Les valeurs exclues sont ignorées.** Une valeur exclue (**Édition › Exclure ou inclure des valeurs**, Ctrl+Maj+D) ne participe à aucun calcul de ce chapitre ; elle reste visible dans la table d'origine, en bleu, suivie d'un astérisque.
- **Un résultat non défini donne une cellule vide**, sans message : logarithme d'une valeur nulle ou négative, division par zéro, racine d'un nombre négatif… Comparez toujours le nombre de valeurs avant et après l'opération.
- **Chaque analyse a un onglet « Jeux de données »** (« Jeux de données à analyser ») qui choisit les jeux de données traités, et un onglet « Options » qui contient au moins « Chiffres significatifs » (4 par défaut) et « Format des valeurs p ».

## Transformation

L'analyse Transform applique une fonction à chaque valeur de Y (et, dans une table XY, à chaque valeur de X) : logarithme, puissance, inverse, rang, score z, fonction écrite par vous, ou l'une des transformations classiques de la pharmacologie et de l'enzymologie (Lineweaver-Burk, Eadie-Hofstee, Hanes-Woolf, Scatchard, Hill, log-log). Elle produit une table de même type que la table d'origine, qui contient les jeux de données cochés, transformés.

### Quand l'utiliser

- **Pour satisfaire les hypothèses d'un test**, quand la nature des données l'indique : concentrations, titres ou niveaux d'expression asymétriques à droite, dont l'écart-type croît avec la moyenne (le logarithme rend la distribution plus symétrique et la dispersion à peu près constante) ; comptages de type Poisson (racine carrée) ; proportions strictement comprises entre 0 et 1 (logit).
- **Pour travailler à l'échelle qui a un sens.** Un effet multiplicatif (un traitement qui double l'expression) devient additif après logarithme : la différence des moyennes des log est le log du rapport des moyennes géométriques.
- **Pour changer d'unité ou d'origine** (Y × K, Y − K), mettre des variables sur une même échelle (score z), passer aux rangs, tracer un graphe linéarisé à titre d'illustration ou simuler du bruit.
- Ne l'utilisez pas pour **estimer** des paramètres à partir d'un graphe linéarisé : ajustez le modèle non linéaire aux données brutes (chapitre 17). L'exemple travaillé montre pourquoi.

### Hypothèses et vérifications

Une transformation doit être **justifiée et décidée avant d'analyser** : par la nature de la mesure, l'usage du domaine ou des données antérieures. Essayer plusieurs transformations et garder celle qui donne P < 0,05 est une forme de multiplicité cachée qui invalide le P. Après transformation, vérifiez ce que vous attendiez : symétrie et normalité des valeurs transformées ou des résidus (**Statistiques descriptives**, **Tests de normalité**, graphe QQ), écart-types comparables d'un groupe à l'autre, absence de cellules vidées. Si les données contiennent des zéros, le logarithme n'est pas défini : ajouter une constante (log(Y + 1)) est un choix arbitraire qui change les résultats.

### Pas à pas dans Variance

1. Affichez la table (XY, Un facteur, Deux facteurs, Imbriqué, Contingence ou Proportions) et choisissez **Analyse › Préparer les données › Transformation** (ou le bouton **Analyser** du ruban, puis « Transformation » dans la fenêtre « Choisir une analyse »).
2. Onglet **Transformation** :
  - « Transformation de Y » : la fonction appliquée à Y (par défaut « Y = log(Y) », logarithme décimal). La liste complète est donnée plus bas.
  - « K » : la constante utilisée par les fonctions qui la citent (1 par défaut).
  - « Fonction Y personnalisée » : l'équation utilisée quand la fonction choisie est « Personnalisée : Y = expression de X, Y et K » (par défaut `Y = Y`). Elle s'écrit dans le langage des équations de l'utilisateur (chapitre 17), avec les noms X, Y et K, par exemple `Y = asin(sqrt(Y))` ou `Y = 100*Y/K` ; un autre nom n'est pas signalé comme une erreur, mais vide toutes les cellules.
  - « Transformation de X » (tables XY seulement) : « Aucune transformation » (par défaut), « X = log(X) », « X = ln(X) », « X = 1/X », « X = sqrt(X) », « X = X * K », « X = X + K » ou « Fonction X personnalisée », avec le champ « Fonction X personnalisée » (par défaut `X = X` ; seuls X et K y ont une valeur).
3. Onglet **Pharmacologie** : « Transformations pharmacologiques » : « Aucun » (par défaut), « Eadie-Hofstee (X = Y/X, Y = Y) », « Hanes-Woolf (Y = X/Y) », « Lineweaver-Burk (X = 1/X, Y = 1/Y) », « Log-log (X = log X, Y = log Y) », « Scatchard (X = Y, Y = Y/X) » ou « Hill (X = log X, Y = log(Y/(Ymax-Y))) », avec « Ymax (graphique de Hill) » (100 par défaut).
4. Onglet **Options** : « Permuter X et Y » (décochée), « Transformer chaque réplicat (sinon la moyenne) » (cochée : chaque réplicat est transformé ; décochée : les réplicats de chaque ligne sont d'abord remplacés par leur moyenne), « Graine aléatoire (0 = automatique) » (0), puis les options d'affichage.
5. Onglet **Jeux de données** : cochez les jeux à transformer, puis **OK**.

Les fonctions de Y proposées sont les suivantes (libellés exacts) :

| Famille | Fonctions |
|---|---|
| Aucune | « Aucune transformation » |
| Constante K | « Y = Y * K », « Y = Y + K », « Y = Y - K », « Y = Y / K », « Y = K - Y », « Y = K / Y », « Y = Y ^ K », « Y = arrondi(Y, K décimales) », « Y = Y + bruit gaussien (ET = K) » |
| Puissances, logarithmes | « Y = Y au carré », « Y = racine carrée(Y) », « Y = 1/Y », « Y = log(Y) », « `Y = -1*log(Y)` », « Y = ln(Y) », « Y = log2(Y) », « Y = 10 ^ Y », « Y = e ^ Y », « Y = 2 ^ Y » |
| Proportions | « Y = logit(Y) = ln(Y/(1-Y)) », « Y = probit(Y) », « Y = arcsin(Y) » |
| Trigonométrie, divers | « Y = sin(Y) », « Y = cos(Y) », « Y = tan(Y) », « Y = abs(Y) » |
| Dans chaque jeu | « Y = rang(Y) dans chaque jeu de données », « Y = score z(Y) dans chaque jeu de données » |
| Avec X | « Y = Y / X », « Y = Y - X », « Y = Y + X », « Y = Y * X », « Y = X - Y » |
| Libre | « Personnalisée : Y = expression de X, Y et K » |

### Calculs

Pour chaque valeur, Variance procède dans cet ordre :

```
1. si « Transformer chaque réplicat (sinon la moyenne) » est décochée, les réplicats
   de chaque ligne sont remplacés par leur moyenne ;
2. sans transformation pharmacologique :
   Y' = f(Y ; X, K)            fonction de Y choisie ; X est le X de la ligne
                               (dans une table sans X : le numéro de ligne 1, 2, 3…)
   X' = g(X)                   fonction de X choisie ;
3. avec une transformation pharmacologique, celle-ci remplace les fonctions de Y et
   de X et s'applique aux valeurs d'origine :
   Lineweaver-Burk   X' = 1/X        Y' = 1/Y
   Log-log           X' = log X      Y' = log Y
   Hill              X' = log X      Y' = log( Y / (Ymax − Y) )
   Hanes-Woolf       X' = X          Y' = X / Y
   Scatchard         X' = Y          Y' = Y / X
   Eadie-Hofstee     X' = Y / X      Y' = Y
4. « Permuter X et Y » échange enfin X et Y.
```

`log` est le logarithme décimal, `ln` le logarithme népérien. Quelques fonctions demandent une précision :

- score z : z = (Y − m)/s, où m et s sont la moyenne et l'écart-type (dénominateur n − 1) de **toutes** les valeurs du jeu (toutes lignes et tous réplicats) ;
- rang : rang de la valeur parmi toutes celles du jeu (1 = la plus petite), les ex aequo recevant leur rang moyen ;
- « Y = probit(Y) » donne Φ⁻¹(Y), le quantile de la loi normale centrée réduite (sans le « + 5 » des anciennes tables de probits) ; Y doit être une proportion strictement comprise entre 0 et 1, comme pour le logit ;
- « Y = arrondi(Y, K décimales) » calcule round(Y · 10^K)/10^K avec la partie entière de K (K = −1 arrondit à la dizaine) ;
- « Y = Y + bruit gaussien (ET = K) » ajoute K · z, z tiré d'une loi normale centrée réduite. Avec « Graine aléatoire (0 = automatique) » à 0, la graine est tirée à la création de l'analyse puis conservée (un recalcul redonne le même bruit) ; changez la graine pour obtenir un autre tirage.

Eadie-Hofstee et Scatchard calculent X à partir de Y : chaque valeur (chaque réplicat, ou chaque moyenne si l'option « Transformer chaque réplicat » est décochée) devient une ligne de la table de sortie, avec son propre X, dans la colonne de son jeu de données. « Permuter X et Y » n'agit que sur une table XY d'un seul jeu ayant une seule valeur par ligne ; sinon un avertissement indique qu'elle n'a pas été appliquée.

**Tables de moyennes et d'erreurs** (moyenne et SD, SEM ou CV, avec ou sans N ; moyenne ± erreur ; limites). La fonction s'applique aux moyennes, et l'erreur suit :

```
fonction affine (Y·K, Y + K, Y − K, Y/K, K − Y, Y/X, Y − X, Y + X, Y·X, X − Y,
score z, bruit aléatoire) : Y' = a·Y + b
   moyenne' = a·moyenne + b     SD' = |a|·SD     SEM' = |a|·SEM     N inchangé
   CV' = SD' / |moyenne'| × 100 ; limites et ± transformés (inversés si a < 0)
autre fonction f (log, inverse, puissance, transformations pharmacologiques…) :
   moyenne' = f(moyenne)
   limites  = f(moyenne − erreur) et f(moyenne + erreur), rangées en haute et basse
```

Avec une fonction non affine, la table de sortie passe au format « moyenne, limite haute, limite basse » (N n'y figure plus) : le SD des valeurs transformées ne peut pas se déduire de la moyenne et du SD, et f(moyenne) n'est pas la moyenne des f(Y) (la moyenne géométrique, par exemple, n'est pas le log de la moyenne arithmétique). Le rang des moyennes ne garde pas les erreurs. Eadie-Hofstee et Scatchard demandent les valeurs individuelles. Chaque fois que c'est possible, transformez les valeurs brutes.

### Lire les résultats

L'onglet « Transformation » rappelle les choix : « Y function », « X function » et « K » (les libellés des listes) ; avec une transformation pharmacologique, « Pharmacology transform » (« Ymax » en plus pour Hill) et une ligne « Note » rappelant que les fonctions de Y et de X ne sont pas appliquées. D'autres lignes « Note » signalent le changement de format d'une table de moyennes et d'erreurs. La table de sortie (« Transform of » suivi du nom de la table) a le type de la table d'origine et ne contient que les jeux cochés ; les cellules dont le résultat n'est pas défini sont vides. Les titres ne changent pas : renommez la colonne X ou l'axe (log, 1/X…) pour que le graphe reste lisible. Variance crée un graphe en points de cette table.

### Exemple travaillé

Données : exemple XY « Vitesse enzymatique vs substrat », vitesses mesurées en double pour 8 concentrations de substrat de 0,5 à 64 µM. Dans **Transformation**, choisissez « Aucune transformation » pour Y, puis « Lineweaver-Burk (X = 1/X, Y = 1/Y) » dans l'onglet Pharmacologie. Première ligne : X = 1/0,5 = 2 ; Y = 1/9,408 = 0,10629 et 1/9,278 = 0,10778, valeurs de la table de sortie.

Lancez ensuite **Régression linéaire simple** sur cette table de sortie (16 points) : pente = 0,04950, ordonnée à l'origine = 0,008427. Comme 1/v = (Km/Vmax)·(1/[S]) + 1/Vmax :

```
Vmax = 1 / 0,008427           = 118,7
Km   = pente × Vmax = 0,04950 / 0,008427 = 5,874 µM
```

La régression non linéaire des données brutes (chapitre 17) donne Vmax = 119,8 et Km = 5,974 µM (IC à 95 % 5,669 à 6,294). Les données de l'exemple sont très précises, si bien que l'écart reste modeste (−1,7 % sur Km), mais la transformation a inversé la structure des erreurs : l'écart entre doublons vaut 0,13 en Y à 0,5 µM et 0,7 à 64 µM ; en 1/Y, il vaut 0,00149 à 1/X = 2 et 0,00006 à 1/X = 0,016. Les points les moins précis après transformation sont ceux des faibles concentrations, qui ont aussi le plus de poids sur la pente. Avec des données plus bruitées, le biais devient important.

La fonction de Y par défaut (« Y = log(Y) ») n'intervient pas : une transformation pharmacologique la remplace, et c'est bien 1/Y qui est calculé.

### Rédiger les résultats

« Les concentrations de cytokine, très asymétriques, ont été transformées en log10 avant l'analyse (transformation prévue au protocole) ; les résultats sont exprimés en moyennes géométriques avec leur IC à 95 %. » Pour un graphe linéarisé : « Km et Vmax ont été estimés par régression non linéaire ; le graphe de Lineweaver-Burk n'est présenté qu'à titre d'illustration. »

### Pièges fréquents

- **Perdre des valeurs sans le voir** : log de 0 ou d'une valeur négative, 1/0, logit de 0 ou 1 donnent des cellules vides.
- **Confondre log de la moyenne et moyenne des log** : décocher « Transformer chaque réplicat » transforme la moyenne arithmétique des réplicats, ce qui n'est pas la moyenne des réplicats transformés.
- **Rétro-transformer un écart-type** : l'antilog de la moyenne des log est une moyenne géométrique ; l'antilog d'un SD de log est un facteur multiplicatif, pas un SD.

## Remise à l’échelle de X (concentrations)

Cette analyse prépare la colonne X d'une table XY de concentrations pour une courbe dose-réponse : elle remplace la concentration nulle, change l'unité, puis prend le logarithme. Les valeurs de Y ne sont pas touchées.

### Quand l'utiliser

Les équations dose-réponse les plus utilisées (« Agoniste, log dose… », « Inhibiteur, log dose… », chapitre 17) attendent X = log(concentration). Ce choix n'est pas qu'une convention : les doses sont en général espacées géométriquement (demi-log, facteur 3 ou 10), la courbe devient une sigmoïde symétrique, et l'incertitude de LogEC50 est à peu près symétrique, alors que celle de l'EC50 ne l'est pas. Exprimer d'abord les concentrations en mol/L donne directement un LogEC50 en log M (par exemple −6,78) et un pEC50 = −LogEC50.

### Précautions

Le logarithme de 0 n'existe pas : le témoin sans agoniste ne peut pas être placé sur un axe logarithmique. Le remplacer par une petite concentration (deux ou trois unités log sous la plus faible) est une approximation : l'ajustement traite cette valeur comme une vraie dose. Elle est acceptable si la réponse y est déjà sur le plateau ; vérifiez que les résultats ne changent pas quand vous divisez la valeur de remplacement par 10. L'autre solution est de garder les concentrations telles quelles et d'utiliser une équation « Agonist, linear dose… », qui accepte X = 0.

### Pas à pas dans Variance

1. Affichez la table XY et choisissez **Analyse › Préparer les données › Remise à l’échelle de X (concentrations)**.
2. Onglet **Options** :
  - « Remplacer X = 0 par » : la valeur qui remplace les X exactement nuls (vide par défaut : pas de remplacement) ;
  - « Puis » : « Aucun changement » (par défaut), « Multiplier par K » ou « Diviser par K », avec « K » (1 par défaut) ; par exemple « Multiplier par K » avec K = 10⁻⁶ pour passer de µM en M, « Diviser par K » avec K = 10⁹ pour passer de nM en M ;
  - « Enfin » : « Ne pas prendre le logarithme », « Transformer en logarithmes (base 10) » (par défaut), « Logarithmes népériens » ou « Logarithmes en base 2 ».
3. Cliquez sur **OK**.

### Calculs et résultats

Pour chaque X : remplacement de 0 par la valeur donnée, puis multiplication ou division par K, puis logarithme. Un X dont le résultat n'est pas défini (log de 0 non remplacé, valeur négative) devient vide. L'onglet « Transform concentrations » donne « Rows transformed », le nombre de lignes qui ont un X valide après l'opération. La table de sortie (« Transformed » suivi du nom de la table) contient les jeux cochés dans l'onglet Jeux de données, avec leurs réplicats ; Variance en trace un graphe en points. Son titre de X devient « log(titre d'origine) », « ln(…) » ou « log2(…) » selon le logarithme choisi (il ne change pas sans logarithme), mais l'unité n'est pas modifiée : après « Multiplier par K » ou « Diviser par K », corrigez-la (par exemple « log[Substrate], M »).

### Exemple travaillé

Exemple XY « Vitesse enzymatique vs substrat » : X de 0,5 à 64 µM. Avec « Multiplier par K », K = 10⁻⁶, et le logarithme décimal, X devient log10(0,5 × 10⁻⁶) = −6,301 pour la première ligne et log10(64 × 10⁻⁶) = −4,194 pour la dernière ; « Rows transformed » = 8. Le titre devient « log([Substrate], µM) », alors que les valeurs sont en log M : corrigez l'unité.

Avec une série X = 0, 1, 3, 10, 30 et 100 nM : sans remplacement, « Rows transformed » = 5 et la première ligne n'a plus de X. Avec « Remplacer X = 0 par » = `0.01` et « Diviser par K », K = 10⁹, les X deviennent −11 ; −9 ; −8,523 ; −8 ; −7,523 et −7.

### Rédiger les résultats

« Les concentrations ont été converties en mol/L et transformées en log10 ; la concentration nulle a été remplacée par 10⁻¹¹ M (deux unités log sous la plus faible concentration), ce qui ne modifiait pas le LogEC50 ajusté. »

### Pièges fréquents

- Oublier la conversion d'unité : un LogEC50 calculé sur des nM diffère de 9 de celui calculé en M.
- Appliquer le logarithme à des X qui sont déjà des log (les X négatifs deviennent vides).

## Normalisation

L'analyse Normalize exprime chaque valeur d'un jeu de données en pourcentage (ou en fraction) d'une étendue de référence propre à ce jeu : une valeur qui définit 0 % et une valeur qui définit 100 %. Elle sert à comparer des courbes ou des expériences dont l'unité ou l'amplitude brute diffère (signal de fluorescence d'un jour à l'autre, nombre de cellules par puits…).

### Quand l'utiliser

- Pour exprimer une réponse en pourcentage d'une réponse de référence (réponse basale = 0 %, effet maximal d'un agoniste de référence = 100 %), avant d'ajuster par exemple « Agoniste, log dose, 0-100 %, pente 1 » (chapitre 17).
- Pour superposer sur un même graphe des expériences dont le signal brut n'est pas comparable.
- Pour exprimer chaque valeur en pourcentage du total ou de la moyenne du jeu (« Total du jeu de données », « Moyenne du jeu de données »).

### Ce que la normalisation change à l'analyse

Normaliser n'est pas neutre :

- **Les références sont traitées comme des constantes exactes.** Or la plus petite et la plus grande valeur d'un jeu sont précisément les deux mesures les plus touchées par le bruit (la plus grande de plusieurs valeurs bruitées surestime le vrai plateau). Toute l'incertitude de ces deux valeurs est reportée sur les autres, mais n'apparaît dans aucun intervalle de confiance calculé ensuite.
- **Normaliser chaque jeu sur ses propres extrêmes efface les différences d'amplitude** : si un traitement diminue l'effet maximal, la courbe normalisée sur son propre maximum remonte à 100 % et la diminution disparaît. Pour comparer des efficacités, définissez 0 % et 100 % par des **témoins communs** (option « Y = valeur ci-dessous ») ou ne normalisez pas.
- **Une valeur normalisée à 100 % n'a plus de variabilité.** Normaliser chaque expérience sur son témoin, puis comparer « traité » à « témoin » par un test t, compare des valeurs à un groupe dont l'écart-type est nul par construction. Testez plutôt les valeurs normalisées contre 100 % (test t sur un échantillon), ou mieux, analysez les rapports traité/témoin en logarithme (test t apparié sur les log).
- **Ajuster une courbe aux données normalisées** avec Bottom = 0 et Top = 100 fixés n'est légitime que si 0 % et 100 % sont bien définis par des témoins. Sinon, laissez Bottom et Top libres.

### Pas à pas dans Variance

1. Affichez la table (XY, Un facteur, Deux facteurs, Imbriqué, Contingence ou Proportions) et choisissez **Analyse › Préparer les données › Normalisation**.
2. Onglet **Options** :
  - « Définir 0 % comme » : « Minimum du jeu de données » (par défaut), « Première valeur du jeu de données » ou « Y = valeur ci-dessous », avec « Valeur de 0 % » (0 par défaut) ;
  - « Définir 100 % comme » : « Maximum du jeu de données » (par défaut), « Dernière valeur du jeu de données », « Y = valeur ci-dessous » (avec « Valeur de 100 % », 100 par défaut), « Total du jeu de données » ou « Moyenne du jeu de données » ;
  - « Présenter les résultats en fractions (sinon en pourcentages) » (décochée).

  Les réglages sans effet sont grisés : « Valeur de 0 % » et « Valeur de 100 % » ne sont actifs qu'avec « Y = valeur ci-dessous », et « Définir 0 % comme » est grisé quand 100 % est la somme ou la moyenne de toutes les valeurs (0 % vaut alors zéro).
3. Onglet **Jeux de données** : cochez les jeux à normaliser, puis **OK**.

### Calculs

Pour chaque jeu de données, Variance détermine Z (0 %) et H (100 %), puis transforme chaque valeur :

```
Y normalisé = S × (Y − Z) / (H − Z)

S = 100 (pourcentages) ou 1 (« Présenter les résultats en fractions »)
Z = plus petite valeur, première valeur, ou valeur donnée (« Valeur de 0 % »)
H = plus grande valeur, dernière valeur, ou valeur donnée (« Valeur de 100 % »)
« Total du jeu de données »     : Z = 0 et H = somme de toutes les valeurs du jeu
« Moyenne du jeu de données » : Z = 0 et H = moyenne de toutes les valeurs du jeu
```

Deux détails comptent. Avec « Total du jeu de données » et « Moyenne du jeu de données », 0 % vaut zéro (Z = 0 ; la fenêtre grise alors « Définir 0 % comme ») : on obtient le pourcentage du total ou de la moyenne. Avec des réplicats, la plus petite et la plus grande valeur sont cherchées parmi **tous** les réplicats, et la première et la dernière valeur sont les moyennes des réplicats de la première et de la dernière ligne remplies : avec les options par défaut, toutes les valeurs normalisées restent entre 0 et 100 %. Une table de moyennes et d'erreurs est normalisée sur les moyennes : la normalisation est affine (Y' = a·Y + b, avec a = 100/(H − Z)), si bien que le SD et le SEM sont multipliés par |a|, le CV recalculé et N gardé.

### Lire les résultats

L'onglet « Normalization » a une colonne par jeu de données et deux lignes : « Zero (0%) » et « One hundred (100%) », les valeurs Z et H utilisées. Vérifiez-les : ce sont elles qui définissent toute la suite. La table de sortie (« Normalized » suivi du nom de la table) a le type de la table d'origine ; Variance en trace un graphe en points reliés.

### Exemple travaillé

Exemple XY « Dose-réponse (log de la dose, réplicats) », options par défaut. L'onglet Normalization donne :

| | Control | With antagonist |
|---|---|---|
| Zero (0%) | 2,009 | 0 |
| One hundred (100%) | 103,6 | 99,92 |

Pour Control, Z = 2,009 est la plus petite valeur du jeu (troisième réplicat de X = −9) et H = 103,6 la plus grande. Le premier réplicat de X = −7 (36,67) devient 100 × (36,67 − 2,009)/(103,6 − 2,009) = 34,12 %. Pour With antagonist, Z = 0 et H = 99,92 : toutes les valeurs normalisées sont comprises entre 0 et 100 %.

Surtout, chaque courbe est ramenée à son propre maximum, si bien qu'une éventuelle baisse d'efficacité due à l'antagoniste serait effacée. Supposons maintenant que des puits témoins aient donné une réponse basale de 2 et une réponse maximale de 100 à l'agoniste de référence. Avec « Y = valeur ci-dessous » pour les deux bornes (0% value = 2, 100% value = 100), les deux courbes sont exprimées sur la même échelle : à X = −4, Control donne 98,2 ; 103,5 et 103,7 % ; With antagonist donne 95,3 ; 99,9 et 94,9 %. Les deux courbes atteignent un plateau semblable, ce qui se lit maintenant directement : l'antagoniste déplace la courbe vers la droite sans réduire l'effet maximal (les ajustements du chapitre 17 le confirment : Top = 101,4 et 99,41).

### Rédiger les résultats

« Pour chaque expérience, la réponse a été normalisée entre la réponse basale (0 %) et la réponse maximale à 10 µM d'agoniste de référence (100 %), mesurées dans des puits témoins ; la courbe a été ajustée aux valeurs normalisées avec Bottom et Top libres. »

### Pièges fréquents

- Normaliser chaque jeu sur ses propres extrêmes, puis conclure sur l'effet maximal ou le niveau de base.
- Oublier que Z et H sont des mesures bruitées traitées comme exactes.
- Comparer un témoin normalisé à 100 % (sans variabilité) à un groupe traité par un test t.
- Normaliser des réplicats sans vérifier « Zero (0%) » et « One hundred (100%) » : des valeurs hors de 0–100 % sont alors normales.

## Sous-échantillonnage des lignes

L'analyse Sous-échantillonnage des lignes réduit une table XY : soit elle ne garde que les lignes dont X est compris dans un intervalle, soit elle remplace chaque groupe de K lignes consécutives (dans l'ordre des X) par leur moyenne.

### Quand l'utiliser

- Pour isoler une partie d'une courbe avant une analyse qui ne la sélectionne pas elle-même (par exemple la phase initiale, linéaire, d'une cinétique avant une régression linéaire). La régression non linéaire n'en a pas besoin : son onglet Range ignore déjà les points hors d'un intervalle de X.
- Pour alléger une longue série (un enregistrement toutes les secondes pendant une heure) avant de la tracer.

L'intervalle doit être fixé **avant** de regarder le résultat, pour une raison expérimentale (zone de linéarité du détecteur, durée de la phase initiale). Ajuster l'intervalle jusqu'à obtenir un bel ajustement ou un P significatif est une sélection des données.

### Pas à pas dans Variance

1. Affichez la table XY et choisissez **Analyse › Préparer les données › Sous-échantillonnage des lignes**.
2. Onglet **Options** :
  - « Méthode » : « Exclure les lignes hors d’un intervalle de X » (par défaut) ou « Trier par X et moyenner les lignes K par K » ;
  - « Garder les lignes où X ≥ » et « Garder les lignes où X ≤ » : les bornes (vides par défaut : pas de borne ; les bornes elles-mêmes sont gardées) ;
  - « K (lignes à moyenner) » : 2 par défaut, de 2 à 1000.
3. Onglet **Jeux de données** : cochez les jeux à garder, puis **OK**.

### Calculs

Les lignes sans X sont écartées et les autres triées par X croissant, dans les deux méthodes. Chaque jeu de données ne garde qu'**une valeur par ligne** : la moyenne de ses réplicats (ou la moyenne saisie, pour une table de valeurs résumées). Avec « Trier par X et moyenner les lignes K par K », les lignes triées sont groupées par K consécutives, la dernière pouvant être incomplète ; le X du groupe est la moyenne de ses X, et son Y la moyenne des valeurs de ses lignes (chaque ligne compte une fois, quel que soit son nombre de réplicats ; une ligne vide est ignorée).

### Lire les résultats

L'onglet « Thin out rows » donne « Rows in result ». La table de sortie (« Pruned » suivi du nom de la table) est une table XY à une valeur par ligne et par jeu ; Variance en trace un graphe en points. Les réplicats et leur dispersion ne sont plus disponibles dans cette table : une analyse lancée ensuite ne voit que les moyennes.

### Exemple travaillé

Exemple XY « Dose-réponse (log de la dose, réplicats) », bornes −8 et −5 : « Rows in result » = 7 (X = −8 ; −7,5 ; … ; −5). À X = −8, Control vaut (5,687 + 9,269 + 5,203)/3 = 6,720.

Exemple XY « Décroissance exponentielle (cinétique) » (12 lignes en double, de 0 à 11 h), « Trier par X et moyenner les lignes K par K » avec K = 2 : 6 lignes. La première a X = (0 + 1)/2 = 0,5 et Y = (100,75 + 72,74)/2 = 86,745, moyenne des moyennes des deux premières lignes. Avec K = 5, il reste 3 lignes, en X = 2, 7 et 10,5 ; la dernière ne résume que 2 lignes (10 et 11 h).

### Rédiger les résultats

« La pente initiale a été estimée par régression linéaire sur les points de 0 à 10 min, intervalle de linéarité défini au protocole. »

### Pièges fréquents

- Choisir l'intervalle après avoir vu l'ajustement.
- Perdre les réplicats sans s'en rendre compte : le nombre de points d'une régression faite ensuite n'est plus le même.
- Traiter des points moyennés comme des mesures indépendantes (dans une série temporelle, des points voisins sont corrélés) et oublier qu'ils sont moins dispersés que les mesures d'origine.

## Soustraction d’une ligne de base et calculs entre colonnes

L'analyse Soustraction d’une ligne de base et calculs entre colonnes combine chaque valeur avec une valeur de référence, la « ligne de base » : soustraction, rapport, pourcentage, variation en pourcentage, somme ou produit. La référence est soit un jeu de données (colonne), apparié ligne par ligne, soit, pour chaque jeu, sa première ou sa dernière ligne, ou la moyenne de ses N premières ou N dernières lignes.

### Quand l'utiliser

- **Soustraire un fond** mesuré dans une colonne à part : liaison non spécifique, blanc d'absorbance, autofluorescence (« Un jeu de données (colonne) sert de ligne de base », « Différence »).
- **Retirer un niveau de départ** : signal avant stimulation (« Moyenne des N premières lignes ») ou signal résiduel en fin de cinétique (« Moyenne des N dernières lignes »).
- **Exprimer une variation** : différence individuelle après − avant dans un plan apparié, rapport F/F0 ou variation ΔF/F0 en imagerie (« Rapport », « Variation en pourcentage »).

Le choix entre différence et rapport dépend de la nature de l'artefact : un fond qui **s'ajoute** au signal se soustrait ; un facteur qui **multiplie** le signal (quantité de cellules, efficacité de chargement d'une sonde) se corrige par un rapport.

### Hypothèses et vérifications

- **La ligne de base est mesurée avec erreur.** Soustraire une valeur bruitée ajoute sa variance : si v et b sont indépendants, var(v − b) = var(v) + var(b). Une ligne de base moyennée sur N lignes ou N puits est plus précise (sa variance est divisée par N). Quand la même ligne de base est retirée de toutes les valeurs d'un jeu, son erreur se reporte sur toutes : les valeurs corrigées ne sont plus indépendantes entre elles.
- **Un rapport est instable si la référence est proche de zéro** ; il est asymétrique (doubler = +100 %, diviser par deux = −50 %) : analysez plutôt le logarithme du rapport.
- **Variation et niveau de départ sont liés.** Dans un essai comparatif, comparer les variations entre groupes est moins puissant que l'analyse de covariance de la valeur finale ajustée sur la valeur initiale (Vickers et Altman, 2001), et des sujets choisis pour une valeur initiale extrême « s'améliorent » en partie par simple régression vers la moyenne.

### Pas à pas dans Variance

1. Affichez la table (XY, Un facteur, Deux facteurs, Imbriqué, Contingence ou Proportions) et choisissez **Analyse › Préparer les données › Soustraction d’une ligne de base et calculs entre colonnes**.
2. Onglet **Options** :
  - « Ligne de base » : « Un jeu de données (colonne) sert de ligne de base » (par défaut), « Première ligne », « Dernière ligne », « Moyenne des N premières lignes » ou « Moyenne des N dernières lignes » ;
  - « Jeu de données de référence » : le jeu qui sert de référence avec la première option (par défaut le premier jeu) ;
  - « N lignes » : N pour les deux options « Moyenne des… » (3 par défaut) ;
  - « Calculer » : « Différence (valeur - ligne de base) » (par défaut), « Rapport (valeur / ligne de base) », « Pourcentage (100 * valeur / ligne de base) », « Variation en pourcentage (100 × (valeur − ligne de base) / ligne de base) », « Somme (valeur + ligne de base) » ou « Produit ».
3. Onglet **Jeux de données** : cochez les jeux à corriger, puis **OK**. Le jeu de référence n'a pas besoin d'être coché ; il ne figure pas dans le résultat.

### Calculs

```
v = une valeur d'un jeu corrigé, b = sa ligne de base
Difference          v − b              Ratio               v / b
Percentage          100 · v / b        Percent difference  100 · (v − b) / b
Sum                 v + b              Product             v · b
```

Avec un jeu de référence, b est la valeur de ce jeu **sur la même ligne et dans le même réplicat** (réplicat 1 avec réplicat 1, etc. ; si la référence a moins de réplicats, son dernier réplicat) ; si cette cellule est vide, b est la moyenne des réplicats de la référence sur cette ligne, et si la ligne de référence est vide, le résultat l'est aussi. Avec les options par lignes, chaque jeu a sa propre ligne de base : la moyenne de ses réplicats sur la première ligne, sur la dernière ligne utilisée de la table, ou la moyenne des moyennes de ses N premières (ou N dernières) lignes, les lignes vides étant ignorées. Les lignes de base elles-mêmes sont transformées comme les autres (la première ligne devient 0 avec « Difference » et « Première ligne »). Un résultat non défini (division par 0) donne une cellule vide. Avec une table de moyennes et d'erreurs, l'opération porte sur les moyennes, la ligne de base (une moyenne) étant traitée comme une constante : chaque calcul est affine (a·Y + b), si bien que le SD et le SEM sont multipliés par |a|, le CV recalculé et N gardé. L'incertitude de la ligne de base n'est pas propagée.

### Lire les résultats

L'onglet « Ligne de base » rappelle les choix par leurs libellés (« Baseline » et « Calculation »), puis « Baseline data set » (le jeu de référence) ou, avec les options par lignes, la valeur de la ligne de base de chaque jeu (« Baseline of » suivi du nom du jeu). La table de sortie (« Baseline-corrected » suivi du nom de la table) a le type de la table d'origine et contient les jeux corrigés ; Variance en trace un graphe en points.

### Exemple travaillé

**Plan apparié.** Exemple Un facteur « Données appariées (avant/après) » (10 sujets), options par défaut : la référence est le jeu A, « Before », et la table de sortie contient « After » − « Before » pour chaque sujet : −7,5 ; −9,8 ; −6,0 ; −7,8 ; −11,9 ; −7,1 ; −5,2 ; −8,6 ; −4,1 ; −5,1. Leur moyenne est −7,31 et leur écart-type 2,371 : c'est sur ces différences que porte le test t apparié (chapitre 14). Avec « Percent difference », le sujet 1 donne 100 × (119,7 − 127,2)/127,2 = −5,90 % ; la moyenne des variations individuelles vaut −6,05 %, alors que la variation de la moyenne vaut −6,04 % : ce ne sont pas les mêmes quantités, précisez laquelle vous rapportez.

**Signal résiduel.** Exemple XY « Décroissance exponentielle (cinétique) », « Moyenne des N dernières lignes » avec N = 3 et « Différence » : la ligne de base est la moyenne des moyennes des lignes 9, 10 et 11 h, (15,295 + 12,46 + 13,32)/3 = 13,692. La première valeur, 101,2, devient 101,2 − 13,692 = 87,508 ; certaines valeurs tardives deviennent négatives (−1,132 et −3,252), ce qui est attendu : le bruit fluctue autour de la ligne de base. Ne les supprimez pas.

**Réplicats appariés.** Avec l'exemple « Dose-réponse (log de la dose, réplicats) » et Control comme référence, chaque réplicat de With antagonist est diminué du réplicat de même rang de Control (à X = −9 : 0,197 − 4,292 = −4,095). Cet appariement n'a de sens que si les réplicats de même rang sont réellement liés (même plaque, même expérience) ; sinon, soustrayez la moyenne de la référence.

### Rédiger les résultats

« La fixation non spécifique, mesurée en présence d'un excès de ligand non marqué, a été soustraite point par point de la fixation totale. » Ou : « Les résultats sont exprimés en variation par rapport au niveau basal, moyenne des trois mesures précédant la stimulation (ΔF/F0). »

### Pièges fréquents

- Soustraire un fond mesuré avec une seule valeur bruitée, et oublier que son erreur se reporte sur toutes les valeurs corrigées.
- Supprimer les valeurs devenues négatives après soustraction : elles sont l'expression normale du bruit.
- Apparier des réplicats qui ne le sont pas.
- Diviser par une ligne de base proche de zéro.
- Comparer des pourcentages de variation entre groupes sans tenir compte du niveau de départ.

## Transposition de la table

L'analyse Transposition de la table échange lignes et jeux de données : chaque jeu de données devient une ligne, et chaque ligne devient un jeu de données. Elle accepte tous les types de tables et produit une table Deux facteurs.

### Quand l'utiliser

- Pour changer l'organisation d'un graphe à barres groupées : regrouper les barres par sexe plutôt que par dose, par exemple.
- Pour présenter en colonnes des mesures saisies en lignes, avant une analyse qui compare des colonnes.

Si vous voulez seulement réorganiser un graphe, **Format › Ordre et orientation › Permuter lignes et colonnes** (menu du graphe) suffit et ne crée pas de nouvelle table. Pour transposer des valeurs brutes au moment de la saisie, **Édition › Coller transposé** (Ctrl+Maj+T) colle le presse-papiers en échangeant lignes et colonnes.

### Pas à pas dans Variance

1. Affichez la table et choisissez **Analyse › Préparer les données › Transposition de la table**.
2. Il n'y a pas d'option de calcul : l'onglet **Options** ne contient que les options d'affichage. Dans l'onglet **Jeux de données**, cochez les jeux à transposer, puis **OK**.

### Calculs

La nouvelle table a une ligne par jeu coché (son titre devient le libellé de la ligne) et un jeu de données par ligne de la table d'origine, jusqu'à la dernière ligne utilisée. Le titre de chaque nouveau jeu est le libellé de la ligne d'origine, à défaut sa valeur de X (sous forme de texte), à défaut « Row n ». Chaque cellule reçoit **une seule valeur, la moyenne des réplicats** de la cellule d'origine (ou la moyenne saisie pour une table de valeurs résumées) ; une cellule sans valeur numérique (vide, texte d'une variable catégorielle) reste vide. Les réplicats, les SD et les X numériques ne sont donc pas transposés.

### Lire les résultats

L'onglet « Transpose » donne « Rows » (le nombre de lignes de la nouvelle table, c'est-à-dire de jeux transposés) et « Data sets » (le nombre de jeux de la nouvelle table). La table de sortie s'appelle « Transpose of » suivi du nom de la table ; aucun graphe n'est créé automatiquement (bouton **Tracer ces résultats** de l'onglet de la table).

### Exemple travaillé

Exemple Deux facteurs « ANOVA à deux facteurs (3 lignes × 2 jeux, triplicats) » : lignes Placebo, Low dose et High dose ; jeux Male et Female, en triple. La transposition donne « Rows » = 2 et « Data sets » = 3 : lignes Male et Female, jeux Placebo, Low dose et High dose. La cellule Male/Placebo vaut (20,96 + 20,26 + 19,82)/3 = 20,347 ; Female/High dose vaut 47,197.

Avec l'exemple XY « Régression linéaire simple » (2 jeux, 10 temps), on obtient 2 lignes (Sample A, Sample B) et 10 jeux intitulés « 0 », « 2 », … « 18 » : les temps ne sont plus que des titres.

### Pièges fréquents

- Analyser la table transposée comme si elle contenait les données brutes : une ANOVA à deux facteurs sur l'exemple transposé n'aurait qu'une valeur par case, sans réplicats, et ne pourrait plus tester l'interaction. Pour une telle analyse, ressaisissez (ou collez avec **Coller transposé**) les valeurs individuelles.
- Perdre les X numériques d'une table XY, qui deviennent des titres.

## Part du total

L'analyse Part du total divise chaque valeur par le total de sa colonne, de sa ligne ou de toute la table, et l'exprime en pourcentage ou en fraction. Pour des effectifs, elle donne aussi l'intervalle de confiance de chaque proportion. Elle accepte les tables Un facteur, Deux facteurs, Contingence et Proportions.

### Quand l'utiliser

- Pour décrire la répartition d'un effectif entre catégories (génotypes, stades, types cellulaires) avec l'incertitude de chaque proportion.
- Pour lire une table de contingence en pourcentages. Le sens du pourcentage dépend du plan : si les lignes sont les groupes comparés (Treated, Placebo) et les colonnes l'issue, « Le total de sa ligne » donne la proportion de malades dans chaque groupe (le risque, pertinent dans une étude prospective ou un essai) ; « Le total de sa colonne » donne la répartition des groupes parmi les malades, ce qui est la seule lecture possible dans une étude cas-témoins.

Les intervalles de confiance supposent que les valeurs sont des **effectifs** d'individus indépendants, chacun compté dans une seule catégorie. Ils n'ont aucun sens pour des mesures (surfaces, concentrations, montants) ni pour des moyennes de réplicats. Ce sont des intervalles individuels : la probabilité que tous contiennent leur vraie valeur à la fois est inférieure à 95 %. Pour tester une répartition attendue, utilisez un test (**Fréquences observées et attendues**, ou le test du khi-deux d'une table de contingence, chapitre 15), pas le recouvrement des intervalles.

### Pas à pas dans Variance

1. Affichez la table et choisissez **Analyse › Préparer les données › Part du total**.
2. Onglet **Options** :
  - « Diviser par » : « Le total de sa colonne » (par défaut), « Le total de sa ligne » ou « Le total général » ;
  - « Exprimer en pourcentages » (cochée ; décochée : fractions de 0 à 1) ;
  - « Calculer les intervalles de confiance binomiaux (totaux des colonnes) » (cochée) et « Niveau de confiance (%) » (95 par défaut) ; les intervalles ne sont calculés qu'avec « Le total de sa colonne ».
3. Onglet **Jeux de données** : cochez les colonnes à inclure (elles seules entrent dans les totaux de lignes et le total général), puis **OK**.

### Calculs

Chaque cellule vaut sa valeur, ou la moyenne de ses réplicats dans une table Deux facteurs à réplicats. Pour la cellule de la ligne i et de la colonne j :

```
fraction = S · x(i,j) / T        S = 100 (pourcentages) ou 1
T = total de la colonne j, total de la ligne i, ou total général (somme des colonnes cochées)

Intervalle de Wilson (score), sans correction de continuité, pour p = x/n, n = total de la colonne :
  centre     = ( p + z²/(2n) ) / ( 1 + z²/n )
  demi-largeur = z / ( 1 + z²/n ) · √( p(1 − p)/n + z²/(4n²) )
  bornes ramenées dans [0, 1], puis multipliées par S ; z = 1,96 pour 95 %
```

Recommandé par Brown, Cai et DasGupta (2001), cet intervalle garde, contrairement à celui de Wald (p ± z·√(p(1 − p)/n)), une couverture proche du niveau annoncé pour les petits effectifs et les proportions proches de 0 ou de 1.

### Lire les résultats

L'onglet « Share of total » a une colonne par jeu et une ligne par ligne de la table (libellé de ligne, ou « Row n »), puis les dénominateurs, en valeurs brutes : la ligne « Total » (totaux des colonnes) avec « Le total de sa colonne », une colonne « Total » (total de chaque ligne) avec « Le total de sa ligne », et, avec « Le total général », la ligne « Total » suivie de « Grand total ». L'onglet « 95% CI of fractions » (selon le niveau choisi) donne les intervalles. La table de sortie (« Share of total of » suivi du nom de la table) contient les fractions ; c'est une table Proportions si la table d'origine en est une, une table Deux facteurs sinon. Aucun graphe n'est créé automatiquement.

### Exemple travaillé

Exemple Proportions « Répartition de catégories » : les pois de Mendel, 315 ronds jaunes, 108 ronds verts, 101 ridés jaunes et 32 ridés verts, total 556. Options par défaut :

| Catégorie | Fraction (%) | IC à 95 % | Attendu 9:3:3:1 (%) |
|---|---|---|---|
| Round yellow | 56,65 | 52,50 à 60,71 | 56,25 |
| Round green | 19,42 | 16,35 à 22,92 | 18,75 |
| Wrinkled yellow | 18,17 | 15,18 à 21,59 | 18,75 |
| Wrinkled green | 5,755 | 4,106 à 8,012 | 6,25 |

Pour Round yellow : p = 315/556 = 0,56655 ; z²/(2n) = 0,003455 ; 1 + z²/n = 1,006909 ; centre = 0,56609 ; demi-largeur = 1,94652 × √(0,00044168 + 0,0000031066) = 0,041052 ; d'où 52,50 % à 60,71 %. Les proportions observées sont proches des proportions attendues ; c'est un test d'ajustement (**Fréquences observées et attendues**) qui dira si l'écart est compatible avec le hasard, et un P élevé ne prouverait pas que le rapport 9:3:3:1 est exact.

Exemple Contingence « Traitement et issue (2×2) » avec « Le total de sa ligne » : 15 % de malades chez les traités contre 32 % sous placebo (pas d'intervalle avec cette option). Avec « Le total de sa colonne », la colonne Disease donne 31,91 % de traités (IC à 95 % 20,40 à 46,17) parmi les 47 malades. Dans les deux cas, la ligne « Total » affiche 47 et 153.

### Rédiger les résultats

« Sur 556 pois, 56,7 % (IC à 95 % de Wilson : 52,5 à 60,7 %) étaient ronds et jaunes, 19,4 % (16,4 à 22,9 %) ronds et verts, 18,2 % (15,2 à 21,6 %) ridés et jaunes et 5,8 % (4,1 à 8,0 %) ridés et verts. »

### Pièges fréquents

- Calculer des intervalles binomiaux sur des mesures ou des moyennes.
- Choisir le mauvais total dans une table de contingence (pourcentages en ligne et en colonne ne répondent pas à la même question).
- Conclure à une différence parce que deux intervalles ne se chevauchent pas, ou à l'absence de différence parce qu'ils se chevauchent.

## Détection des valeurs aberrantes

L'analyse Détection des valeurs aberrantes recherche, dans chaque colonne d'une table Un facteur, les valeurs trop éloignées des autres pour être compatibles avec une même distribution normale. Trois méthodes sont proposées : ROUT (par défaut), le test de Grubbs (une seule valeur) et le test de Grubbs itératif. Elle liste les valeurs repérées et fournit une copie des données sans elles ; elle ne modifie jamais la table. Pour les courbes, la méthode ROUT de la régression non linéaire est décrite au chapitre 17.

### Quand l'utiliser

- Pour repérer, avec un critère objectif fixé à l'avance, des valeurs **à vérifier** : virgule déplacée, puits mal pipeté, échantillon contaminé.
- Pour documenter la décision : la méthode, son seuil et les valeurs repérées figurent dans les résultats.
- Jamais pour « nettoyer » des données jusqu'à obtenir le résultat espéré.

### Hypothèses et vérifications

**Une valeur repérée n'est pas une valeur fausse.** Elle peut venir d'une erreur (de saisie, de manipulation), d'une vraie variabilité biologique (un non-répondeur), d'une distribution qui n'est pas normale (des données lognormales ont naturellement de grandes valeurs isolées : cherchez les aberrants sur les log), ou du hasard (dans un grand échantillon, des valeurs extrêmes sont attendues). Règles de bonne pratique :

- **Ne retirez jamais un point sans raison.** Cherchez d'abord la cause (cahier de laboratoire, données brutes de l'appareil). Si une erreur est identifiée, corrigez-la, ou excluez la valeur pour cette raison. Sans cause, gardez la valeur, ou présentez l'analyse avec et sans elle.
- **Fixez la méthode et le seuil au protocole**, et appliquez-les à tous les groupes. Changer de méthode ou de seuil après avoir vu les résultats annule toute garantie.
- **Signalez toujours les points retirés** : combien, lesquels, pourquoi, par quelle méthode, et si les conclusions changent.
- **Préférez l'exclusion à l'effacement** : **Édition › Exclure ou inclure des valeurs** (Ctrl+Maj+D) retire la valeur des analyses tout en la laissant visible dans la table (en bleu, avec un astérisque), ce qui garde la trace de la décision.
- **Hypothèses des tests** : hors aberrants, les valeurs d'une colonne suivent une loi normale, sont indépendantes et forment un seul groupe (ne réunissez pas des groupes différents dans une colonne). Avec moins de 3 valeurs, aucun test n'est fait ; avec moins d'une dizaine, la puissance est faible.
- **Multiplicité** : chaque colonne est testée séparément. Avec Grubbs au seuil α = 5 %, environ une colonne sur vingt sans aucun aberrant en fera apparaître un. ROUT contrôle le taux de fausses découvertes Q parmi les valeurs déclarées aberrantes.

### Pas à pas dans Variance

1. Entrez chaque groupe dans un jeu de données d'une table **Un facteur** et choisissez **Analyse › Préparer les données › Détection des valeurs aberrantes**.
2. Onglet **Options** : « Méthode » : « ROUT (par défaut) » (par défaut), « Grubbs (une valeur aberrante) » ou « Grubbs itératif » ; « Coefficient Q de ROUT (%) » (1 par défaut, de 0,0001 à 10, grisé avec Grubbs) ; « Alpha de Grubbs » (0,05 par défaut, de 0,0001 à 0,5, grisé avec ROUT).
3. Onglet **Jeux de données** : cochez les colonnes à examiner, puis **OK**.

### Calculs

**Test de Grubbs** (bilatéral), sur les n valeurs de la colonne :

```
G = max |xi − x̄| / s            x̄, s : moyenne et écart-type (n − 1) des n valeurs
t = quantile 1 − α/(2n) de la loi t de Student à n − 2 ddl
Gcrit = (n − 1)/√n · √( t² / (n − 2 + t²) )
La valeur la plus éloignée de x̄ est aberrante si G > Gcrit.
```

« Grubbs itératif » retire la valeur repérée et recommence, au même α, sur les valeurs restantes, jusqu'à ce qu'un test ne soit plus significatif.

**ROUT** (Motulsky et Brown, 2006) ajuste un modèle robuste, ici une constante (K = 1 paramètre), puis décide par la règle de Benjamini et Hochberg (1995) :

```
1. position robuste m : M-estimateur de Cauchy (moindres carrés repondérés), départ à la médiane
     wi = 1 / (1 + ((xi − m)/c)²),   c = 2,385 × P68,   m ← Σ wi·xi / Σ wi
   P68 = le ⌈0,6827 n⌉-ième plus petit |xi − m|, recalculé à chaque itération (100 au plus)
2. résidus ri = xi − m ;  RSDR = P68 · n / (n − K)      écart-type robuste des résidus
3. ti = |ri| / RSDR ;  Pi = 2 · P(T > ti), loi t de Student à n − K ddl
4. résidus classés du plus grand au plus petit : le k-ième est comparé à Q · k / n
   (le plus grand à Q/n) ; si le k-ième est sous son seuil, il est aberrant, ainsi que
   tous les résidus plus grands (procédure ascendante).
```

Si au moins 68 % des valeurs sont égales, P68 est nul (à l'arrondi près, 64ε fois la plus grande valeur absolue) : il n'y a pas d'échelle robuste, aucune valeur n'est déclarée aberrante et les lignes « RSDR » et « P (most extreme value) » restent vides. Les deux tests travaillent sur les valeurs diminuées de la première (soustraction exacte pour des valeurs proches), pour garder tous les chiffres de valeurs qui partagent beaucoup de chiffres de tête.

**ROUT ou Grubbs ?** Le test de Grubbs calcule x̄ et s avec toutes les valeurs, y compris les aberrantes, qui gonflent s : deux valeurs aberrantes peuvent se masquer l'une l'autre. ROUT s'appuie sur une position et un écart-type robustes, peu influencés par les aberrants : il en trouve plusieurs. Les seuils ne sont pas comparables : α (5 % par défaut) est le risque de déclarer à tort au moins un aberrant dans une colonne qui n'en a pas ; Q (1 % par défaut, valeur recommandée par Motulsky et Brown) est la proportion moyenne admise de fausses découvertes parmi les valeurs déclarées aberrantes. En l'absence de toute valeur aberrante, la règle de Benjamini-Hochberg limite à environ Q la probabilité d'en déclarer au moins une.

### Lire les résultats

L'onglet « Valeurs aberrantes » a une colonne par jeu : « Method » (le libellé de la méthode), « Number of values », « Outliers found » et « Outlier values » (les valeurs repérées, séparées par des virgules) ; avec le test de Grubbs simple, « G (most extreme value) » et « Critical G (alpha = …) ». Avec ROUT, trois lignes donnent les grandeurs de la décision : « Robust center » (le centre robuste m), « RSDR (robust SD of residuals) » et « P (most extreme value) », le P de la valeur la plus éloignée du centre (à comparer à Q/n). Deux tables de sortie : « Cleaned data », les valeurs restantes de chaque colonne (Variance en trace un graphe en nuage de points), et « Outliers », les valeurs repérées. « Cleaned data » est une copie des jeux analysés où les valeurs repérées sont effacées : chaque valeur reste sur sa ligne, ce qui préserve l'appariement.

### Exemple travaillé

Exemple Un facteur « Deux groupes (test t) », jeu Wild type : 12 valeurs, moyenne 5,251, SD 0,3494. Sur les données d'origine, aucune méthode ne trouve d'aberrant. Modifiez ensuite une copie de la table.

**1. Une erreur de saisie.** La valeur 5,718 de la ligne 5 est saisie 57,18. Les trois méthodes la repèrent (« Outlier values » = 57.18). Grubbs à la main : x̄ = 9,5394, s = 15,006, G = (57,18 − 9,5394)/15,006 = 3,175 ; t(1 − 0,05/24 ; 10 ddl) = 3,6915 ; Gcrit = 11/√12 × √(13,627/23,627) = 2,412 < G. ROUT (lignes « Robust center » 5.241 et « RSDR » 0.397) : m = 5,2411 ; P68 = 9e plus petit |résidu| = 0,36389 ; RSDR = 0,36389 × 12/11 = 0,39697 ; pour 57,18, t = 51,939/0,39697 = 130,8 et P < 10⁻¹⁸, sous Q/n = 0,01/12 = 0,00083 ; le résidu suivant (4,432) donne t = 2,038, P = 0,066, au-dessus de 2Q/n = 0,0017. La bonne réaction n'est pas de retirer 57,18 mais de corriger la saisie.

**2. Deux échantillons contaminés (masquage).** Les lignes 5 et 10 valent 7,0 et 7,1. Grubbs : x̄ = 5,5801, s = 0,7156, G = (7,1 − 5,5801)/0,7156 = 2,124 < 2,412 : rien n'est repéré, et le Grubbs itératif s'arrête dès le premier test. ROUT (Q = 1 %) : m = 5,3431, RSDR = 0,28575 ; 7,1 donne t = 6,15, P = 7,2 × 10⁻⁵ < 0,00083 ; 7,0 donne t = 5,80, P = 1,2 × 10⁻⁴ < 0,0017 : les deux sont repérées. Deux valeurs égales très éloignées des autres donnent au plus G = √((n − 1)(n − 2)/(2n)) = 2,14 pour n = 12 : Grubbs ne peut pas les détecter, quelle que soit leur distance.

**3. Une valeur limite.** La ligne 5 vaut 6,6. Grubbs (α = 0,05) : G = 2,493 > 2,412, valeur repérée. ROUT avec Q = 1 % : t = 3,763, P = 0,0031 > 0,00083, rien n'est repéré ; avec Q = 5 %, P < 0,05/12 = 0,0042, la valeur est repérée. Les deux méthodes ne se contredisent pas : elles n'ont pas le même seuil. Rien ne dit que 6,6 est une erreur ; c'est exactement le genre de valeur qu'on ne retire pas sans raison expérimentale.

### Rédiger les résultats

« Les valeurs aberrantes ont été recherchées dans chaque groupe par la méthode ROUT (Q = 1 %), critère fixé avant l'analyse. Une valeur (57,18) a été repérée dans le groupe sauvage ; le cahier de laboratoire a montré une erreur de saisie (5,718), qui a été corrigée. Aucune valeur n'a été retirée. » Si une valeur est exclue sans cause identifiée, donnez les résultats avec et sans elle.

### Pièges fréquents

- Retirer une valeur parce qu'elle est repérée, sans en chercher la cause, ou sans le signaler.
- Relancer l'analyse sur « Cleaned data » : chaque passage trouve de nouveaux « aberrants ».
- Essayer plusieurs méthodes ou seuils jusqu'à faire disparaître (ou apparaître) un point.
- Chercher des aberrants sur des données asymétriques sans les transformer en log, ou dans une colonne qui mélange plusieurs groupes.
- Compter sur le test de Grubbs quand deux valeurs ou plus peuvent être aberrantes.

## Restructuration de la table

Une table Variables multiples contient une ligne par sujet et une colonne par variable. Beaucoup d'analyses et de graphes attendent une autre organisation : une colonne par groupe (table Un facteur) ou une variable en fonction d'une autre (table XY). L'analyse Restructuration de la table construit ces tables.

### Quand l'utiliser

- Pour comparer une variable continue entre les catégories d'une autre (le poids selon le sexe) avec les analyses des tables Un facteur : test t, ANOVA, graphes en colonnes.
- Pour étudier une variable en fonction d'une autre (le poids en fonction de la taille) avec les analyses et les graphes XY.

### Pas à pas dans Variance

1. Affichez la table Variables multiples et choisissez **Analyse › Préparer les données › Restructuration de la table**.
2. Onglet **Options** :
  - « Créer » : « Table en colonnes : réponse groupée selon une variable catégorielle » (par défaut) ou « Table XY : une variable en fonction d’une autre » ;
  - « Variable de réponse (Y) » : la variable étudiée (par défaut la première variable continue, autre que la variable de groupement) ;
  - « Variable de regroupement (ou X) » : la variable de groupement, ou la variable X (par défaut la première variable qualitative de la table, à défaut la première variable). Avec l'exemple, la fenêtre propose Sex comme groupement et Age comme réponse : choisissez la réponse voulue, et pour une table XY, une variable X continue.
3. Cliquez sur **OK**.

### Calculs et résultats

Avec une table Un facteur, chaque modalité de la variable de groupement devient une colonne (dans l'ordre des modalités défini pour la variable, à défaut dans l'ordre d'apparition ; une variable numérique est traitée comme une liste de modalités), qui reçoit les valeurs de la réponse des lignes de cette modalité. Une ligne sans réponse ou sans modalité est ignorée. Avec une table XY, X est la variable de groupement et Y la réponse ; seules les lignes où les deux sont des nombres sont gardées, si bien qu'une variable catégorielle en X ne donne aucun point. L'onglet « Extract » rappelle « Response » et « Grouping / X ». La table de sortie s'appelle « Extracted from » suivi du nom de la table ; aucun graphe n'est créé automatiquement.

### Exemple travaillé

Exemple Variables multiples « Étude clinique (variables continues, catégorielles et issue) » (40 patients). Avec Response = Weight et Grouping = Sex, la table Un facteur obtenue a deux colonnes, « M » puis « F » (ordre d'apparition), de 20 valeurs chacune : moyennes 69,44 et 60,27 kg, SD 4,07 et 3,16. Elle se prête directement à un test t (chapitre 14). Avec « Table XY : une variable en fonction d’une autre », Response = Weight et X = Height, on obtient 40 points, X intitulé « Height », prêts pour une régression (chapitre 16).

### Pièges fréquents

- Garder les variables proposées sans les vérifier : la réponse par défaut est la première variable continue, pas forcément celle qui vous intéresse.
- Grouper par une variable continue (âge, poids) : chaque valeur distincte devient un groupe. Créez d'abord une variable de classe avec **Filtrage des lignes et calcul de variables** (par exemple `Older = IF(Age >= 50, 1, 0)`), en gardant à l'esprit que découper une variable continue fait perdre de l'information.
- Choisir une variable catégorielle comme X d'une table XY : aucun point n'est créé.

## Filtrage des lignes et calcul de variables

L'analyse Filtrage des lignes et calcul de variables crée, à partir d'une table Variables multiples, une nouvelle table qui ne garde que certaines lignes (un filtre) et certaines variables, et qui ajoute des variables calculées (indice de masse corporelle, rapport, score…).

### Quand l'utiliser

- Pour analyser un sous-groupe défini **à l'avance** (patients de 50 ans et plus, répondeurs).
- Pour calculer une variable dérivée avant une régression ou un graphe.

Une sélection décidée après avoir vu les données, ou multipliée sur de nombreux sous-groupes, augmente le risque de faux positifs : signalez le critère de sélection et le nombre de lignes écartées.

### Pas à pas dans Variance

1. Affichez la table Variables multiples et choisissez **Analyse › Préparer les données › Filtrage des lignes et calcul de variables**.
2. Onglet **Options** :
  - « Garder les lignes où » : une condition, par exemple `Age >= 50 AND Response = 1` (vide : toutes les lignes) ;
  - « Nouvelles variables » : une variable par ligne, sous la forme `Nom = expression`, par exemple `BMI = Weight/Height^2` ;
  - « Variables à garder (vide = toutes) » : une case par variable ; si aucune n'est cochée, ce sont les variables cochées dans l'onglet Jeux de données qui sont gardées.
3. Cliquez sur **OK**.

### Calculs et règles

Les expressions suivent le langage des équations de l'utilisateur (chapitre 17) : opérateurs `+ - * / ^`, comparaisons `< > <= >= = <>`, `AND OR NOT`, `IF(condition, valeur si vraie, valeur si fausse)` et les fonctions habituelles (`ln`, `log`, `sqrt`, `exp`…). Les variables y sont désignées par leur titre, sans distinction de majuscules, chaque caractère qui n'est ni une lettre ni un chiffre étant remplacé par `_` (« Body weight » devient `Body_weight`) ; un titre qui commence par un chiffre est précédé de `V`. Quatre règles en découlent :

- une variable catégorielle n'a pas de valeur numérique dans les expressions : `Sex = M` est refusé (« filter: unknown variable 'M' ») et `Sex = 1` ne garde aucune ligne ;
- une comparaison avec une valeur manquante est fausse (la ligne est écartée), sauf `<>` ;
- une nouvelle variable est calculée à partir des variables d'origine seulement : `Obese = BMI > 30` sous la ligne `BMI = …` est refusé (« Obese: unknown variable 'BMI' ») ; écrivez `Obese = Weight/Height^2 > 30` ;
- une valeur non définie (division par zéro) laisse la cellule vide.

Les lignes gardées restent dans leur ordre d'origine ; les variables gardées conservent leur type, et les nouvelles sont continues.

### Lire les résultats

L'onglet « Filter and compute » donne « Rows kept » et « Variables » (le nombre de variables de la nouvelle table), et « Warning » (« No row satisfies the filter ») si aucune ligne ne satisfait le filtre. La table de sortie (« Selection of » suivi du nom de la table) est une table Variables multiples, utilisable par toutes les analyses de ce type ; aucun graphe n'est créé automatiquement.

### Exemple travaillé

Exemple « Étude clinique (variables continues, catégorielles et issue) ». Avec « Garder les lignes où » = `Age >= 50` et « Nouvelles variables » = `BMI = Weight/Height^2` : « Rows kept » = 22, « Variables » = 8 (les 7 variables d'origine et BMI). Le premier patient (70,5 kg, 1,78 m) a BMI = 70,5/1,78² = 22,25. Avec `Age >= 50 AND Response = 1` et seulement Age, Weight et Height cochées dans « Variables à garder (vide = toutes) » : « Rows kept » = 11, « Variables » = 4.

### Pièges fréquents

- Filtrer sur une variable catégorielle : recodez-la d'abord en nombres dans la table (par exemple 0 et 1).
- Définir le sous-groupe après avoir regardé les résultats, ou en essayer plusieurs.
- Découper une variable continue en classes (`IF(Age >= 50, 1, 0)`) quand l'analyse pourrait utiliser la variable elle-même.

## Références

- Benjamini Y, Hochberg Y. Controlling the false discovery rate: a practical and powerful approach to multiple testing. *Journal of the Royal Statistical Society, Series B* 1995;57:289-300.
- Brown LD, Cai TT, DasGupta A. Interval estimation for a binomial proportion. *Statistical Science* 2001;16:101-133.
- Grubbs FE. Procedures for detecting outlying observations in samples. *Technometrics* 1969;11:1-21.
- Motulsky HJ, Brown RE. Detecting outliers when fitting data with nonlinear regression – a new method based on robust nonlinear regression and the false discovery rate. *BMC Bioinformatics* 2006;7:123.
- Motulsky HJ, Christopoulos A. *Fitting Models to Biological Data Using Linear and Nonlinear Regression*. Oxford University Press, 2004.
- Motulsky HJ. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Vickers AJ, Altman DG. Analysing controlled trials with baseline and follow up measurements. *BMJ* 2001;323:1123-1124.
- Zar JH. *Biostatistical Analysis*, 5e éd. Pearson, 2010.
