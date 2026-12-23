# Ajustement de courbes

Ce chapitre est le guide de l'ajustement de courbes de Variance : c'est lui qu'ouvre **Aide › Ajustement de courbes**. Il présente d'abord les principes de la régression non linéaire, puis l'analyse **Régression non linéaire** en détail : la bibliothèque d'équations, les équations de l'utilisateur, l'algorithme, la pondération, les contraintes et l'ajustement global, les valeurs initiales, la régression robuste et la détection des valeurs aberrantes (ROUT), les intervalles de confiance, les bandes, les diagnostics, la comparaison de modèles et de jeux de données, l'interpolation d'inconnues. Viennent ensuite trois analyses voisines : **Interpolation sur une courbe d’étalonnage** (courbe d'étalonnage), **Courbe de lissage (spline, LOWESS)** (courbe lissée sans modèle) et **Courbe d’une fonction** (tracer une équation). Toutes se trouvent dans **Analyse › Courbes et régression**. La droite de régression (régression linéaire simple) est traitée au chapitre 16.

Les exemples utilisent les données d'exemple des tables XY (fenêtre Démarrer, type XY, « Exemple ») : « Dose-réponse (log de la dose, réplicats) », « Décroissance exponentielle (cinétique) » et « Vitesse enzymatique vs substrat ».

## Principes de la régression non linéaire

### Un modèle, des paramètres, une somme de carrés

Ajuster une courbe, c'est choisir une équation Y = f(X ; θ1, θ2, …, θp), puis chercher les valeurs des **paramètres** θ qui rapprochent le plus la courbe des données. C'est vous qui choisissez l'équation, d'après la biologie ou la physique du phénomène (liaison d'un ligand à un site, décroissance d'une concentration, croissance d'une population) ; la régression ne fait que trouver les meilleures valeurs des paramètres de ce modèle et dire avec quelle précision les données les déterminent.

Le critère habituel est celui des **moindres carrés** : la meilleure courbe est celle qui rend minimale la somme des carrés des écarts verticaux entre les points et la courbe,

```
SS(θ) = Σ wi · [ yi − f(xi ; θ) ]²

yi, xi : valeurs observées du point i
f(xi ; θ) : valeur de la courbe en xi pour les paramètres θ
wi : poids du point i (wi = 1 sans pondération)
```

Si la dispersion des points autour de la vraie courbe suit une loi normale de même écart-type partout, la solution des moindres carrés est aussi celle du maximum de vraisemblance : c'est ce qui la justifie.

« Non linéaire » qualifie la façon dont les **paramètres** entrent dans l'équation. Dans Y = Bottom + (Top − Bottom)/(1 + 10^((LogEC50 − X)·HillSlope)), LogEC50 et HillSlope interviennent de façon non linéaire : il n'existe pas de formule qui donne directement leurs meilleures valeurs. La méthode est donc itérative : partir de valeurs initiales, les améliorer pas à pas, et s'arrêter quand la somme des carrés ne diminue plus. Un polynôme, au contraire, est linéaire par rapport à ses paramètres (même si son graphe est courbe) : la solution est unique, et Variance l'obtient avec le même algorithme.

### Valeurs initiales et minimums locaux

Imaginez la somme des carrés comme un paysage dont les coordonnées sont les valeurs des paramètres. L'algorithme descend la pente depuis son point de départ et s'arrête au fond de la première vallée rencontrée. S'il existe plusieurs vallées, il peut s'arrêter dans une vallée secondaire (un **minimum local**) et donner une courbe manifestement fausse, sans aucun message d'erreur. Des valeurs initiales raisonnables évitent presque toujours ce piège.

Variance calcule automatiquement des valeurs initiales pour chaque équation de la bibliothèque, à partir des données (par exemple Top = plus grande valeur de Y). Elles suffisent dans la grande majorité des cas. Pour vérifier qu'elles sont sensées, choisissez la méthode « Pas d’ajustement : tracer la courbe des valeurs initiales » : Variance trace la courbe de départ sans ajuster. Pour les changer, utilisez l'onglet **Valeurs initiales**. Signes d'un minimum local : une courbe qui ne suit pas les points, des paramètres absurdes, un statut « Ambiguous », ou des résultats qui changent quand on part d'autres valeurs initiales. L'exemple travaillé de la régression non linéaire en montre un cas.

Règle d'or : ne tirez jamais de conclusion d'un ajustement sans avoir regardé la courbe superposée aux points.

### Choisir un modèle

- **Partez de la science, pas de la qualité d'ajustement.** Un modèle plus complexe (plus de paramètres) suit toujours mieux les points ; cela ne prouve pas qu'il est juste. Pour savoir si la complexité supplémentaire est justifiée, comparez les modèles (test F ou AICc, voir plus loin).
- **Préférez des paramètres qui ont un sens** (EC50, Kd, demi-vie) : leur intervalle de confiance répond directement à la question posée.
- **Les données doivent définir chaque paramètre.** Une courbe dose-réponse dont les doses ne couvrent pas les deux plateaux ne peut pas estimer Bottom et Top ; une décroissance arrêtée bien avant le plateau détermine mal Plateau. Il faut alors fixer le paramètre à une valeur connue (contrainte), ou compléter l'expérience.
- **Choisissez la bonne paramétrisation.** Pour une courbe dose-réponse, entrez le logarithme des concentrations en X et ajustez LogEC50 plutôt que EC50 : l'incertitude d'une EC50 est asymétrique (l'intervalle s'étend bien plus vers les fortes concentrations), alors que celle de LogEC50 est à peu près symétrique.

## Régression non linéaire

L'analyse Régression non linéaire ajuste un modèle, choisi dans la bibliothèque de 104 équations ou écrit par vous, à chaque jeu de données d'une table XY. Elle utilise les moindres carrés (algorithme de Levenberg-Marquardt), avec en option une pondération, la régression robuste ou la régression de Poisson. Elle donne la meilleure valeur de chaque paramètre et des paramètres dérivés (EC50, demi-vie…), leurs erreurs types et intervalles de confiance (par profil de vraisemblance ou asymptotiques), la qualité d'ajustement (R², somme des carrés, Sy.x, RMSE, AICc) et le statut de l'ajustement. Elle permet aussi de contraindre ou de partager des paramètres entre jeux de données (ajustement global), de détecter les valeurs aberrantes (ROUT), de tracer les bandes de confiance ou de prédiction, de tester les résidus, de comparer deux modèles, de comparer les jeux de données entre eux et d'interpoler des inconnues. La courbe ajustée est superposée au graphe des données.

### Quand l'utiliser

- Vous disposez d'un modèle (une équation) qui décrit le phénomène : courbe dose-réponse, saturation ou compétition de liaison, cinétique d'association ou de dissociation, cinétique enzymatique, décroissance ou croissance exponentielle, pic gaussien…
- Vous voulez la valeur des paramètres du modèle et leur précision (EC50 et son intervalle de confiance, constante de vitesse, Km).
- Vous voulez comparer : deux modèles (un site ou deux sites ? une phase ou deux ?), ou plusieurs conditions (l'EC50 est-elle modifiée par l'antagoniste ?).
- Ne l'utilisez pas : pour une simple droite (**Régression linéaire simple**, chapitre 16, qui donne en plus le test de la pente et la comparaison des droites) ; pour tracer une courbe lisse sans modèle (**Courbe de lissage (spline, LOWESS)**) ; quand X et Y sont tous deux entachés d'erreur (régression de Deming) ; pour une réponse binaire 0/1 (régression logistique).

### Hypothèses et vérifications

- **Le modèle est juste** : la vraie relation entre X et la moyenne de Y suit l'équation choisie. Vérification : la courbe superposée aux points ; le graphe des résidus (table de sortie « Residuals ») qui doit montrer une bande horizontale sans motif ; le test des séquences (« Test des séquences ») ; le test des réplicats (« Test d’inadéquation (réplicats) ») si vous avez des réplicats.
- **X est connu sans erreur** (ou avec une erreur négligeable devant la dispersion de Y) : c'est le cas des doses, des temps et des concentrations préparées.
- **La dispersion autour de la courbe suit une loi normale.** Vérification : « Normalité des résidus (D’Agostino-Pearson) ». Avec peu de points, ce test a peu de puissance.
- **La dispersion est la même sur toute la courbe** (homoscédasticité). Vérification : le graphe des résidus (forme d'entonnoir ?) et « Test d’homoscédasticité (Breusch-Pagan sur les résidus) ». Si l'écart-type augmente avec Y, utilisez la pondération 1/Y² (écart-type proportionnel à Y) ou 1/Y^K.
- **Les points sont indépendants.** Des réplicats qui mesurent plusieurs fois le même échantillon (réplicats techniques) ne sont pas indépendants : choisissez alors « Seulement la moyenne des réplicats ». Des mesures répétées dans le temps sur le même animal ne sont pas indépendantes non plus.
- **Pas de valeur aberrante** qui tire la courbe. Vérification : les résidus ; la régression robuste ou la méthode ROUT.
- **Les paramètres sont déterminés par les données.** Vérification : la largeur des intervalles de confiance, le statut (« Ambiguous » signale un paramètre que les données ne déterminent pas), l'asymétrie de Hougaard.

### Pas à pas dans Variance

1. Créez une table **XY**. Mettez les valeurs de X dans la colonne X (le logarithme des concentrations si le nom de l'équation choisie indique « log dose ») et chaque condition dans un jeu de données. Les réplicats de Y (sous-colonnes) sont acceptés, de même que les formats résumés (moyenne avec SD, SEM ou %CV) : chaque ligne donne alors un seul point, sa moyenne, et le SD correspondant (déduit du SEM seulement si N est saisi) sert à la pondération 1/SD². Pour suivre l'exemple : fenêtre Démarrer, type XY, « Exemple », exemple « Dose-réponse (log de la dose, réplicats) ».
2. Choisissez **Analyse › Courbes et régression › Régression non linéaire**, le bouton du groupe Analyses du ruban (info-bulle « Régression non linéaire (ajustement de courbes) »), ou **Analyser** puis « Régression non linéaire » dans la fenêtre « Choisir une analyse ».
3. La fenêtre « Régression non linéaire - Paramètres » s'ouvre. Ses onglets, dans l'ordre :
  - **Modèle** : « Équation » présente la bibliothèque, une famille par rubrique dépliable, avec un champ « Rechercher » qui filtre par nom d'équation ou de famille ; la ligne « Sélection : … » rappelle le choix et le texte de l'équation s'affiche en dessous (il apparaît aussi en info-bulle sur chaque nom). Par défaut : « Agoniste, log dose, pente variable (4PL) ». Si le projet contient des équations enregistrées, elles figurent en tête, sous « Équations personnalisées ». Le champ « Équation personnalisée » reçoit une équation écrite par vous ; s'il n'est pas vide, il remplace l'équation de la bibliothèque. Sous ce champ, « Enregistrer dans le projet sous » (un nom) puis **Enregistrer l’équation** enregistrent l'équation dans le projet : elle est vérifiée, rangée sous « Équations personnalisées » (une équation de même nom est remplacée ; un nom de la bibliothèque est refusé), choisie pour l'analyse, et le champ se vide ; elle sert ensuite à toutes les analyses du projet et s'annule par **Édition › Annuler**. Le bouton **Gérer les équations enregistrées…**, sous la liste, renomme, modifie ou supprime ces équations et règle leurs valeurs initiales (voir « Équations de l'utilisateur »). La case « Interpoler les inconnues sur la courbe d’étalonnage » (décochée) calcule le X de chaque ligne qui a une valeur Y mais pas de X.
  - **Méthode** : « Méthode d’ajustement » : « Régression par les moindres carrés » (par défaut), « Régression robuste », « Régression de Poisson » (Y sont des comptages) ou « Pas d’ajustement : tracer la courbe des valeurs initiales » ; avec la régression de Poisson, « Autoriser la surdispersion (erreurs standard quasi-Poisson) » (décochée, grisée pour les autres méthodes). « Pondération » : « Aucune pondération » (par défaut), « Poids 1/Y² », « Poids 1/Y^K » (avec « K de la pondération 1/Y^K », 1 par défaut, de 0 à 10), « Poids 1/X », « Poids 1/X² » ou « Poids 1/ET² ». « Réplicats » : « Chaque réplicat comme un point distinct » (par défaut) ou « Seulement la moyenne des réplicats ». « Valeurs aberrantes » : « Garder tous les points » (par défaut), « Retirer les valeurs aberrantes (ROUT) » ou « Détecter et signaler les valeurs aberrantes (ROUT), ajuster toutes les données », avec « Coefficient Q de ROUT (%) » (1 par défaut, de 0,0001 à 10). « Convergence » : « Rapide », « Intermédiaire » (par défaut) ou « Stricte ».
  - **Contraintes** : le champ « Contraintes » reçoit une contrainte par ligne (syntaxe détaillée plus bas) : `Bottom = 0`, `HillSlope < 0`, `Top > 50`, `LogEC50 shared`, `B = column title`.
  - **Valeurs initiales** : le champ « Valeurs initiales » reçoit une valeur par ligne, par exemple `LogEC50 = -6` ; les paramètres non cités gardent leur valeur automatique.
  - **Comparer** : « Comparer » : « Aucune comparaison » (par défaut), « Test F de la somme des carrés supplémentaire » ou « Critère d’information d’Akaike (AICc) », avec « Équation alternative (modèle 2) » (par défaut « Agoniste, log dose, pente 1 (3 paramètres) »). « Comparer les jeux de données » : « Pas de comparaison des jeux de données » (par défaut), « Une seule courbe pour tous les jeux de données » ou « La valeur d’un paramètre diffère-t-elle entre les jeux de données ? », avec « Paramètre comparé entre jeux de données » (le nom du paramètre, LogEC50 par défaut ; la casse n'importe pas).
  - **Étendue** : « Ignorer les points où X est inférieur à » et « Ignorer les points où X est supérieur à » (vides par défaut : aucun point exclu) ; « Points définissant la courbe » (150 par défaut, de 10 à 5000), nombre de points régulièrement espacés en X qui servent à tracer la courbe, de la plus petite à la plus grande valeur de X du jeu.
  - **Confiance** : « Intervalles de confiance des paramètres » : « Asymétriques (vraisemblance profilée, recommandé) » (par défaut) ou « Symétriques (approximation asymptotique) » ; « Tracer » : « Pas de bandes » (par défaut), « Bandes de confiance » ou « Bandes de prédiction ».
  - **Options** : « Niveau de confiance (%) » (95 par défaut), « Chiffres significatifs » (4 par défaut) et « Format des valeurs p ».
  - **Sortie** : « Table et graphe de » (vide par défaut) reçoit le nom d'un paramètre ou d'une valeur des résultats (`LogEC50`, `EC50`, `Top`…) : sa meilleure valeur dans chaque jeu, avec son erreur type, dans un onglet et une table de sortie prête à tracer. « Les titres des jeux de données sont » : « Étiquettes : un graphe en barres, une barre par jeu de données » (par défaut ; une table Un facteur « Moyenne, ESM », une barre par jeu) ou « Valeurs X : un graphe XY, X lu dans les titres » (une table XY dont les X sont les titres des jeux lus comme des nombres, par exemple des concentrations). « Calculer Ki à partir de l’IC50 (Cheng-Prusoff) » (décochée), avec « Concentration du radioligand » et « Kd du radioligand », dans l'unité de l'IC50 (molaire quand X est le logarithme d'une concentration molaire : `1e-9` pour 1 nM). « Rapports de doses et graphique de Schild » (décochée) : le premier jeu est le témoin sans antagoniste, les titres des autres sont les concentrations d'antagoniste, « En concentrations » (par défaut) ou « En logarithmes ».
  - **Diagnostics** : cinq cases décochées par défaut, « Test des séquences », « Normalité des résidus (D’Agostino-Pearson) », « Test d’inadéquation (réplicats) », « Test d’homoscédasticité (Breusch-Pagan sur les résidus) » « Asymétrie de Hougaard des paramètres » et « Dépendance de chaque paramètre », puis « Table des résidus » (cochée).
  - **Signalements** : critères qui marquent un ajustement douteux, utiles quand on ajuste de nombreux jeux : « Signaler les ajustements dont le R² est inférieur à », « Signaler les ajustements ayant moins de points que », « Signaler les ajustements dont une dépendance de paramètre dépasse » (0,9999 est une valeur typique), « Signaler les ajustements ayant plus de valeurs aberrantes que » (0 désactive chacun de ces critères), « Signaler les ajustements dont les résidus échouent au test de normalité » et « Signaler les ajustements qui échouent au test des séquences » (cases à cocher), avec « Seuil de signification des tests de normalité et des séquences » (0,05 par défaut : ces deux tests marquent l'ajustement si P < ce seuil).
4. Onglet **Jeux de données** : cochez les jeux de données à ajuster. Chaque jeu est ajusté séparément, sauf si un paramètre est partagé (`shared`) : tous les jeux cochés sont alors ajustés ensemble.
5. Cliquez sur **OK**. La feuille de résultats est créée et la courbe de chaque jeu (avec ses bandes si vous les avez demandées) est ajoutée au graphe des données. Pour modifier les choix : **Format › Paramètres d’analyse…** (Ctrl+Maj+A).

Il faut au moins autant de points que de paramètres libres ; avec exactement autant, les degrés de liberté sont nuls et ni erreur type ni intervalle ne peuvent être calculés. Si l'ajustement d'un jeu échoue (par exemple parce que la courbe n'est pas définie avec les valeurs initiales, comme ln(X) pour X ≤ 0), un avertissement s'affiche en haut des résultats (par exemple « Control: invalid argument: bad initial values ») ; les cellules de ce jeu restent alors vides (seules les constantes fixées s'affichent).

**Syntaxe des contraintes** (onglet Contraintes, une ligne par contrainte, noms de paramètres sans distinction de casse ; la valeur peut être une expression constante comme `10^-3*2`) :

- `Bottom = 0` fixe le paramètre : il n'est plus ajusté, s'affiche « = 0 » dans les résultats et ne compte pas dans les degrés de liberté.
- `HillSlope < 0`, `Top > 50` (ou `<=`, `>=`) bornent le paramètre ; la borne elle-même est permise (≤ ou ≥). Si le meilleur ajustement s'arrête sur une borne, le statut devient « At a bound ».
- `LogEC50 shared` partage le paramètre entre tous les jeux cochés : une seule valeur est ajustée pour tous (ajustement global), les autres paramètres restant propres à chaque jeu.
- `B = column title` prend la valeur du paramètre dans le titre de chaque jeu de données, qui doit être un nombre (par exemple la concentration d'antagoniste ou d'inhibiteur de chaque courbe).

### La bibliothèque d'équations

La bibliothèque compte 104 équations réparties en 15 familles, dans l'ordre de la liste : « Droites et polynômes », « Exponentielles », « Croissance », « Dose-réponse : agonistes », « Dose-réponse : inhibiteurs », « Dose-réponse : autres modèles », « Liaison à saturation », « Liaison par compétition », « Cinétique de liaison », « Cinétique enzymatique », « Inhibition enzymatique », « Pics et distributions », « Fonctions périodiques », « Linéaire-quadratique (radiobiologie) » et « Courbes d’étalonnage ». Les équations sont écrites dans le langage décrit plus bas : `log` est le logarithme décimal, `ln` le logarithme népérien, `zdist` la fonction de répartition de la loi normale centrée réduite. Voici les principales (nom exact entre guillemets).

**Dose-réponse.** X est le logarithme de la concentration (équations « log dose ») ou la concentration elle-même (équations « dose linéaire ») :

```
« Agoniste, log dose, pente variable (4PL) »
   Y = Bottom + (Top − Bottom) / (1 + 10^((LogEC50 − X) · HillSlope))
« Agoniste, log dose, pente 1 (3 paramètres) »  même équation, HillSlope = 1
« Agoniste, log dose, 0-100 %, pente variable »
   Y = 100 / (1 + 10^((LogEC50 − X) · HillSlope))
« Agoniste, dose linéaire, pente variable (4PL) »
   Y = Bottom + X^HillSlope · (Top − Bottom) / (X^HillSlope + EC50^HillSlope)
« Inhibiteur, log dose, pente variable (4PL) »
   Y = Bottom + (Top − Bottom) / (1 + 10^((LogIC50 − X) · HillSlope))
« Inhibiteur, log dose, pente -1 (3 paramètres) »
   Y = Bottom + (Top − Bottom) / (1 + 10^(X − LogIC50))
« Courbe d’étalonnage : 5PL, log dose »
   LogXb = LogEC50 + (1/HillSlope) · log(2^(1/S) − 1)
   Y = Bottom + (Top − Bottom) / (1 + 10^((LogXb − X) · HillSlope))^S
« Concentration efficace à F %, log dose »
   LogEC50 = LogECF − (1/HillSlope) · log(F / (100 − F))      (F fixé, 80 par défaut)
   Y = Bottom + (Top − Bottom) / (1 + 10^((LogEC50 − X) · HillSlope))
```

Bottom et Top sont les plateaux bas et haut (dans l'unité de Y), LogEC50 (ou LogIC50) la valeur de X à mi-chemin entre Bottom et Top, HillSlope la pente de Hill (positive pour une courbe croissante, négative pour une courbe décroissante : dans les équations d'inhibiteur à « pente variable », la pente ajustée est donc négative). Dans le modèle à cinq paramètres, S mesure l'asymétrie (S = 1 redonne la courbe symétrique). La famille « Dose-réponse : autres modèles » contient aussi les courbes biphasique et en cloche, l'IC50 absolue (« IC50 absolue, log dose », avec la constante Fifty, 50 par défaut), le déplacement de Gaddum/Schild (Antag = 1 + (B/10^(−pA2))^SchildSlope et LogEC = LogEC50 + log(Antag), où B est la concentration d'antagoniste), le déplacement d'EC50 et le modèle opérationnel d'agoniste partiel.

**Liaison et cinétique de liaison.**

```
« Liaison spécifique, un site »                Y = Bmax · X / (Kd + X)
« Liaison totale et non spécifique, un site »  Y = Bmax · X / (Kd + X) + NS · X + Background
« Liaison spécifique, deux sites »             Y = Bmax1 · X/(Kd1 + X) + Bmax2 · X/(Kd2 + X)
« Liaison spécifique, coopérative (Hill) »     Y = Bmax · X^h / (Kd^h + X^h)
« Compétition à un site, logIC50 »             Y = Bottom + (Top − Bottom) / (1 + 10^(X − LogIC50))
« Compétition à un site, Ki »                  LogEC50 = log(10^logKi · (1 + HotNM/HotKdNM))
                                               Y = Bottom + (Top − Bottom) / (1 + 10^(X − LogEC50))
« Vitesse de dissociation (koff) »             Y = (Y0 − NS) · exp(−K · X) + NS
« Association, une concentration de ligand »   Y = Ymax · (1 − exp(−Kob · X))
```

Bmax est le nombre maximal de sites, Kd la constante de dissociation (concentration qui occupe la moitié des sites), NS la pente de la liaison non spécifique. « Compétition à deux sites, logIC50 » décrit une compétition sur deux sites (fraction FractionHi de sites de haute affinité). L'équation « Compétition à un site, Ki » applique la correction de Cheng et Prusoff : HotNM (concentration du radioligand, en nM) et HotKdNM (son Kd, en nM) sont des constantes fixées, à 1 par défaut ; donnez-leur la valeur de votre expérience par des contraintes (`HotNM = 2.5`, `HotKdNM = 1.2`).

**Cinétique enzymatique.**

```
« Michaelis-Menten »            Y = Vmax · X / (Km + X)
« Cinétique allostérique (Hill) »  Y = Vmax · X^h / (Khalf^h + X^h)
« Michaelis-Menten avec kcat »     Y = Et · kcat · X / (Km + X)          (Et fixé, 1 par défaut)
« Inhibition par le substrat »     Y = Vmax · X / (Km + X · (1 + X/Ki))
« Inhibition compétitive »         KmObs = Km · (1 + I/Ki)       Y = Vmax · X / (KmObs + X)
```

Dans les modèles d'inhibition (« Inhibition compétitive », « Inhibition non compétitive », « Inhibition incompétitive », « Inhibition mixte »), I est la concentration d'inhibiteur, lue dans le titre de chaque jeu de données (un jeu par concentration d'inhibiteur ; pour ajuster tous les jeux ensemble, partagez Vmax, Km et Ki par les contraintes `Vmax shared`, `Km shared` et `Ki shared`). L'équation de Morrison (« Inhibition à liaison forte (Morrison) ») complète la famille.

**Exponentielles et croissance.**

```
« Décroissance exponentielle, une phase »    Y = (Y0 − Plateau) · exp(−K · X) + Plateau
« Montée exponentielle, une phase »          Y = Y0 + (Plateau − Y0) · (1 − exp(−K · X))
« Décroissance exponentielle, deux phases »  SpanFast = (Y0 − Plateau) · PercentFast · 0,01
                                             SpanSlow = (Y0 − Plateau) · (100 − PercentFast) · 0,01
                                             Y = Plateau + SpanFast · exp(−KFast · X) + SpanSlow · exp(−KSlow · X)
« Croissance exponentielle »                 Y = Y0 · exp(K · X)
« Croissance logistique »                    Y = YM · Y0 / ((YM − Y0) · exp(−K · X) + Y0)
« Croissance de Gompertz »                   Y = YM · (Y0/YM)^exp(−K · X)
```

Y0 est la valeur en X = 0, Plateau la valeur atteinte aux temps longs, K la constante de vitesse (en inverse de l'unité de X), YM la valeur maximale de la croissance. La famille « Exponentielles » contient aussi la montée à deux phases, la décroissance à trois phases et les variantes « … après un délai » (palier jusqu'à X0, puis décroissance ou montée).

**Pics, sigmoïdes classiques, polynômes.**

```
« Pic gaussien »                     Y = Amplitude · exp(−0,5 · ((X − Mean)/SD)²)
« Pic lorentzien »                   Y = Amplitude / (1 + ((X − Center)/Width)²)
« Pic log-normal »                   Y = (A/X) · exp(−0,5 · (ln(X/GeoMean) / ln(GeoSD))²)
« Gaussienne cumulée, pourcentage »  Y = 100 · zdist((X − Mean)/SD)
« Sigmoïde de Boltzmann »            Y = Bottom + (Top − Bottom) / (1 + exp((V50 − X)/Slope))
« Polynôme, degré 2 »                Y = B0 + B1 · X + B2 · X²
```

Les familles « Droites et polynômes » (droite, droite par l'origine ou par un point fixé, droite horizontale, droites sur log Y ou sur log X et log Y, droite à deux segments, charnière, deux droites sécantes, polynômes de degré 1 à 6, polynômes de degré 2 et 3 centrés sur MeanX, série de puissances), « Croissance » (dont « Croissance bêta puis déclin »), « Fonctions périodiques » et « Linéaire-quadratique (radiobiologie) » (survie cellulaire exp(−(A·X + B·X²)) et ses variantes) complètent la liste. La famille « Courbes d’étalonnage » regroupe des modèles d'étalonnage : droite, droite sur log X, polynômes de degré 2 et 3, hyperbole, sigmoïdes à quatre et cinq paramètres (dose logarithmique ou linéaire), approximant de Padé.

Quand les X sont loin de zéro par rapport à leur étendue (années, ou dates importées sous forme de nombres), choisissez un polynôme centré. Les puissances de X se ressemblent alors tellement que l'ajustement d'un polynôme ordinaire peut échouer : la ligne « Status » indique « Ambiguous » ou « Not converged ». Une colonne X au format **Dates** part de 0 et n'a pas ce problème.

**Paramètres dérivés.** Certaines équations calculent en plus des paramètres dérivés, affichés après les paramètres ajustés : EC50 = 10^LogEC50 (de même IC50, ECF, Ki, A2…), HalfLife = ln(2)/K et Tau = 1/K pour les exponentielles, DoublingTime = ln(2)/K pour la croissance exponentielle.

**Constantes fixées par défaut.** Quelques équations contiennent des constantes qui ne sont pas ajustées : F (80) de « Concentration efficace à F % », Fifty (50) de l'IC50 absolue, HotNM et HotKdNM (1) de « Compétition à un site, Ki », Et (1) de « Michaelis-Menten avec kcat », Et, S et Km de l'équation de Morrison, X0 et Y0 de « Droite passant par un point fixe (X0, Y0) », MeanX des polynômes centrés, X0 des modèles « … après un délai », HotNM et Time0 de « Association suivie d’une dissociation ». Certaines sont calculées à partir des données de chaque jeu : MeanX vaut la moyenne des X du jeu, X0 des modèles « … après un délai » le plus petit X, Time0 le milieu de l'étendue des X. Elles s'affichent « = valeur » dans les résultats. Vérifiez toujours cette valeur et imposez celle de votre expérience par une contrainte (par exemple `F = 90` pour obtenir l'EC90, `Time0 = 10` pour une dissociation lancée à 10 min).

### Équations de l'utilisateur

Tapez votre équation dans « Équation personnalisée » (onglet Modèle). Les règles du langage :

- l'équation donne Y en fonction de X : `Y = …` ; on peut définir des variables intermédiaires, une par ligne, avant la ligne `Y = …` ;
- tout nom qui n'est ni X, ni Y, ni une variable intermédiaire, ni une fonction est un **paramètre** à ajuster ; les noms ne distinguent pas majuscules et minuscules ;
- opérateurs `+ - * / ^`, comparaisons `< > <= >= = <>`, `AND OR NOT`, constante `PI`, et `IF(condition, valeur si vraie, valeur si fausse)` ;
- fonctions : `abs sqrt exp ln log log10 log2 sin cos tan asin acos atan atan2 sinh cosh tanh int floor ceil round min max sign gamma gammaln erf erfc zdist tdist chidist fdist deg rad` ;
- un commentaire commence par `;` ou `//` ;
- une équation **implicite**, où Y figure aussi à droite du signe =, est résolue numériquement pour chaque X (recherche d'une racine en Y) ;
- une équation **différentielle** s'écrit `Y' = …` : Variance l'intègre par la méthode de Runge-Kutta d'ordre 4, en 200 pas, depuis X0 où Y vaut Y0 ; Y0 et X0 sont des paramètres, et il faut presque toujours fixer X0 (`X0 = 0` dans l'onglet Contraintes).

Par exemple, `Y = Span*exp(-K*X) + Plateau`, ou sa forme différentielle `Y' = -K*(Y - Plateau)` avec la contrainte `X0 = 0` et les valeurs initiales `Y0 = 100`, `Plateau = 10`, `K = 0.3`, ajustées aux données « Décroissance exponentielle (cinétique) », donnent le même résultat que l'équation « Décroissance exponentielle, une phase » de la bibliothèque (K = 0,3592, Plateau = 10,90, somme des carrés 38,43).

**Valeurs initiales automatiques des équations de l'utilisateur.** Faute de règle propre à l'équation, Variance devine une valeur d'après le nom du paramètre, en testant les lignes suivantes dans l'ordre :

| Nom du paramètre | Valeur initiale |
|---|---|
| contient « bottom » ou « min », ou s'appelle « Y0 » | plus petite valeur de Y |
| contient « top », « max », « plateau », « amplitude » ou « span » | plus grande valeur de Y |
| contient « ec50 », « ic50 », « center » ou « mean », ou commence par « kd » ou « km » | X du point dont Y est le plus proche du milieu de l'étendue de Y |
| contient « hill » | 1 |
| contient « slope » | pente de la droite des moindres carrés de Y en fonction de X |
| contient « intercept » | ordonnée à l'origine de cette droite |
| commence par « k » | 1 / (étendue de X) |
| tout autre nom | 1 |

Ces règles sont grossières : un paramètre nommé « Slope » reçoit, par exemple, la pente de la droite des moindres carrés, très éloignée d'une pente de Hill (l'exemple travaillé en montre la conséquence) ; un nom qui contient « hill » (HillSlope) part de 1. Donnez donc des valeurs initiales à vos propres équations, dans l'onglet Valeurs initiales de l'analyse ou, une fois pour toutes, par des règles enregistrées avec l'équation (ci-dessous), et contrôlez-les avec « Pas d’ajustement : tracer la courbe des valeurs initiales ».

**Gérer les équations enregistrées.** **Analyse › Équations personnalisées…**, ou le bouton **Gérer les équations enregistrées…** de l'onglet Modèle, ouvre la fenêtre **Équations personnalisées**. À gauche, la liste des équations du projet, avec **Nouvelle** (écrire une nouvelle équation) et **Supprimer** ; à droite, l'équation choisie : **Nom**, **Équation** (les paramètres lus s'affichent dessous, ou l'erreur de syntaxe), puis **Valeurs initiales**, une règle par paramètre, qui remplace la règle automatique (rappelée en grisé, par exemple « automatique : YMAX »). Une règle est un nombre ou une expression des variables calculées sur les données de chaque jeu : XMIN, XMAX, XMID (milieu de l'étendue de X), XMEAN, YMIN, YMAX, YMID, YMEAN, XRANGE, YRANGE, XATYMID (X du point dont Y est le plus proche de YMID), YATXMIN et YATXMAX (Y au plus petit et au plus grand X), SLOPE et INTERCEPT (droite des moindres carrés), N (nombre de points) ; par exemple `0.5*YMAX` ou `XMIN + XRANGE/3`. La liste dépliable « Variables des règles » les rappelle, et ✔ ou ⚠ indique si la règle est valable. **Enregistrer les modifications** enregistre (**Revenir** revient à l'équation enregistrée) : les analyses qui utilisent l'équation, énumérées par « Utilisée par », sont recalculées, et un changement de nom les suit. Une équation utilisée par une analyse ne peut pas être supprimée : choisissez d'abord une autre équation dans ces analyses. Tout s'annule par **Édition › Annuler**. Une valeur donnée dans l'onglet Valeurs initiales d'une analyse l'emporte sur la règle de l'équation.

**Règles des équations de la bibliothèque.** Chaque équation de la bibliothèque a ses propres règles, calculées sur les données de chaque jeu : pour les sigmoïdes, Bottom = plus petite valeur de Y, Top = plus grande, LogEC50 = X du point dont Y est le plus proche de (Ymin + Ymax)/2, HillSlope = 1 ou −1 selon le signe de la pente des données ; pour « Décroissance exponentielle, une phase », Y0 = Y au plus petit X, Plateau = Y au plus grand X, K = 4/(étendue de X) ; pour « Croissance exponentielle » et « Croissance malthusienne », Y0 = |Y au plus petit X| avec le signe de Y au plus grand X, et K = 1/(étendue de X) ; pour « Croissance logistique » et « Croissance de Gompertz », Y0 = |Y au plus petit X| avec le signe de la plus grande valeur de Y (un premier point rendu négatif par le seul bruit ferait partir une croissance positive d'une courbe négative, dont l'ajustement ne sort qu'en envoyant K vers −∞ : une courbe dégénérée, statut « Ambiguous ») ; pour « Michaelis-Menten », Vmax = plus grande valeur de Y et Km = X du point à mi-hauteur ; pour « Pic gaussien », Amplitude = plus grande valeur de Y, Mean = X du point à mi-hauteur, SD = étendue de X / 6. Une valeur donnée dans l'onglet Valeurs initiales remplace la règle ; si le paramètre est borné, la valeur initiale est ramenée dans les bornes.

### Calculs

**Fonction minimisée.** Pour n points (xi, yi) et p paramètres libres θ (les paramètres fixés par une contrainte ne comptent pas), Variance minimise

```
SS(θ) = Σ ri(θ)²        avec   ri(θ) = √(wi · ρi) · ( yi − f(xi ; θ) )

wi : poids de la pondération choisie (1 sans pondération)
ρi : poids robuste (1 sauf en régression robuste)
```

Dans un ajustement global (paramètre partagé), la somme porte sur tous les points de tous les jeux, et θ réunit les paramètres partagés et les paramètres propres à chaque jeu.

**Algorithme de Levenberg-Marquardt.** À chaque itération, Variance calcule la matrice jacobienne J des résidus (Jij = ∂ri/∂θj) par différences finies centrées, avec un pas h = 10⁻⁶ × max(|θj|, 10⁻⁶) (limité par les bornes éventuelles), puis résout le système

```
( JᵀJ + λ · diag(JᵀJ) ) · δ = − Jᵀ r
```

et essaie θ + δ (ramené dans les bornes s'il en sort). Si la somme des carrés n'augmente pas, le pas est accepté et λ est divisé par 10 (minimum 10⁻¹²) ; sinon λ est multiplié par 10 et le pas recalculé. λ vaut 10⁻³ au départ. Un petit λ donne le pas de Gauss-Newton (rapide près du minimum) ; un grand λ donne un petit pas dans la direction de la plus forte pente (sûr loin du minimum).

**Critères de convergence.** Un pas accepté est jugé « petit » si la diminution relative de la somme des carrés, (SSavant − SSaprès)/SSavant, est inférieure à la tolérance (« Rapide » : 10⁻⁴ ; « Intermédiaire », par défaut : 10⁻¹² ; « Stricte » : 10⁻¹⁵) ou si aucun paramètre ne change de plus de 10⁻¹² en valeur relative. L'ajustement a convergé après deux petits pas consécutifs, ou quand plus aucun pas ne peut être accepté (λ dépasse 10¹⁶). Au-delà de 1000 itérations, il est déclaré non convergé. La somme des carrés varie comme le carré de l'écart au minimum : une tolérance de 10⁻¹² laisse les paramètres à environ 10⁻⁶ × √ddl erreur type de leur meilleure valeur (10⁻² × √ddl avec « Rapide »), ce qui garantit tous les chiffres affichés. La mise à l'échelle par diag(JᵀJ) elle-même rend le pas indépendant des unités des paramètres, même pour un paramètre dont l'effet par unité est minuscule (un Y0 qui doit atteindre 10¹⁵ pour multiplier exp(−35)).

**Dernier pas.** Former JᵀJ fait perdre de la précision quand les effets de deux paramètres se compensent presque (Y0 et le plateau d'une exponentielle qui multiplie leur différence par 10¹⁰) : les itérations peuvent alors s'arrêter avant le minimum. Avant de déclarer que l'ajustement a convergé, Variance calcule donc un pas de Gauss-Newton de plus, directement à partir de J (décomposition QR, chaque colonne de J étant ramenée à la longueur 1). Si ce pas ne change aucun paramètre de plus de 10 fois sa valeur et diminue la somme des carrés de plus de 10⁻¹⁰ en valeur relative (de plus que la tolérance avec « Rapide »), il est accepté et les itérations reprennent de là, avec λ = 10⁻³.

**Statut.** La ligne « Status » vaut « Not converged » (1000 itérations atteintes), « Perfect fit » (somme des carrés ≤ 10⁻²⁰ fois la somme des carrés totale de Y : la courbe passe exactement par les points), « At a bound » (un paramètre s'est arrêté sur une de ses bornes), « Ambiguous » (un paramètre a une dépendance supérieure à 0,9999 ou la matrice JᵀJ n'est pas inversible : les données ne déterminent pas tous les paramètres), sinon « Converged ».

**Pondération.** Les poids wi valent :

```
« Aucune pondération »  wi = 1
« Poids 1/Y² »          wi = 1 / Ŷi²          Ŷi = valeur de la courbe en xi
« Poids 1/Y^K »         wi = 1 / |Ŷi|^K
« Poids 1/X »           wi = 1 / |xi|
« Poids 1/X² »          wi = 1 / xi²
« Poids 1/ET² »         wi = 1 / SDi²         SDi = écart-type de la ligne i
```

Les poids en Y utilisent la valeur de la **courbe**, et non la valeur mesurée (une valeur mesurée bruitée donnerait des poids biaisés) ; ils sont donc recalculés à chaque itération. La pondération 1/Y² convient quand l'écart-type est proportionnel à Y (coefficient de variation constant) ; 1/Y^K avec K = 1 quand la variance est proportionnelle à Y (comptages). 1/SD² exige un SD par point : celui des réplicats de la ligne avec « Seulement la moyenne des réplicats », ou celui d'une table saisie en moyenne et SD (ou SEM et N, ou %CV) ; avec des réplicats considérés individuellement, chaque réplicat reçoit le poids 1/SD² de sa ligne. Un point sans SD (une seule valeur dans sa ligne, ou SD nul) empêche l'ajustement : un message l'indique. Avec une pondération, « Sum of Squares », « Sy.x », « RMSE » et « AICc » sont calculés sur les résidus pondérés : avec 1/Y², Sy.x est un écart-type relatif (0,0175 signifie une dispersion d'environ 1,75 % de Y).

**Régression de Poisson.** Pour des comptages, Variance minimise la déviance de Poisson au lieu de la somme des carrés (la pondération est ignorée) :

```
D = Σ di        di = 2 · [ yi · ln(yi/μi) − (yi − μi) ]   (di = 2 μi si yi = 0)
μi = f(xi ; θ)  (au moins 10⁻¹²) ;  résidu de déviance ri = signe(yi − μi) · √di
```

La ligne « Sum of Squares » affiche alors la déviance. Les erreurs types sont celles de la loi de Poisson : la matrice de covariance est l'inverse de l'information de Fisher Σ (∂μi/∂θ)(∂μi/∂θ)ᵀ / μi, calculée avec la jacobienne des résidus de Pearson (yi − μi)/√μi à l'ajustement (dispersion 1, comme une régression de Poisson classique). Si les comptages varient plus que ne le permet une loi de Poisson (surdispersion : χ² de Pearson nettement supérieur aux ddl), cochez « Autoriser la surdispersion (erreurs standard quasi-Poisson) » : la covariance est alors multipliée par φ = χ²/ddl, χ² = Σ (yi − μi)²/μi.

**Régression robuste.** Variance fait d'abord un ajustement par moindres carrés, puis répète (au plus 50 fois) : calcul des résidus ei ; échelle robuste RSDR = P68 × n/(n − p), où P68 est le 68,27ᵉ centile des |ei| (le rang ⌈0,6827 n⌉ des |ei| classés) ; poids de Cauchy (lorentziens) ρi = 1/(1 + (ei/c)²) avec c = 2,385 × RSDR ; nouvel ajustement pondéré. Il s'arrête quand aucun paramètre ne change plus de 10⁻⁸ en valeur relative. Un point très éloigné reçoit un poids proche de 0 et n'attire plus la courbe. La ligne « Sum of Squares » est alors la somme des carrés pondérée par ρi.

**Méthode ROUT (valeurs aberrantes).** La méthode ROUT (Motulsky et Brown, 2006) combine la régression robuste et le taux de fausses découvertes :

1. ajustement robuste (ci-dessus), qui donne les résidus ei et l'échelle RSDR = P68 × n/(n − p) ;
2. pour chaque point, ti = |ei| / RSDR et Pi = P bilatéral de ti selon la loi de Student à n − p ddl ;
3. les résidus sont classés du plus grand au plus petit ; le point de rang i (i = 1 pour le plus grand |ei|) est comparé au seuil Q × i / n, comme dans la procédure de Benjamini et Hochberg. Si le point de rang k est le dernier dont Pk est inférieur à son seuil, les k plus grands résidus sont déclarés aberrants ;
4. avec « Retirer les valeurs aberrantes (ROUT) », ces points sont retirés et la courbe est ajustée de nouveau sur les autres, avec la méthode choisie ; avec « Détecter et signaler les valeurs aberrantes (ROUT), ajuster toutes les données », ils sont seulement comptés (« # outliers ») et l'ajustement porte sur tous les points.

Q est le taux de fausses découvertes admis parmi les points déclarés aberrants : 1 % est la valeur recommandée ; une valeur plus grande détecte plus de points, au prix de plus de faux positifs. Les points éliminés apparaissent comme des cellules vides dans la table de sortie « Residuals ».

**Erreurs types et dépendance.** Au meilleur ajustement, avec J la jacobienne des résidus (pondérés) :

```
ddl = n − p                 s² = SS / ddl
Cov(θ) = s² · (JᵀJ)⁻¹       SE(θj) = √Cov(θ)jj
dépendance(θj) = 1 − 1 / ( (JᵀJ)jj · ((JᵀJ)⁻¹)jj )
```

Si JᵀJ, ramenée à une diagonale unité (les paramètres n'ont pas les mêmes unités), a une valeur propre inférieure à 10⁻¹⁰ fois la plus grande, les données ne déterminent pas les paramètres dans cette direction (par exemple une pente qui croît sans fin quand un seul point se trouve sur la partie raide de la courbe : la somme des carrés diminue toujours, sans minimum) ; ces paramètres reçoivent une variance infinie (erreur type et intervalle asymptotique non affichés) et une dépendance de 1, d'où le statut « Ambiguous ». Une pseudo-inverse leur donnerait au contraire une variance nulle, et une précision illusoire. La dépendance, entre 0 et 1, mesure à quel point un paramètre est redondant avec les autres : une valeur proche de 1 signifie que d'autres combinaisons de paramètres décrivent presque aussi bien les données. Elle s'affiche avec l'option « Dépendance de chaque paramètre » (section « Dependency », une ligne par paramètre) et sert au statut « Ambiguous » (> 0,9999) et au critère « Signaler les ajustements dont une dépendance de paramètre dépasse ».

**Intervalles de confiance asymptotiques** (« Symétriques (approximation asymptotique) ») :

```
θj ± t* · SE(θj)        t* = quantile (1 + C)/2 de la loi de Student à ddl degrés de liberté
                        (C = niveau de confiance ; t* = 2,045 pour 95 % et 29 ddl)
```

Ils supposent que la somme des carrés est une fonction quadratique des paramètres près du minimum ; c'est approximatif pour un modèle non linéaire, surtout avec peu de points.

**Intervalles par profil de vraisemblance** (« Asymétriques (vraisemblance profilée, recommandé) », par défaut). Pour le paramètre θj, le profil SSj(v) est la plus petite somme des carrés obtenue quand θj est fixé à v et que tous les autres paramètres sont réajustés. Les bornes de l'intervalle sont les deux valeurs de v où ce profil atteint

```
SS_cible = SS_min · ( 1 + F*(1, ddl) / ddl )      F* = quantile C de la loi F(1, ddl) = t*²
```

Variance part de la meilleure valeur et avance de chaque côté par pas de SE × 1,6^k (40 pas au plus), sans aller au-delà de 100 × t* × SE : plus loin, le profil est presque plat, et l'endroit où il croiserait la cible dépendrait des arrondis et du chemin des réajustements. À chaque essai, les autres paramètres sont réajustés (1000 itérations au plus) à partir de leurs valeurs au dernier essai situé dans l'intervalle. Quand la somme des carrés atteint la cible, la borne est encadrée par dichotomie (précision relative 10⁻⁷), chaque réajustement partant du dernier essai intérieur. La borne n'est retenue que si deux vérifications la confirment à l'extrémité extérieure de l'encadrement :

- Un dernier réajustement, parti de l'essai intérieur le plus proche, y atteint lui aussi la cible. Un réajustement parti de loin peut s'arrêter avant le minimum, quand l'effet d'un paramètre sur la courbe est tombé sous les arrondis et que sa dérivée numérique est nulle.
- Aucune autre vallée de la somme des carrés n'y passe sous la cible. Le profil est un minimum sur les autres paramètres, et une vallée plus basse peut se trouver loin du chemin suivi, en particulier avec une pondération 1/Y² et peu de points : une décroissance exponentielle descend aussi avec une vitesse négative, depuis un plateau situé au-dessus des données. Chaque autre paramètre des mêmes jeux de données est donc balayé, de 10 fois à un centième de sa meilleure valeur et avec les deux signes, les paramètres restants étant réajustés à chacune de ces valeurs, et un réajustement part de chaque point bas du balayage (100 itérations au plus chacun).

Sinon, la recherche reprend vers l'extérieur depuis la vallée trouvée, d'abord à petits pas. Un réajustement ne compte pas quand un autre paramètre est devenu si grand (plus de 10¹³ fois la valeur essayée) que celle-ci perd ses chiffres quand on additionne les deux. Si le profil remonte au-dessus de la cible puis redescend plus loin, les pas peuvent franchir cette remontée ; la borne est alors celle trouvée au-delà.

Si la borne n'est pas atteinte (contrainte rencontrée, courbe non calculable, ou 100 × t* × SE atteint), ou si elle a été trouvée après un changement de vallée, là où la courbe multiplie les arrondis d'un paramètre par plus de 10 millions, elle est inconnue : la cellule affiche « ??? » à sa place (par exemple « ??? to 4.419 »), ou « (Very wide) » si les deux bornes manquent. Ces intervalles peuvent être asymétriques et sont plus fiables que les intervalles asymptotiques (Bates et Watts, 1988). Après une régression robuste, le profil est calculé par moindres carrés avec les poids robustes finaux.

**Paramètres dérivés.** Un paramètre dérivé qui dépend d'un seul paramètre libre (EC50 = 10^LogEC50, HalfLife = ln(2)/K) reçoit pour intervalle la transformation des bornes de ce paramètre : par exemple [10^borne inférieure ; 10^borne supérieure] pour EC50. S'il dépend de plusieurs paramètres libres, sa cellule d'intervalle est vide.

**Bandes de confiance et de prédiction.** En chaque point x de la courbe, avec g le gradient de f par rapport aux paramètres (différences centrées) :

```
Var(Ŷ(x)) = gᵀ · Cov(θ) · g
bande de confiance :  Ŷ(x) ± t* · √( gᵀ Cov(θ) g )
bande de prédiction : Ŷ(x) ± t* · √( gᵀ Cov(θ) g + s² / w(x) )
```

En chaque X, la bande de confiance contient la vraie valeur de la courbe avec la probabilité C (bande ponctuelle : la probabilité ne vaut pas pour toute la courbe à la fois) ; la bande de prédiction, plus large, contient en chaque X un nouveau point avec la probabilité C. La bande de prédiction ajoute la variance d'un nouveau point, s²/w(x), où s² est la variance résiduelle (pondérée) de l'ajustement et w(x) le poids qu'aurait un point en x (1 sans pondération, 1/Ŷ(x)² avec 1/Y², 1/x² avec 1/X², etc.). Avec « Poids 1/ET² », le SD d'un nouveau point est inconnu : la bande de prédiction n'est pas tracée, et un avertissement l'indique.

**Qualité d'ajustement.** Pour chaque jeu de données, sur les points ajustés (sans les valeurs aberrantes éliminées) :

```
R squared = 1 − Σ ei² / Σ (yi − ȳ)²           (résidus non pondérés ei = yi − Ŷi)
Sy.x      = √( SS / ddl )
RMSE      = √( SS / n )
AICc      = n · ln(SS/n) + 2K + 2K(K + 1) / (n − K − 1)      K = p + 1
```

K compte les paramètres libres plus un pour la variance. Dans un ajustement global, « Degrees of Freedom », « Sum of Squares », « Sy.x », « RMSE » et « AICc » sont ceux de l'ensemble (même valeur dans chaque colonne), tandis que « R squared » est calculé pour chaque jeu.

**Diagnostics : test des séquences** (« Test des séquences »). Les résidus sont rangés par X croissant (les réplicats d'un même X dans l'ordre des sous-colonnes) ; avec n1 résidus positifs, n2 négatifs et R séquences, P est la probabilité exacte d'observer R séquences ou moins si les signes se succédaient au hasard (calcul du chapitre 16). Trop peu de séquences signale des points qui restent du même côté de la courbe sur des plages de X : le modèle ne suit pas la forme des données.

**Diagnostics : normalité des résidus.** Test omnibus de D'Agostino-Pearson (chapitre 10), à partir de 8 résidus (« Too few values » sinon).

**Diagnostics : test des réplicats** (défaut d'ajustement). Avec k valeurs de X distinctes et des réplicats, la dispersion des réplicats autour de leur moyenne (erreur pure) est comparée à la dispersion autour de la courbe :

```
SSpe = Σ_groupes Σ (y − ȳgroupe)²           ddl_pe   = n − k
SSlack = SS − SSpe                          ddl_lack = k − p
F = (SSlack / ddl_lack) / (SSpe / ddl_pe)   P = P(F(ddl_lack, ddl_pe) ≥ F)
```

Un P petit signifie que les moyennes s'écartent de la courbe plus que ne l'explique la dispersion des réplicats : le modèle est inadapté. Sans réplicats, la cellule affiche « No replicates » ; avec une pondération, « Not available with weighting ». SS et p sont ceux du jeu : la somme des carrés de ses résidus et ses paramètres libres (en ajustement global, les paramètres partagés comptent pour chaque jeu).

**Diagnostics : test d'homoscédasticité de Breusch-Pagan.** Régression des carrés des résidus ei² sur les valeurs ajustées Ŷi ; avec R² de cette régression, la statistique n · R² suit une loi du χ² à 1 ddl (forme studentisée de Koenker). Un P petit signifie que la dispersion varie avec Y (envisagez une pondération). Il faut au moins 5 points.

**Diagnostics : asymétrie de Hougaard.** Pour chaque paramètre, avec L = (JᵀJ)⁻¹, Jtj = ∂f(xt)/∂θj et Wjkl = Σt Jtj · ∂²f(xt)/∂θk∂θl (dérivées numériques ; avec une pondération, les dérivées de chaque point sont multipliées par la racine de son poids),

```
g(θi) = − s⁴ · Σj Σk Σl Lij Lik Lil (Wjkl + Wkjl + Wljk) / (s² · Lii)^(3/2)
```

C'est l'asymétrie de la distribution d'échantillonnage de l'estimateur. Interprétation (ligne « Interpretation », d'après Ratkowsky) : |g| < 0,1, comportement presque linéaire ; 0,1 à 0,25, raisonnable ; > 0,25, préférez les intervalles par profil ; > 1, très non linéaire (envisagez une autre paramétrisation, par exemple LogEC50 plutôt que EC50).

**Comparaison de deux modèles** (onglet Comparer). Les deux modèles sont ajustés aux mêmes points de chaque jeu, ceux de l'ajustement principal (sans les valeurs aberrantes éliminées). Le modèle 1 garde ses contraintes et ses valeurs initiales ; après un ajustement global (paramètres partagés), il est réajusté à chaque jeu seul, ce qu'indique une ligne « Note ». Le modèle 2 (« Équation alternative (modèle 2) ») reçoit ses valeurs initiales automatiques et les lignes de l'onglet Contraintes qui nomment ses propres paramètres. Le modèle « le plus simple » est celui qui a le moins de paramètres libres.

```
Test F de la somme des carrés supplémentaire (modèles emboîtés) :
F = ( (SS1 − SS2) / (ddl1 − ddl2) ) / ( SS2 / ddl2 )
P = P( F(ddl1 − ddl2, ddl2) ≥ F )          1 = modèle simple, 2 = modèle complexe

AICc :
Δ = AICc(complexe) − AICc(simple)
probabilité que le modèle simple soit le bon = e^(Δ/2) / (1 + e^(Δ/2))
```

Avec le test F, le modèle complexe est préféré si P < α, le seuil « Seuil de signification (alpha) des tests F » de l'onglet Comparer (0,05 par défaut) ; avec l'AICc, le modèle simple est préféré si sa probabilité atteint 50 %. Le test F n'est valable que si le modèle simple est un cas particulier du complexe (modèles emboîtés, par exemple HillSlope fixé à 1) ; si les deux modèles ont autant de paramètres, le test F ne s'applique pas : « Preferred model » indique « Same number of parameters: no F test » et F et P restent vides. L'AICc utilise le nombre de points ajustés. L'AICc compare aussi des modèles non emboîtés.

**Comparaison des jeux de données** (« Comparer les jeux de données »). Variance ajuste chaque jeu séparément, avec tous ses paramètres (somme SSsép des sommes des carrés, somme ddlsép des ddl), puis tous les jeux ensemble en partageant soit tous les paramètres (« Une seule courbe pour tous les jeux de données »), soit le paramètre nommé (« La valeur d’un paramètre diffère-t-elle entre les jeux de données ? ») : somme des carrés SSglob et ddlglob. Le partage est l'hypothèse nulle ; le test F de la somme des carrés supplémentaire la compare au modèle des ajustements séparés :

```
F = ( (SSglob − SSsép) / (ddlglob − ddlsép) ) / ( SSsép / ddlsép )
P = P( F(ddlglob − ddlsép, ddlsép) ≥ F )
```

Ces ajustements utilisent la méthode, la pondération, les contraintes et les valeurs initiales de l'analyse (pour un paramètre partagé, les règles automatiques portent sur l'ensemble des points), sur les points de l'ajustement principal (sans les valeurs aberrantes éliminées). La conclusion compare P au seuil α de l'onglet Comparer. Il faut au moins deux jeux de données.

**Interpolation.** Pour chaque ligne qui a une valeur Y (moyenne des réplicats) mais pas de X, Variance cherche X tel que f(X) = Y entre Xmin − 10 % et Xmax + 10 % de l'étendue des X du jeu : il parcourt cet intervalle en 400 pas, s'arrête au premier changement de signe de f(X) − Y et affine la racine par la méthode de Brent. L'intervalle de confiance de X est formé par les abscisses où la droite horizontale d'ordonnée Y coupe les deux bandes de confiance de la courbe (Ŷ(x) ± demi-largeur = Y). Il traduit l'incertitude de la courbe, pas la dispersion de la mesure de l'inconnue elle-même.

### Lire les résultats

Onglet « Main results », une colonne par jeu de données ; la première ligne rappelle le nom du modèle.

- « Fitted parameters » : la meilleure valeur de chaque paramètre (« = valeur » pour un paramètre fixé), puis les paramètres dérivés (EC50, HalfLife…). Une valeur n'a de sens qu'avec son intervalle de confiance.
- « Std. Error » : erreurs types asymptotiques des paramètres libres.
- « 95% CI (profile likelihood) » ou « 95% CI (asymptotic) » (le pourcentage suit le niveau choisi) : intervalles des paramètres libres et des paramètres dérivés. Un intervalle très large, « ??? » ou « (Very wide) » signale un paramètre mal déterminé par les données.
- « Goodness of Fit » : « Degrees of Freedom » (n − p), « R squared », « Sum of Squares », « Sy.x » (écart-type des points autour de la courbe, dans l'unité de Y sans pondération), « RMSE » et « AICc ». R² mesure la part de la variance de Y suivie par la courbe ; un R² élevé ne prouve pas que le modèle est juste (une courbe fausse peut donner 0,94, voir l'exemple) et il ne sert pas à comparer des modèles. L'AICc n'a pas de sens isolément : il sert à comparer des modèles ajustés aux mêmes données.
- « Number of points » : « X values » (valeurs de X distinctes), « Y values analyzed » (points utilisés, sans les valeurs aberrantes éliminées) et, avec ROUT, « # outliers ».
- « Status » : « Converged », ou un avertissement (voir Calculs) qui doit faire regarder la courbe de près.
- Selon les options : « Diagnostics » avec « Homoscedasticity P (Breusch-Pagan) », « Runs test P value », « Residuals normality P (D'Agostino-Pearson) » et « Replicates test P (lack of fit) » ; « Hougaard's skewness » (une ligne par paramètre, puis « Interpretation ») ; « Flags » avec « Flagged? » (« No », ou « Yes: » suivi des raisons, par exemple « R² < 0.9; runs test failed »).

Autres onglets : « Interpolated X values » (colonnes « Y », « X » et « 95% CI », une section par jeu ; « Out of range » si la valeur de Y n'est pas atteinte par la courbe) ; « Comparison of models » (« Model 1: … », « Model 2: … », « Note » après un ajustement global, « Preferred model », puis « F », « DFn », « DFd », « P value » ou « AICc (simpler model) », « AICc (more complex model) », « Probability simpler model is correct (%) », et « SS (simpler model) », « SS (more complex model) ») ; « Comparison of data sets » (colonne « Value » : la question posée, « Null hypothesis », « Alternative hypothesis », « P value », « Conclusion at α = 0.05 » (avec le seuil choisi), « Preferred model », « F », « DFn », « DFd », les paramètres de l'ajustement partagé sous « Curve shared by all data sets » ou « Shared value », puis « Sums of squares » : « SS (shared parameters) », « SS (separate fits) », « DF (shared parameters) », « DF (separate fits) »).

Selon les choix de l'onglet Sortie : « Summary of LogEC50 » (par exemple ; colonnes du paramètre et « Std. Error », une ligne par jeu) avec sa table de sortie du même nom ; « Ki (Cheng-Prusoff) » (« IC50 », « Ki », « LogKi », l'intervalle de confiance de Ki, puis la concentration et le Kd utilisés) ; « Dose ratios » (« EC50 », « log[Antagonist] », « Dose ratio », « log(Dose ratio - 1) » pour chaque jeu, puis « Schild slope », « pA2 (minus the X-intercept) » et « Number of points ») avec la table de sortie « Schild plot ». Un avertissement en haut des résultats explique ce qui manque (paramètre introuvable, titres non numériques, concentrations non saisies, moins de deux concentrations d'antagoniste).

Table de sortie « Residuals » (option « Table des résidus », cochée par défaut) : une table XY dont la colonne X reprend les X des points et dont chaque jeu (« Control residuals », par exemple) contient les résidus non pondérés yi − Ŷi. Tracez-la (**Tracer ces résultats**) : les résidus doivent former une bande horizontale centrée sur 0.

Sur le graphe des données, chaque jeu reçoit sa courbe (« Control fit », par exemple) et, si demandé, ses bandes.

Le dernier onglet, « Résumé des résultats », énonce en phrases, pour chaque jeu, la part de la variance suivie par la courbe (R²) et le statut de l'ajustement, puis, selon l'onglet Comparer, le modèle préféré (avec la valeur P du test F ou la probabilité de l'AICc) ou la comparaison des jeux de données (une courbe pour tous, ou un paramètre partagé).

### Exemple travaillé

**Les données.** Exemple XY « Dose-réponse (log de la dose, réplicats) » : 11 concentrations d'agoniste, de 10⁻⁹ à 10⁻⁴ M, entrées en logarithme (X de −9 à −4 par pas de 0,5), réponse mesurée en triple, sans antagoniste (« Control ») et en présence d'un antagoniste (« With antagonist »).

**L'ajustement.** **Analyse › Courbes et régression › Régression non linéaire**, options par défaut (« Agoniste, log dose, pente variable (4PL) », moindres carrés, intervalles par profil). Les deux ajustements convergent (« Converged »), avec n = 33 points et 33 − 4 = 29 ddl :

| Paramètre | Control | IC à 95 % | With antagonist | IC à 95 % |
|---|---|---|---|---|
| Bottom | 2,279 | 0,363 à 4,110 | 2,166 | 0,858 à 3,449 |
| Top | 101,4 | 99,96 à 103,0 | 99,41 | 96,82 à 102,2 |
| LogEC50 | −6,780 | −6,819 à −6,740 | −5,605 | −5,649 à −5,558 |
| HillSlope | 1,041 | 0,956 à 1,136 | 1,071 | 0,975 à 1,177 |
| EC50 (M) | 1,661 × 10⁻⁷ | 1,517 à 1,818 × 10⁻⁷ | 2,485 × 10⁻⁶ | 2,242 à 2,765 × 10⁻⁶ |
| R squared | 0,9976 | | 0,9969 | |
| Sum of Squares | 135,4 | | 145,8 | |
| Sy.x | 2,161 | | 2,242 | |
| AICc | 58,81 | | 61,26 | |

Les valeurs initiales (méthode « Pas d’ajustement : tracer la courbe des valeurs initiales ») étaient, pour Control : Bottom = 2,009 (plus petit Y), Top = 103,6 (plus grand Y), LogEC50 = −7 (le Y le plus proche de (2,009 + 103,6)/2 = 52,80 est 40,97, en X = −7) et HillSlope = 1.

**Vérification à la main (Control).** Avec SS = 135,415 :

```
Sy.x  = √(135,415 / 29) = √4,6695 = 2,161          RMSE = √(135,415 / 33) = 2,026
AICc  = 33 · ln(135,415/33) + 2·5 + 2·5·6/(33 − 5 − 1)
      = 33 × 1,41184 + 10 + 2,222 = 58,81                 (K = 4 + 1 = 5)
IC asymptotique de LogEC50 : −6,7796 ± 2,0452 × 0,019222 = −6,819 à −6,740
profil : SS_cible = 135,415 × (1 + 4,1830/29) = 154,95 → −6,8191 à −6,7404
EC50  = 10^−6,7796 = 1,661 × 10⁻⁷ M (166 nM) ; IC : 10^−6,8191 à 10^−6,7404 = 152 à 182 nM
```

Les deux intervalles de LogEC50 coïncident presque : l'asymétrie de Hougaard de LogEC50 est minime (−0,0099), alors que l'intervalle de l'EC50 elle-même est asymétrique (166 − 152 = 14 nM d'un côté, 182 − 166 = 16 nM de l'autre).

**Diagnostics** (les cinq cases cochées) :

| Diagnostic | Control | With antagonist |
|---|---|---|
| Runs test P value | 0,5000 | 0,5174 |
| Residuals normality P (D'Agostino-Pearson) | 0,2024 | 0,0381 |
| Replicates test P (lack of fit) | 0,6722 | 0,7354 |
| Homoscedasticity P (Breusch-Pagan) | 0,0106 | 0,3573 |
| Hougaard's skewness, la plus forte (HillSlope) | 0,142 | 0,154 |

Le test des réplicats se vérifie à la main pour Control : la somme des carrés des réplicats autour de leur moyenne vaut SSpe = 110,76 (33 − 11 = 22 ddl), d'où SSlack = 135,42 − 110,76 = 24,65 (11 − 4 = 7 ddl) et F = (24,65/7)/(110,76/22) = 3,522/5,035 = 0,699, P = 0,67 : les moyennes ne s'écartent pas plus de la courbe que ne le prévoit la dispersion des réplicats. Le test des séquences (17 séquences pour 16 résidus positifs et 17 négatifs) ne signale rien non plus. Deux P sont inférieurs à 0,05 : la normalité pour With antagonist (deux réplicats valent exactement 0 au bas de la courbe) et l'homoscédasticité pour Control, dont les triplets sont plus dispersés dans le haut de la courbe (écart-type de 2,2 à 3,3 pour X ≥ −6) que dans le bas (0,1 à 2,2 pour X ≤ −7,5). Sur ces huit tests, un ou deux P < 0,05 peuvent survenir par hasard ; une pondération 1/Y² serait ici excessive, car elle supposerait un écart-type des dizaines de fois plus grand en haut (Y ≈ 100) qu'en bas (Y ≈ 3). Les asymétries de Hougaard sont toutes inférieures à 0,25 : les intervalles sont fiables.

**Trois paramètres suffisent-ils ?** Onglet Comparer, « Test F de la somme des carrés supplémentaire », modèle 2 « Agoniste, log dose, pente 1 (3 paramètres) » (HillSlope fixé à 1). Pour Control, SS passe de 139,778 (3 paramètres, 30 ddl) à 135,415 (4 paramètres, 29 ddl) :

```
F = ((139,778 − 135,415) / (30 − 29)) / (135,415 / 29) = 4,3626 / 4,6695 = 0,934
P = 0,3417 (F à 1 et 29 ddl)          With antagonist : F = 2,240, P = 0,1453
AICc : 57,07 (3 paramètres) contre 58,81 ; Δ = 1,747
probabilité que le modèle à 3 paramètres soit le bon = e^0,874 / (1 + e^0,874) = 70,55 %
                                      (With antagonist : 60,92 contre 61,26, 54,21 %)
```

« Preferred model » indique le modèle à trois paramètres pour les deux jeux. Les données sont compatibles avec une pente de Hill égale à 1 (les intervalles de HillSlope contiennent 1), mais un P > 0,05 ne prouve pas que la pente vaut exactement 1.

**L'antagoniste modifie-t-il l'EC50 ?** Onglet Comparer, « La valeur d’un paramètre diffère-t-elle entre les jeux de données ? », paramètre LogEC50. Les ajustements séparés totalisent SSsép = 135,415 + 145,817 = 281,232 (58 ddl) ; avec un LogEC50 commun, SSglob = 4968,4 (59 ddl) : F = (4968,4 − 281,23)/(281,232/58) = 4687,2/4,849 = 966,7, F(1, 58), P < 0,0001. La différence est massive : les LogEC50 diffèrent de 1,175 unité log, soit un rapport des EC50 de 10^1,175 = 15. Avec le paramètre HillSlope, en revanche, F = (282,230 − 281,232)/4,849 = 0,206, P = 0,6517 (pente commune 1,055) ; avec Top, F = 1,772, P = 0,1884 ; et « Une seule courbe pour tous les jeux de données » donne F = 783,8 (4, 58), P < 0,0001. Un déplacement parallèle de la courbe, sans changement de pente ni de maximum, est ce qu'on attend d'un antagoniste compétitif. Pour estimer les paramètres avec une pente commune, ajoutez la contrainte `HillSlope shared` : l'ajustement global donne HillSlope = 1,055 (IC à 95 % 0,992 à 1,123), avec 66 − 7 = 59 ddl.

**Un minimum local.** Tapez la même équation dans « Équation personnalisée » : `Y = Bottom + (Top-Bottom)/(1+10^((LogEC50-X)*Slope))` (jeu Control). Faute de règle propre, Slope part de la pente de la droite des moindres carrés, 24,88. L'ajustement s'arrête dans une autre vallée : Slope = 223,2 (une marche d'escalier verticale en X = −7), Sum of Squares = 3085 au lieu de 135,4, statut « Ambiguous », intervalle de Slope « (Very wide) »… et pourtant R² = 0,9448. Avec `Slope = 1` dans l'onglet Valeurs initiales, ou en nommant le paramètre HillSlope (qui part alors de 1), on retrouve exactement le résultat de la bibliothèque.

**Une valeur aberrante.** Remplacez dans Control le premier réplicat de X = −7 (36,67) par 60. Sans traitement, LogEC50 = −6,853 et Sy.x = 4,045. Avec « Retirer les valeurs aberrantes (ROUT) » et Q = 1 %, « # outliers » vaut 1 et « Y values analyzed » 32 : la courbe, ajustée sans ce point, donne LogEC50 = −6,789 (−6,831 à −6,747) et Sy.x = 2,142, proches des valeurs d'origine. Dans l'ajustement robuste, le résidu de ce point vaut 19,81 et RSDR = 2,397 : t = 8,27 (29 ddl), P ≈ 4 × 10⁻⁹, bien inférieur au seuil 0,01 × 1/33 = 0,0003. Le résidu suivant (4,21 ; t = 1,76 ; P = 0,090) reste très au-dessus de son seuil (0,01 × 2/33 = 0,0006) : un seul point est déclaré aberrant.

**Pondération.** Avec l'exemple « Vitesse enzymatique vs substrat » (8 concentrations de substrat en double) et l'équation « Michaelis-Menten », l'ajustement sans pondération donne Vmax = 119,8 et Km = 5,974 µM (IC à 95 % 5,669 à 6,294), Sy.x = 1,202. Mais l'écart entre doublons croît avec la vitesse (0,13 en X = 0,5 ; 3,6 en X = 32) : la dispersion est à peu près proportionnelle à Y, et la pondération « Poids 1/Y² » convient mieux : Vmax = 119,7, Km = 5,943 µM (5,761 à 6,132), et Sy.x = 0,0175, soit une dispersion d'environ 1,75 % de Y. L'intervalle de Km est plus étroit, car les points précis des faibles concentrations pèsent davantage.

### Rédiger les résultats

« Les courbes concentration-réponse ont été ajustées par régression non linéaire (modèle logistique à quatre paramètres, moindres carrés, Variance ; 11 concentrations en triple). En l'absence d'antagoniste, LogEC50 = −6,78 (IC à 95 % par profil de vraisemblance −6,82 à −6,74), soit EC50 = 166 nM (152 à 182 nM), pente de Hill 1,04 (0,96 à 1,14). L'antagoniste déplaçait la courbe vers la droite (LogEC50 = −5,60 ; −5,65 à −5,56 ; rapport des EC50 = 15 ; test F de la somme des carrés supplémentaire, F(1, 58) = 966,7, P < 0,0001) sans modifier la pente (F(1, 58) = 0,21, P = 0,65) ni le maximum (F(1, 58) = 1,77, P = 0,19). »

Indiquez toujours l'équation, la méthode (pondération, contraintes, partage de paramètres, traitement des valeurs aberrantes), le nombre de points et la méthode des intervalles.

### Pièges fréquents

- **Ne pas regarder la courbe.** Un statut « Converged » et un R² élevé n'excluent ni un minimum local ni un modèle inadapté (voir l'exemple : R² = 0,94 pour une courbe fausse).
- **Des plateaux non définis.** Sans doses assez faibles ou assez fortes, Bottom ou Top sont mal déterminés : intervalles immenses, statut « Ambiguous ». Fixez le plateau à une valeur justifiée par des témoins (`Bottom = 0`), ou complétez la gamme de doses.
- **Une équation qui ne correspond pas à X.** Les équations « log(…) » attendent le logarithme des concentrations en X ; les équations « [Agonist] », « X is concentration » attendent les concentrations. Une concentration nulle n'a pas de logarithme : la ligne correspondante n'est pas utilisable avec une équation en log.
- **Choisir le modèle d'après R²** : un modèle à plus de paramètres a toujours une somme des carrés plus faible. Comparez avec le test F (modèles emboîtés) ou l'AICc.
- **Des réplicats non indépendants** traités comme des points indépendants : les intervalles sont faussement étroits. Utilisez la moyenne de chaque point (« Seulement la moyenne des réplicats »).
- **Un modèle trop riche pour les données** (deux sites, deux phases, cinq paramètres avec dix points) : paramètres absurdes, statut « Ambiguous », intervalles « (Very wide) ».
- **Éliminer des points sans raison.** ROUT doit rester un garde-fou décidé avant l'analyse, avec un Q faible (1 %) ; signalez toujours le nombre de points éliminés.
- **Choisir la pondération après coup**, pour améliorer le résultat. Elle doit refléter ce qu'on sait de la variabilité de la mesure.
- **Extrapoler** la courbe au-delà des X mesurés : rien ne garantit que le modèle y reste valable.
- **Oublier les unités** : l'EC50 est dans l'unité de 10^X (en M si X est le log de concentrations molaires) ; une constante de vitesse K est en inverse de l'unité de X.

## Interpolation sur une courbe d’étalonnage

Une courbe d'étalonnage relie un signal mesuré (absorbance, fluorescence, radioactivité, Ct) à des quantités connues (les étalons). L'analyse Interpolation sur une courbe d’étalonnage ajuste un modèle aux étalons, puis lit sur la courbe la quantité X de chaque échantillon inconnu à partir de son signal Y, avec un intervalle de confiance. C'est la même analyse que Régression non linéaire, avec deux réglages par défaut différents : l'équation « Courbe d’étalonnage : 4PL, log dose » et la case « Interpoler les inconnues sur la courbe d’étalonnage » cochée. Toutes les options décrites plus haut (pondération, contraintes, ROUT, intervalles, diagnostics) s'appliquent donc.

### Quand l'utiliser

- Dosages immunologiques (ELISA, RIA), dosages de protéines (Bradford, BCA), courbes d'étalonnage de qPCR, de chromatographie, de spectrophotométrie…
- Choisissez le modèle d'après la forme de la courbe d'étalonnage, de préférence dans la famille « Courbes d’étalonnage » : « Courbe d’étalonnage : droite » dans la zone linéaire d'un dosage ; « Courbe d’étalonnage : quadratique » pour une légère courbure ; « Courbe d’étalonnage : 4PL, log dose » ou sa version asymétrique à cinq paramètres pour les dosages immunologiques, qui donnent une sigmoïde en X logarithmique ; « Courbe d’étalonnage : hyperbole » pour une saturation.
- Pour une droite, **Régression linéaire simple** (chapitre 16) offre aussi l'interpolation.
- Ne l'utilisez pas pour des échantillons dont le signal sort de la gamme des étalons : diluez-les et dosez-les de nouveau.

### Hypothèses et vérifications

- **Le modèle décrit correctement les étalons** sur toute la gamme : regardez la courbe et les résidus, cochez « Test des séquences » ; avec des étalons en réplicats, « Test d’inadéquation (réplicats) ».
- **Les inconnus sont mesurés dans les mêmes conditions** que les étalons (même plaque, même matrice, même dilution ou dilution prise en compte).
- **Le signal de l'inconnu est dans la gamme des étalons.** Variance ne cherche la solution qu'entre la plus petite et la plus grande valeur de X des étalons, élargies de 10 % de leur étendue de chaque côté ; au-delà, il affiche « Out of range ». Entre les extrémités et ces 10 %, il s'agit déjà d'une extrapolation, peu fiable.
- **La courbe est monotone** dans la gamme (toujours croissante ou toujours décroissante). Sinon, plusieurs X donnent le même Y ; Variance retient la première solution rencontrée en partant des petits X.
- Les hypothèses de la régression (dispersion normale, homoscédasticité ou pondération adaptée, indépendance) s'appliquent à l'ajustement des étalons ; les dosages immunologiques ont souvent une dispersion qui croît avec le signal (pondération 1/Y² à envisager).

### Pas à pas dans Variance

1. Créez une table **XY**. Dans les premières lignes, entrez les étalons : la quantité connue en X (son logarithme si le nom de l'équation indique « log dose »), le signal en Y (réplicats acceptés). Dans les lignes suivantes, entrez les inconnus : **X vide**, signal en Y **dans le même jeu de données** que les étalons (s'il y a des réplicats, leur moyenne est interpolée). Donnez un titre à chaque ligne d'inconnu (colonne des libellés de lignes) : il identifiera l'échantillon dans les résultats (sinon « Row n »). Les lignes sans X ne participent pas à l'ajustement.
2. Choisissez **Analyse › Courbes et régression › Interpolation sur une courbe d’étalonnage** (ou **Analyser**, puis « Interpolation sur une courbe d’étalonnage » dans la fenêtre « Choisir une analyse »).
3. La fenêtre « Interpolation sur une courbe d’étalonnage - Paramètres » a les mêmes onglets que celle de Régression non linéaire. Onglet **Modèle** : choisissez l'équation (par défaut « Courbe d’étalonnage : 4PL, log dose ») ; « Interpoler les inconnues sur la courbe d’étalonnage » est cochée. Onglet **Options** : « Niveau de confiance (%) » fixe le niveau de l'intervalle des X interpolés. Les autres onglets se règlent comme pour une régression non linéaire (par exemple une pondération dans l'onglet Méthode, des bandes de confiance dans l'onglet Confiance pour visualiser l'incertitude de la courbe).
4. Onglet **Jeux de données** : cochez le ou les jeux qui contiennent étalons et inconnus (chaque jeu a sa propre courbe et ses propres inconnus).
5. Cliquez sur **OK**.

### Calculs

L'ajustement des étalons est celui de Régression non linéaire (moindres carrés par l'algorithme de Levenberg-Marquardt, voir plus haut). Pour chaque inconnu de signal Y :

```
X interpolé : solution de f(X ; θ̂) = Y, cherchée entre Xmin − 0,1·(Xmax − Xmin)
              et Xmax + 0,1·(Xmax − Xmin) : balayage en 400 pas, premier changement
              de signe de f(X) − Y, puis méthode de Brent (tolérance 10⁻¹²)

intervalle :  abscisses où f(X) + h(X) = Y et où f(X) − h(X) = Y
              h(X) = t* · √( gᵀ Cov(θ) g )   (demi-largeur de la bande de confiance)
```

Le calcul est numérique pour toutes les équations, mais il redonne la formule inverse quand elle existe. Pour le modèle à quatre paramètres :

```
X = LogEC50 − log( (Top − Bottom) / (Y − Bottom) − 1 ) / HillSlope
```

L'intervalle de confiance de X ne dépend pas de la méthode choisie pour les intervalles des paramètres : il vient toujours des bandes de confiance asymptotiques. Il traduit l'incertitude de la courbe d'étalonnage, mais pas la variabilité de la mesure de l'inconnu (ni ses réplicats) : l'incertitude totale sur la quantité d'un échantillon est plus grande. Si une bande n'est pas coupée dans l'intervalle de recherche, la cellule affiche « (Very wide) ».

### Lire les résultats

- L'onglet « Main results » donne l'ajustement de la courbe d'étalonnage, comme pour une régression non linéaire : vérifiez le statut, la courbe, les résidus.
- L'onglet « Interpolated X values » a trois colonnes, « Y » (signal de l'inconnu), « X » (valeur interpolée) et « 95% CI » (le libellé suit le niveau de confiance), avec une section par jeu de données et une ligne par inconnu, intitulée d'après le libellé de la ligne. « Out of range » signale un signal hors de la gamme.
- Si X est un logarithme, la quantité est 10^X, et son intervalle [10^borne inférieure ; 10^borne supérieure] (asymétrique). Variance n'effectue pas cette transformation : faites-la vous-même (ou avec une colonne calculée).

### Exemple travaillé

Données : exemple XY « Dose-réponse (log de la dose, réplicats) », jeu « Control », utilisé comme courbe d'étalonnage (11 étalons de 10⁻⁹ à 10⁻⁴ M, en triple, X = log de la concentration). Ajoutez trois lignes à la fin de la table, intitulées « Unknown 1 », « Unknown 2 » et « Unknown 3 », sans X, avec les signaux 25, 50 et 80 dans la première sous-colonne de Control. Lancez **Interpolation sur une courbe d’étalonnage** avec les options par défaut (jeu Control coché).

L'ajustement est celui de l'exemple précédent : Bottom = 2,2792, Top = 101,4364, LogEC50 = −6,7796, HillSlope = 1,04134. L'onglet « Interpolated X values » donne :

| Inconnu | Y | X (log M) | IC à 95 % de X | Concentration 10^X | IC à 95 % |
|---|---|---|---|---|---|
| Unknown 1 | 25 | −7,286 | −7,330 à −7,242 | 51,8 nM | 46,7 à 57,3 nM |
| Unknown 2 | 50 | −6,811 | −6,841 à −6,781 | 154,6 nM | 144,1 à 165,7 nM |
| Unknown 3 | 80 | −6,242 | −6,287 à −6,196 | 572 nM | 516 à 637 nM |

**Vérification à la main pour Y = 50.**

```
(Top − Bottom)/(Y − Bottom) − 1 = 99,1573 / 47,7208 − 1 = 1,07786
log(1,07786) = 0,032562        0,032562 / 1,04134 = 0,031270
X = −6,7796 − 0,0313 = −6,8109          10^−6,8109 = 1,546 × 10⁻⁷ M
```

L'intervalle se retrouve approximativement : en X = −6,811, la demi-largeur de la bande de confiance vaut h = 1,795 (unités de Y) et la pente de la courbe 59,36 unités de Y par unité log ; ΔX ≈ 1,795/59,36 = 0,030, d'où −6,841 à −6,781. Remarquez que Y = 50 ne correspond pas exactement à LogEC50 (−6,780) : le milieu de la courbe est (Bottom + Top)/2 = 51,86, et non 50. L'intervalle est le plus étroit au milieu de la courbe, où elle est la plus pentue, et s'élargit vers les plateaux, où un petit écart de Y correspond à un grand écart de X.

### Rédiger les résultats

« Les concentrations ont été déterminées par interpolation sur une courbe d'étalonnage logistique à quatre paramètres (11 étalons en triple, X = log de la concentration, moindres carrés ; Variance). L'échantillon 2 contenait 155 nM (IC à 95 % 144 à 166 nM ; l'intervalle ne tient compte que de l'incertitude de la courbe d'étalonnage). »

### Pièges fréquents

- **Inconnus dans un autre jeu de données** : ils doivent être dans le même jeu que les étalons, sans valeur de X ; un jeu qui ne contient que des inconnus n'a pas de courbe et est ignoré.
- **Oublier de revenir à l'échelle d'origine** quand X est un logarithme (10^X), ou oublier le facteur de dilution de l'échantillon.
- **Extrapoler** : un signal au-delà du dernier étalon donne une valeur peu fiable ou « Out of range ». Diluez et redosez.
- **Interpoler sur un plateau** : près de Bottom ou de Top, la courbe est presque horizontale et l'intervalle de X devient immense ; la zone utile d'un dosage sigmoïde est sa partie centrale.
- **Juger la courbe sur R²** : un R² de 0,999 n'empêche pas une erreur systématique à une extrémité. Contrôlez la justesse en entrant aussi le signal de quelques étalons comme inconnus : la concentration recalculée doit être proche de la valeur nominale.
- **Sous-estimer l'incertitude** : l'intervalle affiché ignore la dispersion de la mesure de l'inconnu ; mesurez les inconnus en réplicats et rendez compte de leur variabilité.

## Courbe de lissage (spline, LOWESS)

L'analyse Courbe de lissage (spline, LOWESS) trace une courbe lisse à travers les points, ou près d'eux, **sans modèle** : spline cubique naturelle, spline d'Akima, spline de régression (lissage), LOWESS ou simple ligne brisée. Elle n'estime aucun paramètre et ne fait aucun test : c'est un outil descriptif, qui donne une courbe sur le graphe et une table de sortie de ses coordonnées, réutilisable dans d'autres analyses (aire sous la courbe, dérivée…).

### Quand l'utiliser

- Pour montrer l'allure de données sans disposer d'un modèle mécaniste, ou avant d'en choisir un.
- Pour relier des points précis par une courbe régulière (spline cubique ou d'Akima), par exemple une courbe d'étalonnage sans équation simple, dont on lit ensuite les valeurs dans la table de sortie.
- Pour dégager une tendance dans un grand nombre de points bruités (LOWESS, spline de régression).
- Ne l'utilisez pas pour estimer une grandeur avec sa précision ni pour comparer des conditions : il faut un modèle (Régression non linéaire).

### Hypothèses et vérifications

- Il n'y a ni modèle statistique ni test, donc pas d'hypothèse à vérifier au sens strict ; mais chaque méthode a ses exigences.
- Les splines d'**interpolation** (cubique, Akima) et la ligne brisée passent exactement par chaque point (la moyenne des réplicats) : elles reproduisent le bruit. Elles ne conviennent qu'à des données précises.
- Les méthodes de **lissage** (spline de régression, LOWESS) atténuent le bruit, mais le degré de lissage (nombre de nœuds, fraction de points) est un choix de l'utilisateur, qui change la courbe : choisissez-le avant de regarder le résultat, et indiquez-le.
- LOWESS demande beaucoup de points (plusieurs dizaines) ; avec peu de points, ses itérations robustes peuvent écarter des points légitimes (voir l'exemple).
- La courbe n'est tracée qu'entre la plus petite et la plus grande valeur de X : il n'y a pas d'extrapolation.

### Pas à pas dans Variance

1. Créez une table **XY** (X en colonne X, une courbe par jeu de données). Si un jeu a des réplicats, Variance utilise la moyenne de chaque ligne ; pour les splines d'interpolation et la ligne brisée, les lignes qui ont le même X sont en outre moyennées. Pour suivre l'exemple : exemple XY « Décroissance exponentielle (cinétique) ».
2. Choisissez **Analyse › Courbes et régression › Courbe de lissage (spline, LOWESS)** (ou **Analyser**, puis « Courbe de lissage (spline, LOWESS) » dans la fenêtre « Choisir une analyse »).
3. La fenêtre « Courbe de lissage (spline, LOWESS) - Paramètres » s'ouvre sur l'onglet **Options** :
  - « Méthode » : « Spline cubique (naturelle) » (par défaut), « Spline d’Akima », « Spline de lissage (spline de régression) », « LOWESS » ou « Point à point (segments droits) » ;
  - « Nombre de nœuds (spline de lissage) » (4 par défaut, de 1 à 50) : nombre de nœuds intérieurs de la spline de régression ;
  - « Lissage LOWESS (fraction des points) » (0,33 par défaut, de 0,05 à 1) : fraction des points utilisée pour chaque régression locale ;
  - « Points définissant la courbe » (200 par défaut, de 10 à 5000) : nombre de points régulièrement espacés qui décrivent la courbe ;
  - « Créer une table de la courbe » (cochée) : crée la table de sortie « Curve » ;
  - « Chiffres significatifs » et « Format des valeurs p ».
4. Onglet **Jeux de données** : cochez les jeux à traiter (il faut au moins deux points distincts par jeu ; un jeu qui n'en a pas assez est ignoré).
5. Cliquez sur **OK** : la courbe de chaque jeu est ajoutée au graphe des données.

### Calculs

Pour chaque jeu, les points (xi, yi) sont triés par X croissant (i = 1 … n) : les moyennes des réplicats pour les splines d'interpolation et la ligne brisée, chaque réplicat pour la spline de régression et LOWESS, qui lissent un nuage de points et la courbe est évaluée en N points régulièrement espacés (N = « Points définissant la courbe ») : xk = Xmin + (Xmax − Xmin) · k/(N − 1), k = 0 … N − 1.

**Spline cubique naturelle.** Un polynôme de degré 3 entre deux points consécutifs, raccordés de sorte que la courbe et ses dérivées première et seconde soient continues ; la dérivée seconde est nulle aux deux extrémités (condition « naturelle »). Avec hi = xi+1 − xi, les dérivées secondes Mi aux points résolvent le système tridiagonal

```
h(i−1) · M(i−1) + 2 · (h(i−1) + hi) · Mi + hi · M(i+1) = 6 · [ (y(i+1) − yi)/hi − (yi − y(i−1))/h(i−1) ]
M1 = Mn = 0
entre xi et xi+1 :  S(x) = a·yi + b·y(i+1) + [ (a³ − a)·Mi + (b³ − b)·M(i+1) ] · hi² / 6
                    a = (x(i+1) − x)/hi ,  b = 1 − a
```

**Spline d'Akima** (Akima, 1970). Une cubique de Hermite entre deux points, dont la pente ti en chaque point est une moyenne des pentes des segments voisins, pondérée pour suivre le côté le plus régulier. Avec mi la pente du segment [xi, xi+1] :

```
ti = ( |m(i+1) − mi| · m(i−1) + |m(i−1) − m(i−2)| · mi ) / ( |m(i+1) − mi| + |m(i−1) − m(i−2)| )
```

(moyenne simple de m(i−1) et mi si le dénominateur est nul ; aux extrémités, deux pentes supplémentaires sont extrapolées linéairement). Elle oscille beaucoup moins que la spline cubique entre des points irréguliers. Avec moins de trois points, Variance relie les points par des segments.

**Spline de régression** (« Spline de lissage (spline de régression) »). Une spline cubique ajustée par moindres carrés, avec K nœuds intérieurs placés aux quantiles k/(K + 1) des X (k = 1 … K) :

```
S(x) = b0 + b1·x + b2·x² + b3·x³ + Σk ck · max(x − nœudk, 0)³
```

Le calcul utilise les B-splines qui décrivent la même courbe, sur X ramené entre 0 et 1 : le résultat ne dépend ni de l'origine ni de l'unité des X. Des nœuds confondus comptent pour un seul, et un nœud situé à une extrémité des X ne sert pas. Quand il y a trop peu de valeurs de X distinctes pour déterminer la courbe avec les autres (il faut à chaque B-spline une valeur de X qui lui soit propre, là où elle n'est pas nulle : conditions de Schoenberg-Whitney), les nœuds les plus excentrés sont écartés : le plus grand, puis le plus petit, et ainsi de suite. Avec trois valeurs de X distinctes, la courbe est une parabole ; avec deux, une droite. Un avertissement en haut des résultats donne alors le nombre de nœuds utilisés.

Il faut au moins K + 4 points dans chaque jeu : un jeu qui en a moins est laissé de côté, et un avertissement en haut des résultats le nomme (« … : not enough data: too few points for this number of knots ») ; l'analyse ne s'arrête que si aucun jeu ne peut être traité. Ce n'est pas une spline de lissage pénalisée : le lissage est réglé par le nombre de nœuds (moins de nœuds, courbe plus lisse).

**LOWESS** (Cleveland, 1979). En chaque point xi, une régression linéaire pondérée est ajustée sur les r points les plus proches, r = ⌈f · n⌉ (entre 2 et n, f = fraction choisie), avec les poids tricubes wj = (1 − (dj/h)³)³ pour dj < h (0 au-delà), dj = |xj − xi|, h = distance au r-ième voisin ; la valeur lissée est la droite locale évaluée en xi. Puis trois itérations robustes : avec ej les résidus et s leur médiane en valeur absolue, chaque point reçoit le poids bicarré (1 − (ej/(6s))²)² (0 si |ej| ≥ 6s), qui multiplie les poids tricubes. Entre les points, la courbe relie les valeurs lissées par des segments.

**Ligne brisée** (« Point à point (segments droits) »). Interpolation linéaire entre points consécutifs.

### Lire les résultats

- Onglet « Summary » : une ligne par jeu de données, avec les colonnes « Method » (le nom de la méthode, comme dans la liste « Méthode ») et « Points » (nombre de points utilisés : les moyennes des réplicats pour les splines d'interpolation et la ligne brisée, tous les réplicats pour la spline de régression et LOWESS). Pour la spline de régression, la colonne « Knots » donne le nombre de nœuds utilisés.
- Table de sortie « Curve » (option « Créer une table de la courbe ») : la colonne X couvre l'étendue des X de tous les jeux (« Points définissant la courbe » valeurs régulièrement espacées), et chaque jeu a une colonne de valeurs de sa courbe, vide hors de son étendue de X. Elle peut être tracée, analysée (par exemple **Aire sous la courbe**) ou consultée pour lire Y en un X donné.
- Sur le graphe, chaque jeu reçoit sa courbe, nommée d'après le jeu et le code de la méthode (« Concentration cubic », par exemple).
- Il n'y a ni paramètre, ni erreur type, ni R².

### Exemple travaillé

Données : exemple XY « Décroissance exponentielle (cinétique) » (concentration mesurée en double toutes les heures, de 0 à 11 h). Variance travaille sur les 12 moyennes : 100,75 ; 72,74 ; 56,135 ; 41,56 ; 31,045 ; 26,15 ; 21,65 ; 17,175 ; 16,035 ; 15,295 ; 12,46 ; 13,32.

**Splines d'interpolation.** Avec « Points définissant la courbe » = 23 (un point toutes les demi-heures), la table « Curve » donne en X = 0,5 : 85,63 pour la spline cubique, 84,82 pour la spline d'Akima et 86,745 pour la ligne brisée ((100,75 + 72,74)/2). Les trois courbes passent par les 12 moyennes. Pour la spline cubique, le système tridiagonal donne M1 = 0 et M2 = 17,761 (dérivée seconde en X = 1), d'où, avec a = b = 0,5 et h = 1 :

```
S(0,5) = 0,5 × 100,75 + 0,5 × 72,74 + [ (0,125 − 0,5) × 0 + (0,125 − 0,5) × 17,761 ] × 1/6
       = 86,745 − 1,110 = 85,635
```

Les dérivées secondes suivantes changent plusieurs fois de signe (−2,61 ; 4,88 ; 7,47 ; −1,03…) : la spline suit le bruit des mesures et ondule légèrement.

**Spline de régression.** Les 24 réplicats sont utilisés (« Points » = 24). Avec 4 nœuds, placés aux quantiles 0,2 ; 0,4 ; 0,6 et 0,8 des 24 X (2 ; 4 ; 7 ; 9 h ; par exemple (24 + 1) × 0,2 = 5 : la cinquième valeur des X triés, 0, 0, 1, 1, 2…, vaut 2), la courbe ne passe plus exactement par les points : 100,71 en X = 0 (moyenne mesurée 100,75), 73,06 en X = 1 (72,74), 55,31 en X = 2 (56,135).

**LOWESS.** Les 24 réplicats sont utilisés : avec la fraction par défaut (0,33), chaque régression locale porte sur r = ⌈0,33 × 24⌉ = 8 points. La courbe vaut 100,06 en X = 0 (moyenne mesurée 100,75) et 77,28 en X = 1 (72,74) : la droite locale lisse la forte courbure du début de la décroissance. Avec la fraction 0,6 (r = 15), la courbe commence à 82,43 au lieu de 100,75. Sur une décroissance aussi courbée, LOWESS déforme donc la courbe ; une spline, ou mieux le modèle « Décroissance exponentielle, une phase » de la régression non linéaire (demi-vie 1,93 h, IC à 95 % 1,83 à 2,04 h), conviennent bien mieux.

### Rédiger les résultats

« Les cinétiques sont représentées par une spline cubique naturelle passant par les moyennes (Variance), à titre purement descriptif. » Pour un lissage, précisez la méthode et son réglage : « tendance estimée par LOWESS (fraction de lissage 0,5, régression locale linéaire, trois itérations robustes) ».

### Pièges fréquents

- **Prendre une spline pour un modèle** : elle ne donne ni paramètre, ni intervalle de confiance, ni test ; on ne peut pas comparer deux conditions avec elle.
- **Les oscillations de la spline cubique** entre des points irréguliers ou bruités : préférez la spline d'Akima, la ligne brisée ou une méthode de lissage.
- **LOWESS sur peu de points** : voir l'exemple. Gardez LOWESS pour des nuages de dizaines ou de centaines de points.
- **Régler le lissage jusqu'à obtenir la courbe espérée** : le choix doit être fait a priori et rapporté.
- **Oublier que les réplicats sont moyennés** : la courbe ne montre pas la dispersion ; tracez les points (moyenne et SD) avec la courbe.
- **Lire la table « Curve » de plusieurs jeux d'étendues différentes** : la grille X est celle du premier jeu ; les autres jeux n'y sont décrits que dans cette étendue (le graphe, lui, trace chaque courbe sur toute sa propre étendue).

## Courbe d’une fonction

L'analyse Courbe d’une fonction trace le graphe d'une équation (de la bibliothèque ou écrite par vous) pour des valeurs de paramètres que vous fixez, sur l'étendue de X de votre choix, sans aucune donnée. Elle peut tracer une famille de courbes (un paramètre prend successivement plusieurs valeurs) et, en plus de la fonction, sa dérivée première, sa dérivée seconde ou son intégrale. Elle crée une table de sortie « Function » et son graphe en lignes.

### Quand l'utiliser

- Pour voir l'allure d'un modèle avant de l'ajuster : à quoi ressemble une courbe dose-réponse de pente de Hill 0,5, 1 ou 2 ? Comment la constante K modifie-t-elle une décroissance ?
- Pour l'enseignement, ou pour superposer une courbe théorique à des données (en ajoutant la table « Function » au graphe des données).
- Pour obtenir numériquement la dérivée (une vitesse) ou l'intégrale (une quantité cumulée, une aire) d'une fonction.
- Ne l'utilisez pas pour ajuster un modèle (Régression non linéaire), ni pour produire des données bruitées réalistes (**Données XY aléatoires**).

### Hypothèses et vérifications

Il n'y a pas d'hypothèse statistique : le calcul est déterministe. Vérifiez seulement que :

- tous les paramètres ont la valeur voulue (onglet « Fonction » des résultats) : un paramètre oublié prend une valeur par défaut arbitraire ;
- l'équation est définie sur toute l'étendue de X (log(X) et ln(X) exigent X > 0, une division par zéro est indéfinie) : les valeurs non définies laissent des cellules vides et des trous dans la courbe ;
- la grille est assez fine pour la dérivée ou l'intégrale (voir Calculs).

### Pas à pas dans Variance

1. Ouvrez n'importe quelle table de données (ses valeurs ne sont pas utilisées), puis choisissez **Analyse › Courbes et régression › Courbe d’une fonction** (ou **Analyser**, puis « Courbe d’une fonction » dans la fenêtre « Choisir une analyse »).
2. La fenêtre « Courbe d’une fonction - Paramètres » comporte les onglets suivants.
  - **Fonction** : « Équation » (le sélecteur de la bibliothèque décrit plus haut ; « Pic gaussien » par défaut) ; « Équation personnalisée » (une équation écrite dans le langage des équations de l'utilisateur, qui remplace celle de la bibliothèque) ; « Valeurs des paramètres » : une valeur par ligne, par exemple `Mean = 0` (la valeur peut être une expression constante).
  - **Étendue** : « X de départ » (−5 par défaut), « X de fin » (5 par défaut) et « Nombre de segments » (200 par défaut, de 2 à 10000) : la courbe est calculée en « Nombre de segments » + 1 points régulièrement espacés.
  - **Famille** : « Tracer une famille de courbes : paramètre à faire varier » (nom du paramètre, vide par défaut) et « Valeurs (séparées par des virgules) » (valeurs séparées par des virgules ou des points-virgules) ; si les deux champs sont remplis, une courbe est tracée pour chaque valeur.
  - **Options** : « Tracer aussi » : « Fonction seulement » (par défaut), « Dérivée première », « Dérivée seconde » ou « Intégrale » ; « Chiffres significatifs » et « Format des valeurs p ».
3. Cliquez sur **OK** : la feuille de résultats et un graphe en lignes de la table « Function » sont créés.

### Calculs

```
grille :     xk = a + (b − a) · k / N        k = 0 … N
             a = Starting X, b = Ending X, N = Number of segments
fonction :   yk = f(xk ; paramètres)
dérivée :    y'k = (y(k+1) − y(k−1)) / (x(k+1) − x(k−1))     (différence centrée)
             y'0 = (y1 − y0)/(x1 − x0)   et   y'N = (yN − y(N−1))/(xN − x(N−1))
dérivée seconde : la même formule appliquée à la dérivée première
intégrale :  I0 = 0,   Ik = I(k−1) + (xk − x(k−1)) · (yk + y(k−1)) / 2     (trapèzes)
```

L'intégrale est donc cumulée depuis « X de départ » (elle y vaut 0) : la dernière valeur est l'aire algébrique sous la courbe entre a et b. Les différences centrées et la méthode des trapèzes ont une erreur proportionnelle au carré du pas (b − a)/N : doubler le nombre de segments divise l'erreur par quatre environ.

**Valeurs des paramètres.** Un paramètre cité dans « Valeurs des paramètres » prend cette valeur. Sinon, pour une équation de la bibliothèque, il reçoit la valeur de sa règle de valeur initiale, calculée comme si les données allaient de X = −5 à 5 et de Y = 0 à 1 (plus petit X −5, plus grand X 5, étendue de X 10, plus petit Y 0, plus grand Y 1, X à mi-hauteur 0, pente 0,1), quelle que soit l'étendue choisie dans l'onglet Étendue ; pour une équation de l'utilisateur, il vaut 1. Avec une famille de courbes, le paramètre choisi prend successivement chaque valeur de la liste, les autres gardant la leur.

### Lire les résultats

- Onglet « Fonction » (colonne « Value ») : la ligne « Equation » (le texte de l'équation), puis une ligne par paramètre avec la valeur utilisée. Avec une famille de courbes, la ligne du paramètre qui varie montre « family: » suivi de la liste des valeurs.
- Table de sortie « Function » : la colonne X, puis une colonne par courbe, nommée d'après l'équation (son nom dans la bibliothèque, ou « Custom equation »), ou « SD = 0.5 » pour une famille ; la dérivée ou l'intégrale suit chaque courbe dans une colonne suffixée « (d1) », « (d2) » ou « (integral) ».
- Graphe : les colonnes de la table, en lignes. Pour superposer une courbe théorique à des données, ajoutez la table « Function » au graphe des données (**Format › Jeux de données tracés…**, le graphe étant affiché).

### Exemple travaillé

**La gaussienne par défaut.** Sans rien changer, Variance trace « Pic gaussien » avec Amplitude = 1 (plus grand Y), Mean = 0 (X à mi-hauteur) et SD = 10/6 = 1,667 (étendue de X / 6), de −5 à 5 en 200 segments (201 points). En X = −5 : Y = exp(−0,5 × (5/1,6667)²) = exp(−4,5) = 0,011109, la première valeur de la table.

**Une famille de gaussiennes et leur dérivée.** « Valeurs des paramètres » : `Amplitude = 1`, `Mean = 0`, `SD = 1` ; « Tracer une famille de courbes : paramètre à faire varier » : `SD` ; « Valeurs (séparées par des virgules) » : `0.5, 1, 2` ; « X de départ » −2, « X de fin » 2, « Nombre de segments » 10 ; « Tracer aussi » : « Dérivée première ». La table « Function » a six colonnes : « SD = 0.5 », « SD = 0.5 (d1) », « SD = 1 », « SD = 1 (d1) », « SD = 2 », « SD = 2 (d1) ». Pour SD = 1, en X = −0,4 (pas de 0,4) :

```
Y        = exp(−0,5 × 0,4²) = exp(−0,08) = 0,923116
dérivée  = (Y(0) − Y(−0,8)) / 0,8 = (1 − 0,726149) / 0,8 = 0,342314
exacte   = −X/SD² × Y = 0,4 × 0,923116 = 0,369246        (erreur de 7 %)
```

Avec 200 segments (pas de 0,02), la différence centrée en X = −0,4 vaut (Y(−0,38) − Y(−0,42))/0,04 = 0,369177, à 0,02 % de la valeur exacte.

**Une intégrale.** « Équation personnalisée » : `Y = A*X^2 + B` ; « Valeurs des paramètres » : `A = 3` (B, non cité, vaut 1) ; X de 0 à 2 en 4 segments ; « Tracer aussi » : « Intégrale ». La colonne « Custom equation (integral) » vaut 0 ; 0,6875 ; 2,125 ; 5,0625 ; 10,25. L'intégrale exacte de 3X² + 1 entre 0 et 2 vaut 2³ + 2 = 10 : la méthode des trapèzes surestime de 0,25 l'aire de cette fonction convexe (erreur (b − a) · h² · f''/12 = 2 × 0,5² × 6/12 = 0,25). Avec 200 segments, l'erreur tombe à 0,0001.

### Rédiger les résultats

« Les courbes théoriques (gaussiennes d'amplitude 1 et d'écart-type 0,5, 1 et 2) ont été tracées avec Variance (Function Curve). » Pour une dérivée ou une intégrale numérique, indiquez la méthode et le pas : « dérivée calculée par différences centrées, pas de 0,02 ».

### Pièges fréquents

- **Des paramètres non renseignés** : leur valeur par défaut est arbitraire (règle de la bibliothèque évaluée sur X de −5 à 5, ou 1) et ne s'adapte pas à l'étendue choisie. Renseignez tous les paramètres et vérifiez l'onglet « Fonction ».
- **Un nom de paramètre mal orthographié dans « Tracer une famille de courbes : paramètre à faire varier »** : Variance affiche un message qui liste les paramètres de l'équation. Une liste dont aucune valeur n'est numérique donne en revanche une seule courbe, sans message.
- **Une grille trop grossière** pour la dérivée, surtout la dérivée seconde, ou pour l'intégrale : augmentez « Nombre de segments ».
- **Confondre l'intégrale cumulée et une primitive** : la colonne « (integral) » vaut 0 en « X de départ » ; pour l'aire entre deux autres bornes, faites la différence des valeurs cumulées.
- **Un domaine de définition oublié** : log(X) avec un « X de départ » négatif laisse des cellules vides.

## Références

Ouvrages :

- Motulsky H, Christopoulos A. *Fitting Models to Biological Data Using Linear and Nonlinear Regression: A Practical Guide to Curve Fitting*. Oxford University Press, 2004.
- Bates DM, Watts DG. *Nonlinear Regression Analysis and Its Applications*. Wiley, 1988.
- Seber GAF, Wild CJ. *Nonlinear Regression*. Wiley, 1989.
- Ratkowsky DA. *Handbook of Nonlinear Regression Models*. Marcel Dekker, 1990.
- Draper NR, Smith H. *Applied Regression Analysis*, 3e éd. Wiley, 1998.
- Burnham KP, Anderson DR. *Model Selection and Multimodel Inference: A Practical Information-Theoretic Approach*, 2e éd. Springer, 2002.
- Motulsky H. *Intuitive Biostatistics*, 4e éd. Oxford University Press, 2018.
- Press WH, Teukolsky SA, Vetterling WT, Flannery BP. *Numerical Recipes: The Art of Scientific Computing*, 3e éd. Cambridge University Press, 2007.
- Brent RP. *Algorithms for Minimization without Derivatives*. Prentice-Hall, 1973.
- de Boor C. *A Practical Guide to Splines*. Springer, 1978.

Articles :

- Levenberg K. A method for the solution of certain non-linear problems in least squares. *Quarterly of Applied Mathematics* 1944;2:164-168.
- Marquardt DW. An algorithm for least-squares estimation of nonlinear parameters. *Journal of the Society for Industrial and Applied Mathematics* 1963;11:431-441.
- Motulsky HJ, Ransnas LA. Fitting curves to data using nonlinear regression: a practical and nonmathematical review. *FASEB Journal* 1987;1:365-374.
- Motulsky HJ, Brown RE. Detecting outliers when fitting data with nonlinear regression – a new method based on robust nonlinear regression and the false discovery rate. *BMC Bioinformatics* 2006;7:123.
- Benjamini Y, Hochberg Y. Controlling the false discovery rate: a practical and powerful approach to multiple testing. *Journal of the Royal Statistical Society B* 1995;57:289-300.
- Holland PW, Welsch RE. Robust regression using iteratively reweighted least-squares. *Communications in Statistics – Theory and Methods* 1977;6:813-827.
- Hougaard P. The appropriateness of the asymptotic distribution in a nonlinear regression model in relation to curvature. *Journal of the Royal Statistical Society B* 1985;47:103-114.
- Akaike H. A new look at the statistical model identification. *IEEE Transactions on Automatic Control* 1974;19:716-723.
- Hurvich CM, Tsai CL. Regression and time series model selection in small samples. *Biometrika* 1989;76:297-307.
- Wald A, Wolfowitz J. On a test whether two samples are from the same population. *Annals of Mathematical Statistics* 1940;11:147-162.
- D'Agostino RB, Belanger A, D'Agostino RB Jr. A suggestion for using powerful and informative tests of normality. *The American Statistician* 1990;44:316-321.
- Breusch TS, Pagan AR. A simple test for heteroscedasticity and random coefficient variation. *Econometrica* 1979;47:1287-1294.
- Koenker R. A note on studentizing a test for heteroscedasticity. *Journal of Econometrics* 1981;17:107-112.
- Cheng Y, Prusoff WH. Relationship between the inhibition constant (K1) and the concentration of inhibitor which causes 50 per cent inhibition (I50) of an enzymatic reaction. *Biochemical Pharmacology* 1973;22:3099-3108.
- Arunlakshana O, Schild HO. Some quantitative uses of drug antagonists. *British Journal of Pharmacology and Chemotherapy* 1959;14:48-58.
- Akima H. A new method of interpolation and smooth curve fitting based on local procedures. *Journal of the ACM* 1970;17:589-602.
- Cleveland WS. Robust locally weighted regression and smoothing scatterplots. *Journal of the American Statistical Association* 1979;74:829-836.
