# Les graphes

Ce chapitre explique comment créer un graphe à partir d'une table, choisir son type parmi les familles proposées par Variance, changer ce type, retoucher le graphe à la souris, puis régler chaque détail avec les fenêtres **Formater le graphe** et **Formater les axes**. Il couvre aussi les légendes, les palettes de couleurs, l'harmonisation de plusieurs graphes sur un graphe modèle, les textes, les formes, les tables incorporées, les constantes liées et les images. Il se termine par ce à quoi sert chaque type de graphe et par les bonnes pratiques de présentation des données scientifiques.

## Un graphe est une feuille liée à une table

Dans Variance, un graphe est une feuille du projet, rangée dans la section **Graphes** du navigateur (raccourci Alt+4 pour y aller). Il ne contient pas de données : il lit une table (ou une table de sortie d'une analyse) et se redessine chaque fois que cette table change. Si vous corrigez une valeur, ajoutez une ligne ou modifiez un titre de colonne, le graphe suit.

Ce que le graphe mémorise lui-même, c'est la manière de présenter les données : son type, les jeux de données tracés et leur format (couleur, symbole, barres d'erreur…), les axes, la légende, les titres, les objets dessinés dessus, la palette de couleurs. Vous pouvez donc créer plusieurs graphes de la même table, de types différents, et les modifier indépendamment.

Les commandes de graphe se trouvent à plusieurs endroits, qui font exactement la même chose :

| Où | Quoi |
|---|---|
| menus **Feuille** et **Objets** | **Nouveau graphe…** ; **Barres de significativité…**, **Lettres de groupes…**, **Tableau des sujets à risque**, **Insérer**, **Table incorporée…**, **Valeur de notes ou résultats…**, **Image…** |
| menu **Format** (feuille de graphe active) | **Type de graphe…**, **Type de graphe**, **Jeux de données tracés…**, **Harmoniser sur un graphe modèle…**, **Modifier les palettes…**, **Palette**, **Couleur de fond…**, **Couleur de la zone de tracé…**, **Cadre et croisement…**, **Axe X…**, **Axe Y…**, **Second axe Y…**, **Titres des axes…**, **Style des jeux de données…**, ordre et inversions, **Taille du graphe** |
| ruban, groupe **Format** | changer le type du graphe, **Formater le graphe**, palette de couleurs, harmonisation sur un graphe modèle |
| ruban, groupes **Annoter** et **Police** | objets, texte, équations, constantes, tables incorporées, images, comparaisons |
| clic droit sur le graphe | menus contextuels (voir plus loin) |
| double-clic sur un élément | la fenêtre de format de cet élément |
| **Inspecteur** (panneau de droite) | les principaux réglages du graphe actif, modifiables sans ouvrir de fenêtre |

Les menus et le ruban ont été présentés au chapitre « L'interface » ; ce chapitre s'attache à ce que font les commandes.

## Créer un graphe

### Le graphe automatique

Quand vous créez une table par la fenêtre Démarrer (**Fichier › Nouvelle table…** ou **Feuille › Nouvelle table…**), la case **Tracer aussi son graphe** est cochée par défaut : Variance crée en même temps la table et un graphe de son type par défaut (voir « Définir le type par défaut » plus loin). **Feuille › Nouvelle table sans graphe…** crée la table seule.

Le graphe est un point de départ : il est modifiable à volonté, et vous pouvez en créer d'autres.

### Créer un nouveau graphe d'une table existante

1. Activez la table (ou la feuille de résultats) dont vous voulez faire un graphe. Si vous êtes déjà sur un graphe, Variance prend la table de ce graphe.
2. Choisissez **Feuille › Nouveau graphe…**, ou, dans le ruban, le bouton du groupe **Feuilles** puis **Nouveau graphe de ces données**.
3. Dans la fenêtre **Nouveau graphe**, réglez la section **Jeux de données affichés**, puis la section **Type de graphe** (détaillées ci-dessous).
4. Cliquez sur **OK**. Le graphe apparaît dans la section **Graphes** du navigateur et devient la feuille active.

Si le projet ne contient aucune table, Variance répond « Créez d’abord une table de données ». Si la feuille active est une feuille de résultats, le graphe porte sur la première table de sortie de l'analyse (voir plus bas la remarque sur les résultats). Toute la création est une seule opération d'annulation, nommée « Nouveau graphe » : un Ctrl+Z supprime tous les graphes créés d'un coup.

### La section « Jeux de données affichés »

Cette section n'existe que pour un nouveau graphe ; la fenêtre **Type de graphe** ne la montre pas.

- **Table** : la liste déroulante des tables de données du projet. Choisir une autre table recharge la fenêtre avec le type de graphe par défaut de cette table.
- **Seulement les jeux sélectionnés** : décochée, tous les jeux de données (toutes les colonnes Y) sont tracés. Cochée, une case par jeu de données apparaît et vous ne gardez que ceux que vous voulez. Si vous décochez tout, Variance refuse : « Choisissez au moins un jeu de données à tracer ».
- **Inclure les courbes ajustées** : coche par défaut. Si des analyses de ces données ont produit des courbes (ajustement non linéaire, spline ou LOWESS, droite de régression, bornes de Bland-Altman…), elles sont ajoutées au graphe, avec leur bande de confiance quand l'analyse en a calculé une. Décochez pour obtenir les données seules.
- **Un graphe par jeu de données** : au lieu d'un graphe avec tous les jeux, un graphe par jeu de données. Utile pour faire une planche de graphes identiques, à harmoniser ensuite avec **Harmoniser sur un graphe modèle…**.
- **Titre de l’axe Y** : le titre de l'axe Y, vide par défaut (« automatique »). Vous pouvez aussi le saisir plus tard dans **Formater les axes**.

> **Conseil** : pour tracer une table de résultats (une courbe ROC, un tableau de Bland-Altman, une table de sortie d'une analyse), activez la feuille de résultats, puis **Feuille › Nouveau graphe…** : le graphe lit la table de sortie. Dans la liste **Table**, seules les tables de données sont proposées ; si vous ouvrez la fenêtre depuis des résultats, ne changez pas de table, sous peine de revenir à une table de données.

### La section « Type de graphe »

C'est ici que l'on choisit le type du graphe, en trois gestes : la famille, l'onglet, la vignette.

**Graphes pour** est une liste déroulante des huit types de tables : XY, Un facteur, Deux facteurs, Contingence, Survie, Proportions, Variables multiples et Imbriqué. Elle s'ouvre sur la famille propre à la table, car c'est elle qui lit les données le plus naturellement. Vous pouvez en choisir une autre : toute table peut être tracée par toute famille, Variance réinterprétant alors ses lignes et ses colonnes (les lignes servent d'X pour une table qui n'a pas d'X, les colonnes deviennent des groupes, les valeurs deviennent des parts d'un tout). Quand la famille choisie n'est pas celle de la table, la mention « (données d’une table …) » le rappelle. Changer de famille sélectionne le premier type de la nouvelle famille.

Sous la liste, des **onglets** regroupent les types de la famille. Les familles XY et Survie n'ont qu'un onglet ; les autres en ont plusieurs. Le tableau suivant donne, pour chaque famille, ses onglets et ses types (le premier de la liste est le type par défaut de la famille).

| Famille | Onglet | Types |
|---|---|---|
| XY | XY | **Points reliés par une ligne**, **Points seuls**, **Réplicats individuels**, **Mesures répétées, chaque réplicat relié**, **Réplicats individuels, moyennes ou médianes reliées**, **Ligne seule**, **Bâtons**, **Barres XY**, **Aire remplie**, **Escalier** |
| Un facteur (et Imbriqué) | Chaque valeur | **SuperPlot** *(défaut Imbriqué)*, **Nuage de points**, **Barres + points**, **Avant-après**, **Graphe d’estimation** |
| | Centre et dispersion | **Diagramme en barres**, **Moyenne avec erreur, reliée** |
| | Distributions | **Boîte à moustaches**, **Diagramme en violon**, **Boîte et violon**, **Graphe raincloud**, **Barres d’étendue (min-max)**, **Haut-bas** |
| Deux facteurs | Résumés | **Barres groupées**, **Barres empilées**, **Barres par blocs séparés**, **Points reliés par des lignes**, **Aire** |
| | Chaque valeur | **Points groupés**, **Points et barres groupés**, **Points superposés**, **Points par blocs séparés**, **Mesures répétées, chaque réplicat relié** |
| | Distributions | **Haut-bas groupés**, **Boîtes à moustaches groupées**, **Violons groupés** |
| | Carte de chaleur | **Carte de chaleur** |
| | Forest plot | **Forest plot** |
| Contingence | Résumés | **Barres groupées**, **Barres empilées**, **Barres par blocs séparés** |
| | Carte de chaleur | **Carte de chaleur** |
| Survie | Survie | **Courbe de survie (escalier)**, **Survie en points**, **Survie en escalier avec barres d’erreur** |
| Proportions | Proportions | **Diagramme circulaire**, **Anneau**, **Barre empilée**, **Matrice de points (10×10)** |
| Variables multiples | Graphe à bulles | **Graphe à bulles** |
| | Carte de chaleur | **Carte de chaleur des variables** |
| | Dendrogramme | **Dendrogramme** |

Cliquer sur un onglet affiche ses vignettes ; si le type déjà choisi n'est pas dans cet onglet, le premier type de l'onglet est choisi. Chaque **vignette** est une petite image du type de graphe ; un clic la sélectionne, un double-clic la sélectionne et valide la fenêtre (comme **OK**). La rangée de vignettes défile horizontalement quand l'onglet en contient beaucoup.

Sous les vignettes, deux colonnes :

- à gauche, le nom du type choisi et ses options : le choix « **Tracer** : moyenne ou médiane **avec** barres d'erreur » (voir « Moyenne ou médiane, et barres d'erreur ») pour les types qui y ont droit, le choix **Alignés** ou **Décalés** pour les graphes de réplicats individuels (voir « Réplicats alignés ou décalés »), et la case **Définir par défaut pour les tables …** ;
- à droite, **Aperçu** : un aperçu du graphe de vos données, avec le type choisi. Les flèches ◀ et ▶ passent au type précédent ou suivant, d'onglet en onglet, et l'onglet suit.

Validez par **OK** ou annulez par **Annuler** (ou par la case de fermeture de la fenêtre).

### Définir le type par défaut

Cochez **Définir par défaut pour les tables Un facteur** (le nom du type de table s'adapte) avant de valider : le type choisi devient celui que Variance propose à l'ouverture de cette fenêtre, et celui du graphe automatique, pour toutes les futures tables de ce type. La préférence est enregistrée avec les préférences de l'application, pas dans le projet. Elle s'applique aussi quand vous changez le type d'un graphe existant : la case fonctionne dans **Nouveau graphe** comme dans **Type de graphe**.

> **Conseil** : si vous préférez toujours montrer chaque point, choisissez **Nuage de points** par défaut pour les tables Un facteur (c'est déjà le cas) et **Points groupés** pour les tables Deux facteurs. Pour une revue ou un article exigeant, c'est le meilleur point de départ (voir « Bonnes pratiques »).

## Les types de graphes et ce qu'ils montrent

Cette section décrit chaque type, dans l'ordre des familles. Les chiffres de précision sont ceux du code : quand un type dépend de la moyenne, de la médiane ou d'une barre d'erreur, c'est le réglage **Tracer** décrit à la section suivante.

### Famille XY

Les types XY tracent y en fonction de x, pour une table XY (X numérique, dates ou temps écoulé). Chaque jeu de données est une série.

- **Points reliés par une ligne** : un symbole par point, reliés par une ligne droite, avec barres d'erreur quand il y a des réplicats. Type par défaut des tables XY : à utiliser pour une série de mesures dans le temps ou selon une dose.
- **Points seuls** : les symboles seuls, sans ligne. C'est le type de choix quand une courbe ajustée est superposée aux données (la courbe de l'ajustement fait office de ligne), pour un nuage de points avant une régression, ou quand la ligne suggérerait à tort une continuité entre des mesures indépendantes.
- **Réplicats individuels** : chaque réplicat est tracé comme un symbole, sans résumé (pas de moyenne, pas de barres d'erreur). C'est la présentation la plus honnête quand les réplicats sont peu nombreux.
- **Mesures répétées, chaque réplicat relié** : chaque réplicat (sous-colonne) est un sujet ou une unité suivie dans le temps : ses points sont reliés entre eux d'une ligne. Pour des mesures répétées sur les mêmes animaux ou les mêmes échantillons.
- **Réplicats individuels, moyennes ou médianes reliées** : tous les réplicats en symboles, plus une ligne qui relie la moyenne (ou la médiane, selon **Tracer**) de chaque X.
- **Ligne seule** : la ligne seule, sans symboles.
- **Bâtons** : un trait vertical depuis la base du graphe jusqu'à chaque point. Utile pour un spectre, un histogramme fin ou des événements. L'épaisseur des pointes se règle dans **Formater le graphe**, section **Bâtons** (**Épaisseur**).
- **Barres XY** : des barres à chaque valeur de X (une barre épaisse par point). Convient aux séries où l'X est une quantité mesurée, pas une catégorie.
- **Aire remplie** : la région entre la ligne et l'axe (ou la base) est colorée. Adapté à une quantité cumulée ou à un signal dont l'aire compte.
- **Escalier** : une ligne en escalier (la valeur reste constante jusqu'au point suivant) : un état qui change à des dates précises, une fonction de répartition empirique.

> **Conseil** : en changeant le type vers **Ligne seule**, **Aire remplie**, **Bâtons** ou **Escalier**, les symboles sont masqués ; vers les autres, ils sont affichés. Si vous aviez personnalisé l'affichage des symboles ou des lignes d'un jeu de données, le changement de type les remet à l'état par défaut du nouveau type (voir « Changer le type d'un graphe »).

### Famille Un facteur

Les types Un facteur tracent chaque colonne comme un groupe, avec une position catégorielle sur l'axe X (le titre de chaque colonne). Ils servent à comparer des groupes.

Onglet **Chaque valeur** :

- **SuperPlot** *(défaut des tables Imbriqué)* : mesures techniques individuelles colorées et formées par réplicat biologique (sous-colonne) derrière les grandes moyennes de chaque réplicat biologique et la moyenne globale ± erreur calculée sur les réplicats biologiques (Lord et al., 2020), avec une légende des réplicats.
- **Nuage de points** : un point par valeur, avec un trait horizontal marquant la moyenne (ou la médiane) et, selon le réglage, des barres d'erreur. C'est le type par défaut des tables Un facteur et celui que l'on recommande : il montre le nombre d'observations, leur dispersion et les valeurs atypiques. Quand plusieurs valeurs tombent au même niveau, Variance les écarte horizontalement (voir **Aspect du nuage** dans **Paramètres du graphe**).
- **Barres + points** : les mêmes points, posés sur une barre dont la hauteur est la moyenne (ou la médiane). Pratique pour les lecteurs habitués aux histogrammes à barres, tout en gardant les données visibles.
- **Avant-après** : chaque ligne de la table est un sujet ; ses valeurs dans les différentes colonnes sont reliées par un trait. Pour des données appariées ou des mesures répétées (avant et après un traitement) : on voit la trajectoire de chaque sujet, pas seulement la moyenne.
- **Graphe d’estimation** : à la manière des graphes d'estimation de Gardner-Altman, il montre deux groupes côte à côte avec leurs points, puis, sur un axe flottant à droite, la différence entre les deux moyennes avec son intervalle de confiance à 95 %. Il ne traite que les deux premiers groupes. L'intervalle est celui d'un test t de Student à variances égales (variance combinée, n₁ + n₂ − 2 degrés de liberté, calculé sur les valeurs brutes). Il montre donc la taille de l'effet, pas seulement sa présence.

Onglet **Centre et dispersion** :

- **Diagramme en barres** : une barre par groupe dont la hauteur est la moyenne, la médiane ou la moyenne géométrique, avec barres d'erreur. Valable pour un résumé quand les données individuelles sont trop nombreuses pour être tracées.
- **Moyenne avec erreur, reliée** : un symbole par groupe (la moyenne ou la médiane) avec barres d'erreur, les symboles étant reliés par une ligne. Pour des groupes ordonnés (jours, doses) tracés sur un axe catégoriel.

Onglet **Distributions** :

- **Boîte à moustaches** : la boîte va du 1ᵉʳ au 3ᵉ quartile, avec un trait à la médiane, et les moustaches suivent le réglage **Moustaches** (Tukey, min-max ou percentiles). Avec la définition de Tukey, les valeurs au-delà des moustaches sont dessinées individuellement. Il résume la forme de la distribution sans hypothèse sur sa loi.
- **Diagramme en violon** : la densité des valeurs, estimée par noyau gaussien (largeur de bande de Silverman), dessinée symétriquement. Elle révèle une distribution bimodale ou très asymétrique que ni la moyenne ni la boîte ne montrent.
- **Boîte et violon** : le violon avec, à l'intérieur, une boîte étroite et ses moustaches.
- **Graphe raincloud** : un demi-violon de densité d'un côté, une boîte fine au centre et les valeurs individuelles dispersées de l'autre côté.
- **Barres d’étendue (min-max)** : une barre flottante du minimum au maximum de chaque groupe, avec un trait à la moyenne ou à la médiane. Pour montrer l'étendue complète.
- **Haut-bas** : un trait du minimum au maximum et un repère au centre.

### Famille Deux facteurs

Les types Deux facteurs lisent une table à deux facteurs : les lignes (premier facteur) sont les positions sur l'axe X, les jeux de données (second facteur) les barres ou courbes de chaque position.

Onglet **Résumés** :

- **Barres groupées** : pour chaque ligne, les barres des jeux de données côte à côte. Type par défaut, et celui des tables de contingence ; on compare les jeux au sein de chaque ligne.
- **Barres empilées** : les valeurs des jeux de données empilées dans une même barre par ligne. À réserver à des parts qui s'additionnent (effectifs, durées) ; les valeurs empilées sont difficiles à comparer en dehors de la base.
- **Barres par blocs séparés** : un bloc de barres distinct par jeu de données, ses lignes côte à côte. On compare alors les lignes au sein d'un jeu.
- **Points reliés par des lignes** : les lignes de la table sont placées sur l'axe X ; chaque jeu de données forme une courbe de symboles reliés. Pour des mesures suivies dans le temps avec deux facteurs.
- **Aire** : comme le précédent, avec la surface sous chaque courbe colorée.

Onglet **Chaque valeur** :

- **Points groupés** : les points individuels de chaque cellule, jeu par jeu, côte à côte.
- **Points et barres groupés** : les points posés sur des barres.
- **Points superposés** : les points de tous les jeux de données au même endroit de chaque ligne, superposés.
- **Points par blocs séparés** : un bloc de points par jeu de données.
- **Mesures répétées, chaque réplicat relié** : chaque réplicat (sous-colonne) relié à travers les lignes, pour suivre un sujet sur plusieurs conditions.

Onglet **Distributions** : **Haut-bas groupés**, **Boîtes à moustaches groupées** et **Violons groupés**, qui reprennent, cellule par cellule, les types Un facteur correspondants.

Onglet **Carte de chaleur** : **Carte de chaleur**, la table dessinée comme une grille de couleurs (voir plus bas).

Onglet **Forest plot** : **Forest plot**, un estimateur et son intervalle de confiance par ligne, avec une ligne de référence. Les trois premiers jeux de données de la table sont lus comme l'estimation, la borne inférieure et la borne supérieure ; la ligne de référence est en 0 sur un axe linéaire et en 1 sur un axe logarithmique (rapports de cotes, de risque ou de hasard). Les lignes sans estimation sont ignorées ; les graphes de forêt sont horizontaux.

### Famille Contingence

Une table de contingence est tracée par **Barres groupées**, **Barres empilées**, **Barres par blocs séparés** (même principe que ci-dessus) ou **Carte de chaleur**. Les barres empilées permettent de comparer les compositions d'un groupe à l'autre ; elles sont plus lisibles quand on les met en pourcentage, mais la table de contingence elle-même doit contenir des effectifs entiers (voir le chapitre « Les tables de données »).

### Famille Survie

- **Courbe de survie (escalier)** : la courbe de Kaplan-Meier en escalier, avec un petit trait à chaque observation censurée. Type par défaut.
- **Survie en points** : la courbe en points, un par événement.
- **Survie en escalier avec barres d’erreur** : l'escalier avec des barres d'erreur à chaque événement. Les barres sont celles de l'erreur-type de Kaplan-Meier (une erreur-type de part et d'autre, bornée entre 0 et 1) ; ce ne sont pas des bornes de confiance.

Le temps est lu sur l'axe X ; la survie en pourcentage sur Y quand l'axe est en automatique. Une table de nombres à risque se place sous la courbe (voir « Annotations »).

### Famille Proportions

Ces types représentent la répartition d'un total. Un seul jeu de données est tracé, le premier de la table sauf si vous en choisissez un autre dans **Formater le graphe**, et seules ses parts strictement positives sont conservées.

- **Diagramme circulaire** : un camembert. Les parts sont en pourcentage du total, affichables sur les secteurs.
- **Anneau** : le même, avec un trou central réglable.
- **Barre empilée** : une seule barre empilée.
- **Matrice de points (10×10)** : une grille de 100 points, répartis entre les catégories par la méthode du plus fort reste : un point vaut 1 % du total.

### Famille Variables multiples

- **Graphe à bulles** : un nuage de points à quatre dimensions : X, Y, la couleur (variable qualitative ou continue) et la taille de bulle, avec une étiquette facultative. On peut y ajouter des ellipses de confiance à 95 % ou des enveloppes convexes par couleur. Les variables se choisissent dans **Formater le graphe** (double-clic sur une bulle).
- **Carte de chaleur des variables** : les variables de la table sous forme de grille de couleurs ; l'option **Dendrogramme (classification hiérarchique des lignes)** de **Formater le graphe** ajoute un dendrogramme sur les lignes.
- **Dendrogramme** : l'arbre d'une classification hiérarchique des lignes. Quand le graphe lit la table de sortie d'une classification hiérarchique, il reprend l'arbre de cette analyse ; sinon, Variance classe les lignes lui-même, sur les variables numériques standardisées, avec la distance euclidienne et le lien moyen entre groupes. Il faut au moins trois lignes complètes, sans quoi le graphe affiche « A dendrogram needs at least three complete rows » (voir le chapitre « Analyses multivariées »).

### Graphes sans axes

Les camemberts, beignets, barres empilées uniques, matrices de points, cartes de chaleur et dendrogrammes n'ont pas d'axes : pour eux, **Formater les axes** devient **Taille et textes** (taille, couleurs, titre et polices). Leurs propres réglages (couleurs d'une carte de chaleur, valeurs dans ses cellules, trou et angle de départ d'un anneau) sont dans le premier onglet de **Formater le graphe**.

## Moyenne ou médiane, et barres d'erreur

Beaucoup de types de graphes résument les valeurs de chaque groupe ou de chaque X par une valeur centrale et un intervalle. Le choix se fait par la ligne « **Tracer** : … **avec** … » de la fenêtre **Nouveau graphe** ou **Type de graphe**, répétée en tête de l'onglet **Apparence** de **Formater le graphe**. Ces deux listes déroulantes existent pour les types suivants :

- XY : **Points seuls**, **Points reliés par une ligne**, **Ligne seule**, **Barres XY**, **Réplicats individuels, moyennes ou médianes reliées** ;
- Un facteur : **Nuage de points**, **Barres + points**, **Diagramme en barres**, **Moyenne avec erreur, reliée**, **Haut-bas** ;
- Deux facteurs : **Barres groupées**, **Barres empilées**, **Barres par blocs séparés**, **Points groupés**, **Points et barres groupés**, **Points superposés**, **Points par blocs séparés**, **Points reliés par des lignes**, **Aire**, **Haut-bas groupés**.

Les boîtes, violons, graphes avant-après, barres flottantes, graphes d'estimation, graphes de survie et graphes de réplicats individuels ne les proposent pas : ils tracent soit les valeurs elles-mêmes, soit des quantiles. Pour **Réplicats individuels, moyennes ou médianes reliées**, seule la valeur centrale compte : aucun des trois types de réplicats ne dessine de barres d'erreur.

### La valeur centrale

| Choix | Valeur tracée |
|---|---|
| **Moyenne** | la moyenne arithmétique |
| **Médiane** | la médiane |
| **Moyenne géométrique** | exp(moyenne des ln x) ; si une valeur est nulle ou négative, Variance retombe sur la moyenne arithmétique |

### Les barres d'erreur

| Choix | Étendue de la barre |
|---|---|
| **ET** | centre ± SD, l'écart-type de l'échantillon (dénominateur n − 1) |
| **ESM** | centre ± SD/√n, l'erreur-type de la moyenne |
| **IC à 95 %** | centre ± t × SD/√n, où t est le quantile 0,975 de la loi de Student à n − 1 degrés de liberté |
| **Étendue** | du minimum au maximum |
| **Écart interquartile** | du 1ᵉʳ au 3ᵉ quartile |
| **Sans barre d’erreur** | aucune barre |

Les quartiles et les percentiles utilisent la convention du rang (n + 1)p, avec interpolation linéaire entre les deux valeurs voisines (la convention habituelle des logiciels de statistique pour les petits échantillons). Avec une seule valeur, les barres ET, ESM et IC sont de longueur nulle.

La forme de la barre (en T, en T court, simple trait ou bande), son épaisseur, sa couleur et sa direction (des deux côtés, au-dessus seulement, en dessous seulement) se règlent jeu de données par jeu de données, dans **Formater le graphe** (voir « Les barres d'erreur » plus loin).

> **Attention** : la barre est toujours centrée sur la valeur centrale choisie. Avec **Médiane**, « ET », « ESM » et « IC à 95 % » sont donc calculées autour de la médiane, ce qui n'a pas de sens statistique : associez la médiane à **Écart interquartile** (ou **Étendue**), et la moyenne à ET, ESM ou **IC à 95 %**. De même, avec **Moyenne géométrique**, les barres ET et ESM restent arithmétiques : elles sont symétriques autour de la moyenne géométrique, alors que la dispersion d'une variable log-normale ne l'est pas ; mieux vaut passer l'axe Y en échelle logarithmique et décrire la dispersion par un intervalle calculé par une analyse dédiée.

> **Attention** : quand la table a été saisie sous forme de résumés (moyenne et ET, ESM ou CV, éventuellement N), Variance ne dispose pas des valeurs individuelles. Il recalcule ce qui peut l'être : **ET** (à partir de l'ESM et de N, ou du CV), **ESM** = ET/√N et **IC à 95 %** = t × ESM (t de Student à N − 1 ddl), ce qui demande N pour un ET ou un CV saisi. **Étendue** et **Écart interquartile** ne peuvent pas se déduire d'une moyenne et d'une erreur : aucune barre n'est alors tracée, de même qu'une ESM ou un IC sans N. Une erreur saisie en « ± » ou en limites est montrée telle quelle. Vérifiez toujours que la barre affichée est bien celle que vous annoncez dans la légende.

### Que choisir ?

- **ET** décrit la dispersion des observations : il ne diminue pas quand on ajoute des sujets. C'est la bonne barre pour montrer la variabilité biologique d'une population ou d'un groupe.
- **ESM** décrit la précision avec laquelle la moyenne est estimée ; elle est plus courte que l'ET d'un facteur √n, ce qui rend les graphes plus « propres » mais ne dit rien de la variabilité des individus. Si vous l'utilisez, ne la confondez pas avec l'ET et indiquez-la dans la légende.
- **IC à 95 %** est une barre inférentielle : un intervalle construit pour contenir la vraie moyenne dans 95 % des échantillons. Deux intervalles de confiance qui ne se recouvrent pas suggèrent une différence, mais un recouvrement n'établit pas l'absence de différence.
- **Étendue** et **Écart interquartile** accompagnent la médiane pour des données asymétriques, ordinales ou avec des valeurs aberrantes.

Dans tous les cas, écrivez dans la légende de la figure ou dans le texte ce que représentent les barres et le nombre d'observations (n) par groupe. Le chapitre « Principes de statistique » explique la différence entre SD, SEM et intervalle de confiance.

### Les moustaches des boîtes

Pour **Boîte à moustaches**, **Boîte et violon** et **Boîtes à moustaches groupées**, la définition des moustaches se règle dans **Formater le graphe › Paramètres du graphe** (liste **Moustaches**) :

| Choix | Moustaches |
|---|---|
| **Tukey** (défaut) | jusqu'à la valeur la plus extrême située à moins de 1,5 fois l'étendue interquartile de la boîte ; les valeurs au-delà sont tracées individuellement |
| **Min à max** | du minimum au maximum |
| **Percentiles 10-90** | du 10ᵉ au 90ᵉ percentile |
| **Percentiles 5-95** | du 5ᵉ au 95ᵉ |
| **Percentiles 2,5-97,5** | du 2,5ᵉ au 97,5ᵉ |
| **Percentiles 1-99** | du 1ᵉʳ au 99ᵉ |

Avec les définitions par percentiles, les valeurs en dehors des moustaches sont aussi tracées individuellement. Dites toujours dans la légende quelle définition vous avez retenue.

## Réplicats alignés ou décalés

Quand une table XY contient des réplicats (plusieurs sous-colonnes par jeu de données), les types **Réplicats individuels**, **Mesures répétées, chaque réplicat relié** et **Réplicats individuels, moyennes ou médianes reliées** tracent chaque réplicat. Dans **Nouveau graphe** et **Type de graphe**, une ligne « **Tracer** : **Chaque réplicat** » (le bouton grisé est un simple rappel) suivie d'une liste déroulante permet de choisir :

- **Alignés** : les réplicats d'un même X sont tracés exactement à la même abscisse, les uns au-dessus des autres. C'est la présentation habituelle pour une courbe dose-réponse ;
- **Décalés** : les réplicats d'un même X sont décalés côte à côte, d'environ 0,8 fois la taille du symbole, pour qu'ils ne se recouvrent pas quand les valeurs sont proches.

Le décalage est horizontal et très faible : il ne change pas la lecture de l'axe X.

> **Attention** : le choix **Alignés** ou **Décalés** ne concerne que les graphes XY de réplicats ; il n'est proposé que pour eux, et seulement dans **Nouveau graphe** et **Type de graphe**, pas dans **Formater le graphe**.

## Changer le type d'un graphe

Un graphe créé avec un type peut en changer à tout moment sans refaire le graphe ni perdre son titre, ses axes, ses objets ou ses couleurs.

### Les commandes

1. Activez le graphe.
2. Choisissez **Format › Type de graphe…** (ou, dans la fenêtre **Formater le graphe**, le bouton **Type de graphe…** en bas à gauche, ou, par un clic droit sur la feuille, **Type de graphe…**). La fenêtre **Type de graphe** s'ouvre sur la famille et l'onglet qui montrent le type actuel du graphe.
3. Choisissez une famille, un onglet et une vignette, exactement comme pour **Nouveau graphe** (voir plus haut) : la fenêtre n'a pas la section **Jeux de données affichés**, et son aperçu montre votre graphe avec le nouveau type. Réglez **Tracer** (valeur centrale et barres d'erreur) ou **Alignés**/**Décalés** si le type les propose, cochez **Définir par défaut pour les tables …** pour mémoriser ce type, puis cliquez sur **OK**.

D'autres chemins existent, sans fenêtre :

- **Format › Type de graphe…** (le sous-menu, sans points de suspension) : un sous-menu par famille (« Pour tables XY », « Pour tables Un facteur », « Pour tables Deux facteurs »…), avec tous les types ; un clic change le type sur-le-champ ;
- le bouton **Changer le type de graphe** du groupe **Format** du ruban : la liste des types de la famille propre à la table ;
- la liste **Type** de la section **Graphe** de l'**Inspecteur**, qui contient les types de toutes les familles.

Ces trois chemins ne règlent pas la valeur centrale, les barres d'erreur ni le décalage des réplicats : ils changent seulement le type. L'opération s'annule avec Ctrl+Z (« Type de graphe »).

Dans **Formater le graphe**, le bouton **Type de graphe…** applique d'abord les modifications en cours de la fenêtre, puis la ferme et ouvre **Type de graphe**.

### Ce que le changement conserve et ce qu'il remet à zéro

- Sont conservés : les jeux de données tracés, leurs couleurs, tailles de symboles et barres d'erreur, les axes, les titres, la légende, les objets dessinés, les comparaisons et les lettres, la palette.
- Sont remis à l'état du nouveau type : l'affichage des **symboles** et celui de la **ligne de liaison** de chaque jeu de données. Un type avec ligne (par exemple **Points reliés par une ligne**) les affiche, un type sans ligne (**Points seuls**, **Bâtons**…) les masque. Si vous aviez masqué ou montré ces éléments à la main, refaites-le dans **Formater le graphe › Apparence**.
- Le type **Escalier** impose la forme de ligne en escalier à tous les jeux de données ; on retrouve la ligne droite en quittant ce type.

> **Conseil** : changez le type d'abord, puis personnalisez. Si vous alternez entre plusieurs types pour comparer, chaque changement ré-applique ce préréglage des symboles et des lignes.

> **Attention** : certains types ne montrent qu'une partie de la table : le graphe d'estimation n'utilise que les deux premiers groupes, le camembert que le premier jeu de données, le graphe de forêt que les trois premiers. Si le résultat paraît incomplet, vérifiez ce que le type affiche (voir « Les types de graphes et ce qu'ils montrent »).

Il n'existe pas de commande pour faire lire une autre table à un graphe : créez un nouveau graphe de la bonne table. Le menu **Format › Jeux de données tracés…** ne modifie que les jeux de données tracés (voir « L'onglet Jeux de données tracés »).

## Modifier un graphe à la souris

La feuille de graphe est interactive : on sélectionne, déplace, redimensionne et formate directement ce que l'on voit. La barre au-dessus du graphe rappelle les gestes : « Clic pour sélectionner · glisser pour déplacer · poignées pour redimensionner · double-clic pour modifier · clic droit pour plus d’options ». Tout ce qui suit s'annule par Ctrl+Z.

### Sélectionner

- Un **clic** sur un élément le sélectionne : un jeu de données, une courbe ajustée, la légende (ou l'une de ses entrées), le titre, un titre d'axe, un axe, la zone de tracé ou un objet dessiné. Un clic sur une entrée de la légende sélectionne la légende et sert à formater le jeu de données correspondant.
- **Maj+clic** ou **Ctrl+clic** ajoute un objet à la sélection (ou l'en retire).
- Un **glisser** qui part du fond de la feuille dessine un rectangle de sélection (« rubber band ») : tous les objets dessinés entièrement contenus dans le rectangle sont sélectionnés. Le rectangle ne sélectionne que les objets (textes, lignes, formes, images, tables incorporées), pas les jeux de données ni la légende. Avec Maj ou Ctrl, la sélection existante est conservée.
- Un clic sur le fond, ou la touche **Échap**, vide la sélection.
- **Ctrl+A** (menu **Édition › Sélectionner › Tout**) sélectionne tous les objets dessinés du graphe.

L'**Inspecteur** montre en haut la section **Objet sélectionné** quand un objet dessiné est sélectionné, puis notamment les sections **Graphe**, **Axe X**, **Axe Y**, **Second axe Y** et **Jeux de données** : ce sont les mêmes réglages que dans les fenêtres de format, mais appliqués sur-le-champ.

### Déplacer

On déplace par glisser-déposer :

- les **objets dessinés** (textes, lignes, formes, images, tables incorporées) : ils sont positionnés par rapport au coin supérieur gauche de la zone de tracé (en points) ; un objet **verrouillé** (**Verrouiller / déverrouiller**) ne bouge pas ;
- la **légende**, en un seul bloc ;
- le **titre** du graphe ;
- les **titres d'axes**.

On ne déplace pas les jeux de données, les axes ni la zone de tracé. Pour le décalage fin des points d'un jeu de données, voir « L'onglet Jeux de données tracés ».

Les **touches fléchées** déplacent la sélection d'un point ; avec **Maj**, de dix points. Les déplacements de la légende, du titre et des titres d'axes sont mémorisés comme des décalages par rapport à leur place automatique : les commandes **Rétablir la position de la légende** et **Rétablir la position du titre** du menu contextuel les ramènent à leur place. Changer la position de la légende dans **Formater le graphe** remet aussi son décalage à zéro.

La touche **Suppr** supprime les objets sélectionnés ; sur la légende ou le titre, elle les masque (réafficher : **Formater le graphe › Paramètres du graphe › Afficher la légende**, ou **Formater les axes › Texte › Afficher le titre du graphe**) ; sur un titre d'axe, elle l'efface.

### Redimensionner avec les poignées

Quand un seul élément est sélectionné, des **poignées** carrées apparaissent :

- sur un rectangle, une ellipse ou une image : huit poignées (quatre coins, quatre côtés). Pour une image, les coins conservent les proportions ; sur une forme, maintenez **Maj** en tirant un coin pour garder les proportions ;
- sur une ligne ou une flèche : une poignée à chaque extrémité ;
- sur la **zone de tracé** (cliquez sur un axe ou sur le fond de la zone de tracé) : trois poignées, à droite, en bas et au coin inférieur droit. Pendant le glisser, la taille s'affiche sous le coin (« 260 × 180 pt », par exemple). La taille de la zone de tracé est la taille du graphe, celle que règlent aussi **Formater les axes › Cadre et croisement** et **Taille du graphe**.

Les textes n'ont pas de poignées : leur taille se règle par la taille de police.

### Double-cliquer

| Double-clic sur | Résultat |
|---|---|
| un texte | l'édition sur place : Entrée valide, Maj+Entrée fait un retour à la ligne, Échap annule |
| un autre objet dessiné | la fenêtre **Formater l’objet** |
| le titre du graphe ou un titre d'axe | l'édition sur place du titre (Entrée valide, Échap annule) |
| un axe ou la zone de tracé | **Formater les axes** sur l'onglet de l'axe (**Axe X**, **Axe Y**, **Second axe Y**), ou **Cadre et croisement** pour la zone de tracé |
| une bulle, ou n'importe où sur un graphe sans axes (camembert, carte de chaleur, dendrogramme…) | **Formater le graphe** sur les réglages de ce type de graphe |
| un jeu de données ou une entrée de légende | **Formater le graphe** sur l'onglet **Apparence**, ce jeu de données étant affiché |
| une courbe ajustée | **Formater le graphe** sur l'onglet **Apparence**, cette courbe étant affichée |
| la légende | **Formater le graphe** sur l'onglet **Paramètres du graphe** |
| le fond | **Formater le graphe** |

### Les menus contextuels

Un **clic droit** sélectionne l'élément sous le pointeur (s'il ne l'est pas déjà) et ouvre un menu adapté. Les menus suivent le type de graphe : ils laissent de côté les réglages qu'il ne dessine pas (pas de barres d'erreur sur une boîte à moustaches, pas de symboles sur un camembert), et une commande qui ne changerait rien est grisée. Il y en a trois sortes.

**Sur un jeu de données ou une entrée de légende** :

- **Formater ce jeu de données…** et **Style de tous les jeux de données…** : ouvrent **Formater le graphe** ; le second pour régler tous les jeux d'un coup, avec la case **Global** ;
- **Masquer cette entrée de la légende** (sur une entrée de légende) : retire l'entrée de la légende sans toucher au jeu de données ;
- des sous-menus de mise en forme rapide, appliqués aussitôt (et annulables) : **Couleur des symboles**, **Forme des symboles**, **Taille des symboles** (de 2 à 16 pt, ou **Masqués**), **Couleur de remplissage**, **Motif de remplissage**, **Épaisseur de bordure**, **Barres d’erreur** (**Couleur**, **Style**, **Direction**, **Épaisseur**) et **Ligne** (**Couleur**, **Épaisseur**, **Motif**). Les couleurs se choisissent dans une palette de 16 teintes, ou **Automatique** (la couleur donnée par la palette) ;
- **Reculer d’un plan** et **Avancer d’un plan** : font passer le jeu sous le précédent ou sur le suivant (chaque jeu garde sa couleur) ;
- **Appliquer ce format à tous les jeux de données** : donne à tous les jeux les symboles, remplissages, bordures, barres d'erreur et lignes de celui-ci, chacun gardant ses couleurs ;
- **Retirer ce jeu de données** : retire le jeu de données du graphe (pas de la table) ;
- **Afficher seulement ce jeu de données** : ne garde que celui-là ;
- **Tracer sur le second axe Y** / **Tracer sur l’axe Y** : envoie le jeu sur l'autre axe Y (graphes XY) ;
- **Inverser les jeux de données** ;
- puis, comme dans tous ces menus, **Formater le graphe…** : c'est la seule commande sur une bulle, une part de camembert ou un dendrogramme, qui se règlent d'un bloc.

**Sur une courbe ajustée** : **Formater cette courbe…**, **Masquer cette courbe**, **Retirer cette courbe**.

**Sur la légende** : **Formater la légende…**, les sous-menus de texte **Taille de police** (de 6 à 24 pt), **Gras**, **Italique** et **Couleur du texte**, puis **Inverser la légende**, **Rétablir la position de la légende**, **Masquer la légende**. **Sur le titre** : **Modifier le titre**, **Formater le titre…**, les mêmes sous-menus de texte, **Rétablir la position du titre**, **Masquer le titre**. **Sur un axe** : **Formater l’axe…**, **Modifier le titre de l’axe**, **Échelle** (axes numériques), **Graduations** (**Extérieur**, **Intérieur**, **Croisement**, **Aucun**), **Quadrillage** (axes numériques), **Taille de la numérotation** et **Épaisseur des axes** (de 0,25 pt à 3 pt). **Sur un titre d'axe** : **Formater l’axe…**, **Modifier le titre de l’axe**, **Rétablir la position du titre**, les sous-menus de texte et **Épaisseur des axes**.

**Sur le fond de la feuille** : **Copier le graphe**, **Coller**, **Tout sélectionner**, **Formater le graphe…**, **Formater les axes…** (**Taille et textes…** sur un graphe sans axes), **Type de graphe…**, **Modifier les palettes…**, **Couleur de fond…**, **Couleur de la zone de tracé…**, un sous-menu **Inverser ou pivoter**, un sous-menu **Taille du graphe** (**Plus petit**, **Plus grand**, **Taille exacte…**), **Ajouter des barres de significativité**, **Ajouter des lettres de groupes**, **Ajouter le tableau des sujets à risque**, **Insérer une valeur de notes ou résultats…**, **Insérer un texte**, **Ajouter une zone de texte**, **Insérer une table incorporée…**, **Image…**, **Mémo vocal…**, **Exporter…**, **Afficher les règles**, **Afficher la grille** et **Zoom**. Le sous-menu **Inverser ou pivoter** regroupe des opérations d'orientation et d'ordre : **Inverser les jeux de données**, **Inverser la légende**, **Inverser les lignes**, **Permuter lignes et colonnes**, **Barres horizontales / verticales**.

**Sur un objet dessiné** : **Couper**, **Copier**, **Coller**, **Dupliquer**, **Supprimer**, **Mettre au premier plan**, **Mettre à l’arrière-plan**, **Aligner**, **Répartir** (trois objets au moins), **Grouper**, **Dégrouper**, **Verrouiller / déverrouiller**, **Position et taille…**, **Épaisseur du trait**, **Taille de police** (**Plus grand** Ctrl+Maj+. et **Plus petit** Ctrl+Maj+,), **Formater l’objet…**.

> **Conseil** : pour donner à des points particuliers une couleur, un symbole ou une taille propres, sélectionnez les valeurs dans la table de données (ou dans la table de sortie d'une analyse) puis utilisez **Style des points** (voir le chapitre « Les tables de données ») : le graphe reprend ces formats.

### Les menus qui touchent la présentation des données

Quelques commandes du menu **Format** (feuille de graphe) modifient la lecture de la table plutôt que l'apparence :

- **Inverser les jeux de données** : inverse l'ordre des jeux de données (donc des barres et des entrées de légende) ;
- **Inverser la légende** : inverse seulement l'ordre des entrées de la légende ;
- **Inverser les lignes** : inverse l'ordre des lignes, c'est-à-dire des catégories de l'axe X des graphes Deux facteurs ;
- **Permuter lignes et colonnes** : échange les rôles des lignes et des jeux de données dans un graphe Deux facteurs (les lignes deviennent les jeux, les jeux deviennent les catégories) ;
- **Barres horizontales / verticales** : bascule les barres et les boîtes entre l'orientation verticale et horizontale (pour les types à barres ou à boîtes des familles Un facteur et Deux facteurs) ;
- **Valeurs sur les barres** : affiche ou masque les valeurs au-dessus des barres ;
- **Droite Y = X** : affiche ou masque la droite Y = X d'un graphe XY de points ou de lignes.

### Dessiner et écrire sur le graphe

Les objets dessinés se placent par le menu **Objets › Insérer**, par le groupe **Annoter** du ruban, ou par le menu contextuel du fond. Le principe est toujours le même : on choisit l'outil, puis on agit sur la feuille.

1. Choisissez l'outil : **Texte**, **Zone de texte**, **Ligne**, **Flèche**, **Ligne annotée**, **Rectangle**, **Ellipse** ou **Arc**.
2. Le pointeur se met en mode dessin et la barre d'aide indique le geste à faire.
3. Pour un texte : cliquez à l'endroit voulu, tapez le texte, **Entrée** valide (Maj+Entrée : nouvelle ligne ; Échap annule). Un cadre de texte est un texte avec une bordure et un fond blanc.
4. Pour une ligne, une flèche ou une ligne légendée : faites glisser du début à la fin ; avec **Maj**, la ligne est horizontale, verticale ou à 45°. Une flèche a une pointe à son extrémité.
5. Pour un rectangle, une ellipse ou un arc (une demi-ellipse ouverte) : faites glisser en diagonale ; avec **Maj**, la forme est un carré ou un cercle.
6. Un simple clic, sans glisser, crée l'objet à une taille par défaut.
7. **Échap** ou un clic droit quittent l'outil ; cliquer une seconde fois sur le même bouton le désactive aussi.

Pour modifier un objet existant, double-cliquez dessus (texte : édition sur place ; autre : **Formater l’objet**), ou utilisez le menu contextuel.

La fenêtre **Formater l’objet** applique les changements au fur et à mesure et se ferme par **Fermer** ; **Supprimer l’objet** supprime l'objet. Ses champs dépendent de l'objet :

- **Texte** : la zone de texte ; les boutons **x²** (exposant) et **x₂** (indice) qui s'appliquent au texte sélectionné ; **Taille** ; **B**, **I**, **U** (gras, italique, souligné) ; l'alignement **Gauche**, **Centre**, **Droite** ; **Bordure** ; **Angle** ; les coordonnées **X** et **Y** ; **Couleur** ; **Arrière-plan** (fond du cadre) ;
- **Ligne** : **Texte le long de la ligne** ; les coordonnées des extrémités ; **Largeur** ; **Style** (trait plein, tirets, pointillés…) ; **Flèches** (**Aucun**, **À la fin**, **Au début**, **Aux deux extrémités**) ; **Couleur** ;
- **Rectangle** : position et taille ; **Coins arrondis** ; **Bordure** ; **Remplissage** ;
- **Ellipse** : position et taille ; **Arc (partie ouverte de l’ellipse)** avec l'angle de départ et l'angle balayé (**début**, **ouverture**) ; **Bordure** ; **Remplissage** (sans objet pour un arc) ;
- **Table incorporée** et **Image** : voir plus bas ;
- **Groupe** : la case **Verrouillé (non déplaçable)**.

Le groupe **Police** du ruban (taille, couleur, gras, italique, souligné, alignement) agit sur les textes sélectionnés. Les raccourcis Ctrl+B, Ctrl+I et Ctrl+U s'appliquent au texte sélectionné ; Ctrl+Maj+. et Ctrl+Maj+, l'agrandissent ou le réduisent. Les objets se manipulent comme ceux d'une mise en page : **Aligner**, **Répartir**, **Grouper** (Ctrl+G), **Dégrouper** (Ctrl+Maj+G), **Dupliquer** (Ctrl+D), **Position et taille…** pour saisir une position précise. Les mêmes fonctions servent aux objets des mises en page (chapitre « Layouts, résultats et feuilles de notes »).

### Le texte enrichi

Les textes d'un graphe ne sont pas du texte mis en forme au sens d'un traitement de texte, mais ils comprennent un petit langage de balisage, plus pratique pour les formules :

| À écrire | Résultat |
|---|---|
| `x^{2}` ou `cm^2` | un exposant : x², cm² |
| `CO_{2}` ou `x_{i}` | un indice : CO₂, xᵢ |
| `10^{-3}` ou `10^-3` | 10⁻³ |
| `\alpha`, `\beta`, `\mu`, `\sigma`, `\Delta`… | les lettres grecques α, β, μ, σ, Δ |
| `\pm`, `\leq`, `\geq`, `\neq`, `\approx`, `\times`, `\infty`, `\degree` | ±, ≤, ≥, ≠, ≈, ×, ∞, ° |
| `\rightarrow`, `\sqrt`, `\sum`, `\permil`… | →, √, Σ, ‰ |

Cette notation est reconnue dans les objets texte, dans le titre du graphe et dans les titres des axes. Elle ne l'est pas dans les textes de la légende. Pour une expression complexe, **Objets › Insérer › Équation (texte LaTeX)** ouvre le même outil de texte que **Texte**.

Dans **Formater l’objet**, sélectionnez des caractères puis cliquez sur **x²** ou **x₂** (ou tapez Ctrl+Maj+= pour l'exposant, Ctrl+= pour l'indice) : le texte est entouré de `^{…}` ou `_{…}`. Sans sélection, c'est le dernier caractère qui est mis en exposant ou en indice.

Pour insérer un caractère introuvable au clavier, **Objets › Caractère spécial** propose **Lettres grecques…**, **Symboles mathématiques…**, **Lettres accentuées…**, **Pictogrammes…** et **Tout caractère Unicode…** (code hexadécimal) : la fenêtre **Insérer un caractère** ajoute le caractère cliqué au texte sélectionné ou, à défaut, le copie dans le presse-papiers.

Un texte peut enfin contenir des **crochets de liaison** qui sont remplacés par une valeur vivante : `{info:Nom}` (constante d'une feuille de notes) et `{result:Feuille|Onglet|Ligne|Colonne}` (cellule d'un résultat). On ne les saisit pas à la main : on les insère par la fenêtre **Insérer une valeur de notes ou résultats** (voir « Constantes liées »).

## La fenêtre Formater le graphe

**Formater le graphe** règle la présentation des jeux de données et du graphe dans son ensemble. Ouvrez-la par le bouton **Formater le graphe** du groupe **Format** du ruban, par **Format › Style des jeux de données…** (qui ouvre l'onglet **Apparence**), par un double-clic sur un jeu de données, la légende ou le fond, ou par le menu contextuel (**Formater le graphe…**, **Formater ce jeu de données…**, **Formater la légende…**). Le titre de la fenêtre porte le nom du graphe : « Formater le graphe - Graph 1 », par exemple.

La fenêtre travaille sur une copie du graphe : rien ne change tant que vous n'avez pas cliqué sur **Appliquer** (applique et laisse la fenêtre ouverte) ou **OK** (applique et ferme). Chaque application est une opération d'annulation (« Formater le graphe »). **Annuler** abandonne les modifications non appliquées. L'aperçu se voit directement sur la feuille derrière la fenêtre, après **Appliquer**. Le bouton **Type de graphe…**, en bas à gauche, applique d'abord vos modifications puis ouvre la fenêtre de changement de type.

Les objets dessinés, la position de la légende et celle du titre ne sont pas touchés par **Appliquer** : ils conservent leur état actuel sur la feuille.

La fenêtre a jusqu'à quatre onglets : **Apparence**, **Jeux de données tracés**, **Paramètres du graphe** et **Annotations**. Elle ne montre que ce que dessine le type de graphe : les onglets, les sections et les options qui ne changeraient rien n'y sont pas.

### L'onglet Apparence

Il règle l'aspect d'un jeu de données à la fois. En haut, la liste **Jeu de données** choisit le jeu à régler (les boutons **<** et **>** passent au précédent et au suivant). Les courbes ajustées, s'il y en a, figurent en bas de la liste sous « Courbes ajustées ». La case **Global** applique à tous les jeux de données, d'un coup, chaque réglage que vous modifiez : seuls les réglages que vous changez sont copiés, les autres restent propres à chaque jeu.

Les sections qui s'affichent dépendent du type de graphe : des symboles là où il y a des points, un remplissage et une bordure pour les barres, les boîtes et les violons, des barres d'erreur et des lignes pour les types qui en ont. Les graphes à bulles, les cartes de chaleur, les camemberts et quelques autres ne se dessinent pas jeu de données par jeu de données : l'onglet montre alors leurs propres réglages (voir « Les graphes qui ont leurs propres réglages » plus bas).

**Style** : rappelle le nom du type du graphe ; pour les types qui ont un choix valeur centrale et barres d'erreur, la ligne **Tracer** de la section précédente apparaît ici. **Couleur** est la couleur principale du jeu de données : **Auto** la prend dans la palette du graphe (voir « Les palettes de couleurs »), décochée elle donne un sélecteur de couleur.

**Symboles** :

- **Afficher les symboles** : affiche ou masque les symboles ;
- **Forme** : un bouton qui ouvre la palette des symboles. Elle montre chaque forme en plein puis en creux : **Cercle**, **Carré**, **Triangle vers le haut**, **Triangle vers le bas**, **Losange**, **Plus**, **Croix**, **Étoile**, **Hexagone**, **Tiret**. Plus, croix et tiret n'ont qu'une variante, car ils sont faits de traits. Pointer une forme en affiche le nom ;
- **Taille** : la taille du symbole, de 0 à 30 points ;
- **Couleur de bordure** (**Auto** : la couleur des symboles) et **Épaisseur de bordure** (de 0 à 6 points) : le contour du symbole ; un contour d'une autre couleur que le remplissage améliore la lisibilité quand les points se chevauchent ;
- **Remplissage** : la case **Symboles pleins** bascule entre symboles pleins et creux (comme la palette).

**Remplissage et bordure** (barres, boîtes, violons et aires remplies) : **Couleur de remplissage** (**Auto** : une version éclaircie de la couleur principale), **Motif** (motif de remplissage des barres : **Continu**, **Vide**, **Points fins**, **Points moyens**, **Gros points**, **Horizontale**, **Verticale**, **Diagonale /** et la diagonale inverse, **Croix**, **Croisillons diagonaux**, des variantes épaisses (**Horizontal épais**…), **Briques** et **Damier**) et **Épaisseur de bordure** (barres et boîtes). Les motifs sont utiles pour imprimer en noir et blanc.

**Ligne** (types minimum-maximum) ou **Bâtons** : l'épaisseur (**Épaisseur**) des traits qui forment le graphe.

**Barres, bâtons et lignes de rappel** (types XY) : la case **Afficher barres, bâtons ou lignes de rappel** trace, de chaque point à une ligne de base, un trait : fin, c'est une pointe ou une ligne de rappel (dropline) ; épais, il ressemble à une barre. Réglez **Couleur**, **Largeur** (de 0,25 à 40 points), **Motif** (trait plein, tirets…) et **Commencer à Y =**, l'ordonnée de départ.

**Barres d’erreur** : **Afficher les barres d’erreur**, puis **Couleur**, **Sens** (**Les deux**, **Au-dessus**, **En dessous**), **Style** (**Barre en T**, **Barre en T courte**, **Ligne**, **Bande**) et **Épaisseur**. Le style **Bande**, proposé pour les graphes XY, dessine une bande ombrée entre les deux limites. Ce que mesure la barre (ET, ESM…) se règle par **Tracer**.

**Ligne ou courbe de liaison** : **Relier les points**, **Couleur**, **Épaisseur**, **Motif** (**Continu**, **Tiret**, **Pointillé**, **Tiret-point**, **Tiret-point-point**) et **Style** (**Droit**, **Escalier**, **Escalier centré**). Pour les graphes XY, deux cases s'ajoutent : **La ligne part de l’origine** (la ligne part de l'origine des axes) et **Interrompre les lignes autour des symboles** (la ligne s'arrête avant chaque symbole). Sur les graphes de survie, la section s'appelle **Courbe** et règle l'épaisseur (1,5 point au moins) et le motif de la courbe de survie. Pour le type **Points seuls**, cocher **Relier les points** transforme le graphe en **Points reliés par une ligne**.

Si le jeu de données a une courbe ajustée, le lien **Formater la courbe ajustée** y mène : la courbe a son propre format, distinct de la ligne de liaison.

**Aire remplie** (types XY) : la case **Remplir l’aire sous la ligne** colore la surface entre la ligne et l'axe ; **Couleur de remplissage** (par défaut, la couleur du jeu, translucide) et **Position** : **En dessous** (entre la ligne et le bas, ou Y = 0) ou **Au-dessus** (entre la ligne et le haut). Pour le type **Aire remplie**, seule la couleur de remplissage est proposée.

**Options supplémentaires** :

- **Tracer les données sur** (types XY) : **Axe Y** ou **Second axe Y**. Choisir l'axe de droite l'affiche (voir « Formater les axes », onglet **Second axe Y**) ;
- **Libellés** (types XY) : **Afficher le libellé de ligne à côté de chaque point** écrit à côté de chaque point le titre de sa ligne ;
- **Légende** : **Afficher la légende** (valable pour tout le graphe) ;
- hors du mode **Global**, **Afficher ce jeu dans la légende** et **Texte de la légende**, le texte de l'entrée de la légende (vide : le titre du jeu de données).

### Les graphes qui ont leurs propres réglages

Pour ces types, l'onglet **Apparence** a une seule section, qui porte le nom du type :

- **Graphe à bulles** : les variables de l'axe X (**Axe X**) et de l'axe Y (**Axe Y**), celles qui donnent la couleur (**Couleur**) et la taille (**Taille**) des bulles et leurs étiquettes (**Libellés**), chacune pouvant être « (aucun) » (sans variable de couleur, un sélecteur de couleur apparaît), puis **Groupes** : **Ellipses de confiance à 95 %** et **Enveloppes convexes**, et la **Palette**. Quand vous choisissez une autre variable pour un axe, l'axe prend son étendue, et son nom comme titre sauf si vous aviez écrit un titre à vous ;
- **Carte de chaleur** et **Carte de chaleur des variables** : **Couleurs** (**Viridis**, **Magma**, **Inferno**, **Plasma**, **Gris**, **Bleu**, **Arc-en-ciel**, **Double dégradé**), **Afficher les valeurs** et **Bordures des cellules** ; pour les variables, **Dendrogramme (classification hiérarchique des lignes)** ;
- **Diagramme circulaire**, **Anneau**, **Barre empilée** et **Matrice de points** : le **Jeu de données** dont les parts sont montrées, quand la table en a plusieurs, et la **Palette** qui les colore ; pour les camemberts et les anneaux, **Angle de départ** (en degrés, depuis midi dans le sens des aiguilles d'une montre) et **Afficher les pourcentages** ; pour les anneaux, **Trou** (le diamètre du trou) ;
- **Forest plot** : la couleur (**Couleur**) et la taille (**Taille**) des estimations ;
- **Dendrogramme** : la couleur des traits et des textes (**Couleur des traits et des textes**).

### Les courbes ajustées

Quand le graphe contient une courbe issue d'une analyse (ajustement non linéaire, spline, droite de régression…), elle apparaît dans la liste **Jeu de données** sous la mention « Courbes ajustées », sous la forme « Courbe : nom (analyse) ». Sa page comporte :

- **Afficher la courbe**, **Couleur** (**Auto** : la couleur du jeu de données auquel elle se rapporte), **Épaisseur**, **Motif** ;
- **Afficher la bande de confiance** : la bande de confiance ou de prédiction que l'analyse a calculée ; la case est grisée si l'analyse n'en a pas calculé pour cette courbe. Le lien « Formater les symboles et lignes de … » revient au jeu de données.

Sur un graphe de survie, la courbe est celle du jeu de données et l'analyse y ajoute la bande de confiance : sa page a la couleur et la bande.

Dans l'onglet **Jeux de données tracés**, chaque courbe a une case de visibilité, un bouton **Formater…** et un bouton **Retirer**. Retirer une courbe du graphe ne supprime pas l'analyse.

### L'onglet Jeux de données tracés

Il choisit les jeux de données tracés, leur ordre et leur décalage.

- La liste, à gauche, donne l'**ordre de dessin**, qui est aussi celui de la légende : le premier jeu est dessiné en premier (derrière les autres), le dernier devant. Un jeu masqué est suivi de « (masqué) ».
- **Ajouter…** ouvre un menu groupé par table permettant d'ajouter des jeux de la table principale ou de toute autre table de données ou de sortie du projet ; **Remplacer…** remplace la série sélectionnée sur place ; **Retirer** retire le jeu sélectionné du graphe (pas de la table).
- **Réordonner** : **Premier** (en tête de liste : dessiné derrière tous les autres), **Haut**, **Bas**, **Dernier** (en fin de liste : dessiné devant tous les autres) et **Inverser** (inverse la liste). L'ordre de dessin est aussi celui de la légende et, pour les barres, de la position dans chaque groupe.
- **Jeu de données sélectionné** : **Visible** (« un jeu masqué garde son format »), **Placement des séries** sur les graphes groupés (**Selon le type de graphe**, **Empilés** ou **Superposés**), et **Décaler tous les points de** **X** et **Y** (en points) : décale tous les points du jeu de données sur la feuille, par exemple pour éviter que deux courbes ne se superposent exactement.
- **Courbes ajustées** : la liste des courbes, voir plus haut.

La commande **Format › Jeux de données tracés…** ouvre une autre fenêtre, plus simple, nommée **Jeux de données tracés** : une case par jeu de données de la table, avec deux flèches pour le monter ou le descendre, **Inverser l’ordre** et **Tout cocher**. Décocher un jeu qui était tracé le masque (son format est conservé) ; le cocher le rend ou l'ajoute au graphe.

Les deux fenêtres présentent la même liste dans le même ordre : de haut en bas, l'ordre de dessin et de la légende, le premier jeu étant dessiné derrière.

### L'onglet Paramètres du graphe

Il règle ce qui concerne le graphe entier. Les sections et options varient selon le type :

**Graphe** :

- **Orientation** (**Verticale** ou **Horizontale**), **Largeur des barres et des groupes** (curseur de 0,1 à 1 : la largeur des barres relativement à l'espace de chaque catégorie) et **Points individuels** (**Afficher les valeurs au-dessus des barres et des boîtes** superpose les valeurs individuelles aux barres et aux boîtes), pour les types à positions catégorielles ;
- **Aspect du nuage** : la manière d'écarter les points d'un nuage lorsque plusieurs valeurs se touchent (types **Nuage de points**, **Barres + points**, **Points groupés**, **Graphe d’estimation**, et valeurs individuelles affichées sur des barres, des boîtes ou des violons avec **Afficher les valeurs au-dessus des barres et des boîtes**) : **Standard (selon la densité)** (étalement selon la densité locale), **Classique** (étalement symétrique), **Étalé (aléatoire)** (décalage horizontal aléatoire, reproductible) ;
- **Moustaches** : voir « Les moustaches des boîtes » ;
- **Droite Y = X** : la case **Afficher la droite Y = X** (types XY de points et de lignes). Utile pour comparer deux mesures de la même quantité ;
- **Palette** : la palette du graphe (voir « Les palettes de couleurs »). Choisir une palette remet en automatique les couleurs de tous les jeux de données. Pour un graphe à bulles et pour les parts d'un tout, elle est dans l'onglet **Apparence**.

**Légende** : **Afficher la légende**, **Position** (**Droite**, **Intérieur, en haut à droite**, **Intérieur, en haut à gauche**, **En dessous**), **Bordure** (un cadre autour de la légende) et **Inverser l’ordre**. Changer la position annule le décalage obtenu en déplaçant la légende à la souris.

Pour les cartes de chaleur, le seul choix est **Afficher l’échelle de couleurs**. Pour les graphes à bulles, **Couleurs** et **Tailles** choisissent ce que montre la légende, chacun avec son propre **Inverser l’ordre**.

### L'onglet Annotations

**Étiquettes sur les barres** (types à barres : **Diagramme en barres**, **Barres + points**, **Barres groupées**, **Barres par blocs séparés**, **Barres empilées**) : **Afficher les libellés sur les barres** écrit au-dessus de chaque barre sa valeur ou son effectif. L'onglet est là pour ces types, et pour les graphes qui ont des annotations issues des analyses. Options :

- **Afficher** : **Valeur tracée** et **Nombre de valeurs (n)** ;
- **Décimales** : **Automatique** ou de 0 à 6 ;
- **Préfixe et suffixe** (par exemple « % » ou « n = ») et **Séparateur de milliers** ;
- **Police** : la taille et la couleur du texte ;
- **Sens** : **Horizontale** ou **Verticale** ;
- **Position** : **Au-dessus des barres** ou **Dans le haut des barres**.

La commande **Format › Valeurs sur les barres** affiche ou masque ces étiquettes d'un clic, avec les réglages par défaut.

**Annotations issues des analyses** : cette section n'apparaît qu'après l'insertion, par le menu **Objets** (ou le menu contextuel de la feuille), de comparaisons deux à deux, de lettres de groupes ou d'une table d'effectifs à risque. Elle permet de les régler ou de les retirer (voir la section suivante).

## Comparaisons, lettres et effectifs à risque

Ces trois éléments viennent d'analyses déjà faites sur les mêmes données. Variance ne calcule rien dans le graphe : il lit les résultats de l'analyse (voir les chapitres « Comparer des groupes » et « Analyse de survie »).

### Accolades de significativité

Les accolades de significativité relient les groupes comparés, avec des astérisques ou la valeur de P.

1. Lancez d'abord une analyse qui produit des comparaisons deux à deux sur les données du graphe (un test t ou une ANOVA avec comparaisons multiples).
2. Activez le graphe, puis choisissez **Objets › Barres de significativité…** (ou le bouton **Barres de significativité, lettres de groupes, sujets à risque** du ruban). S'il n'existe aucune analyse adaptée, Variance répond « Aucune analyse de ces données ne fournit de comparaisons : lancez d’abord un test t ou une ANOVA avec comparaisons multiples ».
3. Dans la fenêtre **Barres de significativité**, choisissez l'analyse (**Comparaisons issues de**), cochez les comparaisons à tracer dans **Comparaisons à tracer** (chaque ligne donne les deux groupes et leur P), puis réglez : **Afficher** (**Astérisques** ou **Valeurs P**), **Préfixe des valeurs P** (« P = » par défaut), **Comparaisons affichées** (**Seulement si P ≤** un seuil, 0,05 par défaut), **Taille de police**, **Barres** (épaisseur et couleur : par défaut celle des axes).
4. Cliquez sur **OK**. La commande est annulable. Pour modifier ou retirer les comparaisons, relancez la commande : la fenêtre se rouvre avec le bouton **Retirer les comparaisons**.

Seules les comparaisons de colonnes à colonnes sont proposées, pas celles de lignes. Les astérisques (ou « ns » pour non significatif) suivent la convention des tests décrite au chapitre « Comparer des groupes ».

### Lettres de groupes (Compact Letter Display)

Dans une analyse qui produit des lettres, **Objets › Lettres de groupes…** écrit au-dessus de chaque barre ou de chaque groupe une ou plusieurs lettres : deux groupes qui partagent une lettre ne diffèrent pas significativement. La commande est grisée sur un graphe qui ne peut pas les montrer : les lettres, comme les barres de significativité, vont au-dessus des graphes de colonnes à barres verticales. Si le graphe en a déjà, la commande ouvre **Formater le graphe** sur l'onglet **Annotations** pour les modifier ou les retirer. Les réglages (section **Annotations issues des analyses** de l'onglet **Annotations**) sont : la taille de police, **Au-dessus de la zone de tracé** (plutôt qu'au-dessus des barres) et le style des lettres : **a, b, c**, **A, B, C** ou **1, 2, 3**.

### Effectifs à risque

Pour un graphe de survie d'une table Survie, **Objets › Tableau des sujets à risque** ajoute sous la courbe, à la même échelle de temps, le nombre de sujets encore à risque de chaque groupe. Sur un autre graphe, la commande est grisée. Les options (taille, **Titre**, **Couleurs des groupes**, **Séparateurs**, **Bordure**) se règlent dans **Formater le graphe › Annotations**, section **Annotations issues des analyses**. Le nombre à risque est un complément indispensable d'une courbe de Kaplan-Meier : il montre la précision de la courbe là où les sujets se raréfient.

Pour retirer l'un de ces éléments, utilisez **Retirer** à droite de sa ligne, dans l'onglet **Annotations**.

## La fenêtre Formater les axes

**Formater les axes** règle le cadre du graphe, sa taille, chaque axe et les titres. Ouvrez-la par **Format › Axes › Cadre et croisement…**, **Axe X…**, **Axe Y…**, **Second axe Y…** ou **Titres des axes…** (chaque commande ouvre l'onglet correspondant), par un double-clic sur un axe ou sur la zone de tracé, ou par le menu contextuel (**Formater les axes…**, **Formater l’axe…**). Comme **Formater le graphe**, elle travaille sur une copie et possède **OK**, **Appliquer** (opération « Formater les axes ») et **Annuler**. Le titre de la fenêtre est « Formater les axes - » suivi du nom du graphe. Cinq onglets : **Cadre et croisement**, **Axe X**, **Axe Y**, **Second axe Y** (graphes XY seulement) et **Texte**. Sur un graphe sans axes, la fenêtre s'appelle **Taille et textes** et a deux onglets, **Taille et couleurs** et **Texte**, sans rien sur les axes.

Les longueurs s'expriment en centimètres ou en pouces selon les unités des préférences (**Outils › Préférences…**).

### L'onglet Cadre et croisement

**Taille de la zone de tracé** : **Longueur de l’axe X** et **Longueur de l’axe Y** donnent la taille de la zone de tracé (de 40 à 2 000 points). La liste **Forme** (**Choisir…**) impose un rapport largeur/hauteur calculé à partir de la largeur : **Carré**, **Large (4:3)**, **Très large (16:9)** ou **Haut (3:4)**. La liste **Format revue** applique en un clic l'un des 9 préréglages conformes aux recommandations de publication (*Nature* simple (89 mm) et double colonne (183 mm, texte 5–7 pt), *Science* simple (55 mm) et 2 colonnes (120 mm, texte 6–8 pt), *Cell* simple (85 mm) et pleine largeur (174 mm, texte 6–8 pt), *PNAS* simple (87 mm) et double colonne (178 mm, texte 6–8 pt, jamais sous le minimum de 6 pt demandé par PNAS), et *PLOS* pleine largeur (190,5 mm, texte 8–12 pt)), en ajustant taille de tracé, épaisseur d'axes et typographie (également disponible dans l'**Inspecteur** et dans **Format de page…** d'un layout). La taille de la zone de tracé, et non celle du graphe entier avec ses marges, est ce que vous réglez ici ; elle se règle aussi à la souris (poignées) et par **Taille du graphe**.

**Axes : épaisseur et couleur** :

- **Épaisseur des axes** : de 0,25 à 4 points ;
- **Couleur de la zone de tracé** : la case la colore (un gris très clair par défaut) ; décochée, la zone de tracé est transparente ;
- **Couleur des axes et des textes** : la couleur des axes, des graduations et des textes (celle qui sert par défaut aux titres, nombres et légende) ;
- **Fond de page** : la couleur de fond du graphe.

**Cadre et quadrillage** : un aperçu du graphe, et :

- **Style du cadre** : **Sans cadre (axes X et Y)** (deux axes seulement, c'est la présentation par défaut), **Axes X et Y décalés** (les axes sont décollés de la zone de tracé), **Cadre simple** (un cadre complet), **Cadre gradué** (cadre avec graduations sur les quatre côtés) ;
- **Masquer les axes** : **Afficher X et Y**, **Masquer X**, **Masquer Y** ou **Masquer X et Y** ;
- **Grille principale** et **Grille secondaire** : **Aucun**, **Horizontale (Y)**, **Verticale (X)** ou **Les deux** ; le quadrillage mineur suit les graduations mineures (voir **Graduations secondaires** plus bas) ;
- **Quadrillage** : la couleur (**Auto** : gris clair), l'épaisseur et le motif du quadrillage.

**Origine** : où les axes se croisent.

- **Axe X** : **En bas** (au bas de la zone de tracé) ou **Coupe l’axe Y en Y =** une valeur (0 par défaut) : l'axe X traverse alors le graphe à cette hauteur, ce qui convient aux valeurs positives et négatives (un écart à une référence) ;
- **Axe Y** : **À gauche** ou **Coupe l’axe X en X =** une valeur. Désactivé quand l'axe X porte des catégories.

### Les onglets des axes : Axe X, Axe Y, Second axe Y

Les trois onglets ont les mêmes sections. Les options d'un axe de catégories (l'axe X d'un graphe en colonnes, en groupes ou en parts) se limitent à celles qui ont un sens : les catégories sont régulièrement espacées, leur plage ne se règle pas, et il n'y a ni échelle, ni graduations supplémentaires.

> **Attention** : sur un graphe à barres horizontales (**Orientation › Horizontale**), les valeurs sont lues sur l'axe horizontal, mais leurs réglages restent dans l'onglet **Axe Y** : échelle, plage et graduations des valeurs se règlent là. L'onglet **Axe X** règle alors l'axe des catégories (vertical) : il ne propose pas d'options numériques et le rappelle par une note.

**Coupures et sens** :

- **Standard** : l'axe croît dans le sens habituel ;
- **Inverser** : l'axe est inversé (les valeurs grandissent vers le bas ou vers la gauche) ;
- **Deux segments** et **Deux segments, inversé** : un axe interrompu (« coupure ») en deux segments. Les réglages **Coupure de**, **à** et **Fin du premier segment à** donnent les bornes de la partie supprimée et la position de la coupure le long de l'axe, c'est-à-dire la part de l'axe attribuée au premier segment (de 10 à 90 %). Cela permet d'afficher des données dont les ordres de grandeur sont très différents ; utilisez-le avec prudence : un axe coupé peut faire croire à des différences que les données n'ont pas, et la coupure doit être indiquée dans la légende.
- **Trois segments** et **Trois segments, inversé** : deux coupures, donc trois segments. **Première coupure de**, **à** et **Fin du premier segment à** règlent la première coupure, **Deuxième coupure de**, **à** et **Fin du deuxième segment à** la seconde (sa position le long de l'axe, en % de sa longueur, au-delà de la première ; elle ne compte que si ses valeurs et sa position suivent celles de la première). Avec une ou deux coupures, **Marques de coupure** choisit le dessin de chaque coupure : **Barres obliques** (deux petits traits obliques, par défaut), **Zigzag** ou **Espace seul** (l'axe est seulement interrompu).
- Passer à deux ou trois segments décoche « Étendue et pas des graduations automatiques » et fixe **Minimum** et **Maximum** à la plage que l'axe montre à ce moment : les coupures sont proposées dans cette plage et ne bougent plus quand les données changent. Une coupure qui sort de la plage de l'axe est ignorée. Les points d'un graphe XY qui tombent dans une coupure ne sont pas dessinés ; dans les graphes de colonnes et groupés, une valeur qui tombe dans une coupure (point, barre, moyenne, barre d'erreur) est placée au bord le plus proche de la coupure.

**Échelle** :

| Échelle | Usage |
|---|---|
| **Linéaire** | l'échelle ordinaire |
| **Log 10**, **Log 2**, **Ln** | échelle logarithmique en base 10, 2 ou e. Les valeurs nulles ou négatives ne peuvent pas être placées sur un axe logarithmique : elles ne sont pas dessinées. À utiliser pour les concentrations, les doses, les rapports, les charges virales, les données qui s'étendent sur plusieurs ordres de grandeur |
| **Probabilité (%)** | échelle des quantiles de la loi normale ; les valeurs sont des pourcentages (la plage automatique va de 1 à 99). Une proportion qui suit une courbe en S devient une droite : utile pour les courbes dose-réponse tracées en pourcentages |

**Étendue et pas des graduations automatiques** : coché (par défaut), Variance choisit la plage et l'intervalle des graduations. Décoché, **Minimum** et **Maximum** (section **Étendue**) deviennent modifiables, ainsi que l'intervalle des graduations principales.

**Toutes les graduations** : **Sens des graduations** (**Extérieur**, **Intérieur**, **Croisement**, **Aucun**), **Angle des libellés de graduation** (0°, 30°, 45°, 60°, 90°) pour incliner les nombres ou les noms de catégories trop longs, et **Longueur des graduations** (**Courtes**, **Normales**, **Longues**, **Très longues**).

**Graduations régulières** :

- **Pas des graduations principales** : l'écart entre les graduations principales, avec la case **auto** ; réglable seulement si la plage automatique est décochée ;
- **Décimales** : **Auto** ou de 0 à 6 décimales pour les nombres ;
- **Graduations secondaires** : **Aucun** ou de 1 à 9 graduations mineures entre deux principales ;
- **Milliers** : **Séparer les milliers (10 000)** ;
- **Préfixe** et **Suffixe** : un texte avant ou après chaque nombre (par exemple « % » ou « µM ») ;
- **Axe logarithmique** : **Libellés en puissances de 10** écrit les graduations d'un axe logarithmique sous forme de puissances (10², 10³…).

**Graduations et lignes de grille supplémentaires** : un tableau dont chaque ligne est une graduation ou une ligne de référence supplémentaire : **À X =** (la valeur), **Ligne** (trace une ligne à travers la zone de tracé) et **Texte** (le texte de la graduation, à défaut la valeur). Le bouton ✖ supprime une ligne, **+ Ajouter une graduation ou une ligne de grille** en ajoute une. C'est le moyen de marquer un seuil (par exemple une limite de détection ou la valeur 1 d'un rapport).

**Dates et heures** : quand les X de la table sont des dates ou des temps écoulés, l'onglet **Axe X** commence par une liste qui fixe le format : **Dates (2026-01-31) ou heures (h:mm)**, **Jour et mois (31 Jan)**, **Mois et année (Jan 2026)** ou **Nombres (jours depuis la première date, heures)**.

**Second axe Y** : l'onglet n'est utile que si un jeu de données est tracé sur l'axe de droite (**Tracer les données sur › Second axe Y** dans **Formater le graphe**, ou **Tracer sur le second axe Y** dans le menu contextuel du jeu de données). Sinon il affiche « Aucun jeu de données n’est tracé sur l’axe Y droit ». Quand il est utilisé, la case **Afficher l’axe Y droit** l'affiche ou le masque. Deux axes Y se justifient pour deux grandeurs d'unités différentes mesurées sur les mêmes sujets ; faites en sorte que les couleurs des courbes et celles des titres d'axes permettent de savoir quel axe lit quelle courbe.

### L'onglet Texte

**Titre du graphe** : **Afficher le titre du graphe** et le texte du titre, **Police…**, et **Distance au haut du graphe**.

**Titres des axes** : une ligne par axe (**Axe X**, **Axe Y**, **Second axe Y**) avec le texte du titre, un bouton **Police…** et **Décalage par rapport à la place automatique** (verticale pour l'axe X, horizontale pour les axes Y). On peut aussi déplacer un titre d'axe à la souris.

**Étiquettes des graduations** : un bouton **Police…** pour la numérotation de chaque axe (la taille et le style courants sont rappelés), et un pour la **Légende**.

**Police du graphe** : la police de base de tout le graphe (**Arial** sans-serif, **Times New Roman** / **Georgia** serif ou **Courier New** chasse fixe), sauf pour les textes qui ont leur propre police.

La fenêtre **Police** qui s'ouvre avec **Police…** propose : **Police** (**Arial**, **Times New Roman**, **Georgia** ou **Courier New**), **Style** (**Normal**, **Gras**, **Italique**, **Gras italique**), **Taille** (de 4 à 96 points, saisie ou liste), **Effets › Couleur** (**Auto** : la couleur des axes et des textes du graphe) et un aperçu « AaBbYyZz ». Elle s'applique par **OK** ; elle ne change le graphe qu'à la prochaine application de la fenêtre **Formater les axes**.

> **Conseil** : dans les titres d'axes, mettez toujours l'unité entre parenthèses (« Concentration (µM) »). La notation `\mu` et les exposants, décrits dans « Le texte enrichi », fonctionnent dans les titres.

## Les légendes

La légende liste les jeux de données du graphe, chacun avec son symbole, sa ligne ou sa couleur, et le titre du jeu de données (son entrée de légende).

- **L'afficher ou la masquer** : **Formater le graphe › Paramètres du graphe › Légende › Afficher la légende** (ou la case **Afficher la légende** de l'onglet **Apparence**), **Masquer la légende** dans son menu contextuel, ou la touche Suppr quand elle est sélectionnée.
- **La placer** : **Formater le graphe › Paramètres du graphe › Légende › Position** : **Droite** (à droite de la zone de tracé), **Intérieur, en haut à droite**, **Intérieur, en haut à gauche** (dans la zone de tracé) ou **En dessous** (sous le graphe). Vous pouvez ensuite la déplacer à la souris ou aux flèches ; **Rétablir la position de la légende** la ramène à la position choisie.
- **Son cadre et son ordre** : **Bordure** ajoute un cadre ; **Inverser l’ordre** (ou **Inverser la légende**) inverse la liste.
- **Le texte d'une entrée** : **Formater le graphe › Apparence**, champ **Texte de la légende** du jeu de données (vide : le titre du jeu de données de la table). **Afficher ce jeu dans la légende** masque l'entrée sans masquer le jeu ; **Masquer cette entrée de la légende** (menu contextuel d'une entrée) fait la même chose.
- **Sa police** : **Formater les axes › Texte › Étiquettes des graduations › Légende › Police…**.

Les graphes à bulles ont des légendes supplémentaires (dégradé de couleur d'une variable continue, tailles de bulle), que l'on peut montrer, masquer ou inverser une par une dans **Formater le graphe › Paramètres du graphe › Légende**.

> **Conseil** : au lieu de la légende, étiquetez directement les courbes avec un texte placé près de chacune, quand elles sont peu nombreuses : le lecteur n'a plus à comparer des couleurs. Pour une figure en noir et blanc, distinguez les jeux par la forme des symboles, le motif des barres et le style de ligne plutôt que par la couleur seule.

## Les palettes de couleurs

Un graphe prend les couleurs de ses jeux de données dans une **palette** (palette) : la première couleur au premier jeu, et ainsi de suite, en recommençant quand il y a plus de jeux que de couleurs.

**Choisir une palette** : **Format › Palette** (liste de toutes les palettes, avec **Palette suivante** et **Palette précédente** pour les parcourir), le bouton de palette du groupe **Format** du ruban, ou **Formater le graphe › Paramètres du graphe › Palette**. Les palettes intégrées sont : **Standard** (celle par défaut), **Niveaux de gris** (« Grayscale » dans les listes déroulantes), **Classic Light**, **Classic Dark**, **Okabe-Ito**, **Tol Bright**, **Tol Muted**, **Accessible Vivid**, **Blossom**, **Ocean**, **Pastel Night**, **Mineral**, **Retro 1** à **Retro 6**, ainsi que **Viridis**, **Magma**, **Inferno** et **Plasma** (avec des variantes « (translucent) » pour certaines). Un sous-menu **Mes palettes** regroupe les palettes que vous avez enregistrées.

> **Attention** : choisir une palette remet en automatique la couleur de tous les jeux de données : les couleurs que vous aviez fixées à la main sont perdues. Choisissez la palette d'abord, personnalisez ensuite.

**Définir sa palette** : **Format › Modifier les palettes…**, ou la commande du même nom dans le menu de la palette du ruban.

1. La fenêtre **Modifier les palettes** part de la palette du graphe. Saisissez son nom dans **Nom** (celui d'une palette intégrée, suivi de « (personnalisée) », par défaut).
2. Cliquez sur chacune des dix pastilles de **Couleurs des jeux 1 à 10** pour choisir la couleur du jeu de données correspondant. Un aperçu les montre.
3. **Appliquer au graphe actif** enregistre la palette dans le projet et l'applique au graphe ; **Enregistrer dans le projet** l'enregistre sans l'appliquer ; **Annuler** abandonne.

Appliquer une palette (menu **Format › Palette**, **Formater le graphe**, l'Inspecteur ou la commande de script ApplyColorScheme) donne au graphe ses couleurs de jeux de données, mais aussi son fond (**Arrière-plan**) et la couleur des axes et des textes (**Axes et texte**). Pour les modifier ensuite sans changer de palette : **Formater les axes › Cadre et croisement**, **Format › Couleur de fond…** et **Couleur de la zone de tracé…**. Les nouveaux graphes reçoivent la palette des préférences de la même façon.

> **Conseil** : pour que votre figure se lise par tous les lecteurs, y compris ceux qui ne voient pas bien certaines couleurs, choisissez l'une des palettes conçues pour les daltoniens (**Okabe-Ito**, **Tol Bright**, **Tol Muted**, **Accessible Vivid**). Évitez de distinguer des jeux de données par le seul contraste rouge-vert.

## Harmoniser plusieurs graphes sur un modèle

Pour une planche de figures, les graphes doivent avoir les mêmes axes, la même taille, les mêmes polices et les mêmes couleurs. **Harmoniser sur un graphe modèle…** copie la présentation d'un graphe modèle vers d'autres graphes du projet.

1. Activez le graphe modèle : c'est lui qui servira d'exemple.
2. Choisissez **Format › Harmoniser sur un graphe modèle…** ou le bouton **Harmoniser plusieurs graphes sur un exemple** du ruban.
3. La fenêtre **Harmoniser sur un graphe modèle** affiche « Graphe exemple » et le nom du modèle. Dans **Appliquer à**, cochez les graphes à harmoniser (tous les autres sont cochés au départ).
4. Dans **Propriétés**, cochez ce qui doit être copié :
   - **Axes (étendue, graduations, échelle, cadre)** : les trois axes entiers, avec plages, échelles, graduations, polices, quadrillage ou non ; le cadre et l'épaisseur des axes. Les titres des axes de chaque graphe sont conservés ;
   - **Taille de la zone de tracé** : la largeur et la hauteur ;
   - **Polices** : la police de base du graphe, la taille du titre et celle de la légende ;
   - **Symboles, barres, couleurs et barres d’erreur** : le format de chaque jeu de données (symboles, lignes, barres, barres d'erreur, axe), la palette, le choix valeur centrale et barres d'erreur, et les couleurs de fond du graphe et de la zone de tracé. Les jeux de données sont appariés par leur rang (le premier jeu du modèle au premier jeu de chaque cible, etc.).
5. Cliquez sur **Appliquer**. La barre d'état annonce « N graphe(s) mis à jour » ; tout s'annule d'un coup par Ctrl+Z (« Harmoniser les graphes sur un modèle »).

La commande ne touche ni au type des graphes, ni aux jeux de données tracés, ni aux titres, ni à la légende, ni aux objets dessinés.

> **Attention** : copier les axes copie aussi leur plage quand elle est fixée à la main : si les données des graphes ne couvrent pas le même domaine, les points peuvent sortir du cadre. Pour comparer des graphes, c'est justement ce que l'on veut (même échelle) ; sinon laissez la plage en automatique dans le modèle.

## Tables incorporées, constantes liées et images

Un graphe peut porter, en plus du tracé, des éléments qui restent liés au projet : une table, des valeurs d'analyse, une image. Ils se placent par le menu **Objets** (ou le menu contextuel du fond de la feuille, ou le groupe **Annoter** du ruban), comme des objets que l'on déplace et supprime avec la souris.

### Table incorporée

Une table incorporée affiche, sur le graphe, le contenu d'une table de données ou d'une page de résultats. Elle se met à jour quand la source change : la modifier sur la table suffit.

1. Activez le graphe, puis **Objets › Table incorporée…**.
2. Dans la fenêtre **Table incorporée**, choisissez la **Feuille** (une table de données ou une feuille de résultats, avec sa section entre parenthèses).
3. Pour une feuille de résultats, choisissez la **Partie** : l'un de ses onglets de résultats, ou **Tableau de résultats** (sa table de sortie).
4. Réglez **Taille de police** (de 5 à 24 points), **Lignes affichées** (nombre maximal de lignes, jusqu'à 500), **Quadrillage** et **En-tête en gras**, puis cliquez sur **OK**.

La table apparaît en haut à gauche de la zone de tracé. Déplacez-la à la souris ; double-cliquez dessus pour changer sa position, sa taille de police, le nombre de lignes, le quadrillage et l'en-tête gras (fenêtre **Formater l’objet**). Pour montrer une autre source, supprimez-la et recréez-en une. Les tables incorporées servent par exemple à joindre au graphe les statistiques descriptives d'une analyse.

### Constantes liées

Pour écrire dans un graphe une valeur qui doit rester à jour (le P d'un test, une CE50 ajustée, le nombre de sujets, un nom d'expérience), on insère une **constante liée** au lieu de recopier le nombre.

1. **Objets › Valeur de notes ou résultats…** ouvre la fenêtre **Insérer une valeur de notes ou résultats**. Elle rappelle que le texte reste lié : il est mis à jour chaque fois que la constante ou les résultats changent.
2. À gauche, **Constantes** liste les constantes des feuilles de notes du projet, sous la forme « nom = valeur ». À droite, **Résultats d’analyse** liste, après le choix d'une feuille de résultats et d'un onglet, chaque cellule de résultat (« libellé (colonne) = valeur »).
3. Cliquez sur la valeur voulue, puis sur **OK**.

Un texte est ajouté à la zone de tracé, du type « Nom: {info:Nom} » ou « Libellé: {result:Feuille|Onglet|Libellé|Colonne} » (l'onglet et la colonne y sont repérés par leur numéro, à partir de 0) : modifiez-le comme n'importe quel texte (double-clic) pour retirer le libellé, ajouter l'unité, mettre la valeur dans une phrase. Seule la partie entre accolades est remplacée par la valeur : conservez-la telle quelle. Si la source est supprimée ou introuvable, le texte entre accolades reste affiché tel quel.

### Images

**Objets › Image…** (ou le bouton du groupe **Annoter** du ruban) place une image sur le graphe : un fichier PNG, JPEG, GIF, BMP, TIFF, TGA, ICO ou PCX. L'image est incorporée au projet (elle ne dépend plus du fichier d'origine) ; elle apparaît en haut à gauche, à une largeur d'au plus environ 300 points. Déplacez-la à la souris, redimensionnez-la par les poignées d'angle (les proportions sont conservées). La fenêtre **Formater l’objet** (double-clic) propose :

- la position et la taille ; **Proportions d’origine** rétablit le rapport largeur/hauteur de l'image rognée ;
- **Rotation** : tourne de 90° vers la gauche (⟲) ou vers la droite (⟳) ;
- **Rognage (% de chaque côté)** : rogne jusqu'à 45 % de chaque côté (**gauche**, **haut**, **droite**, **bas**) ;
- **Bordure** : un cadre autour de l'image.

> **Conseil** : une photographie, un schéma de protocole ou un logo se placent en quelques secondes. Pour une figure de publication, préférez cependant assembler les images dans une mise en page (chapitre « Layouts, résultats et feuilles de notes »).

## À quoi sert chaque type de graphe

Le tableau suivant relie une question à un type de graphe.

| Vous voulez… | Type recommandé |
|---|---|
| comparer des groupes en montrant chaque observation | **Nuage de points** (Un facteur), **Points groupés** (Deux facteurs) |
| montrer ensemble réplicats biologiques et techniques | **SuperPlot** (tables Imbriqué) |
| associer densité, boîte de quartiles et valeurs brutes | **Graphe raincloud** (Un facteur / Imbriqué) |
| comparer des groupes sans surcharger l'image, avec beaucoup d'observations | **Boîte à moustaches**, **Diagramme en violon**, **Boîte et violon** |
| montrer une valeur centrale et sa précision | **Moyenne avec erreur, reliée**, **Nuage de points** avec moyenne et SD ou IC |
| montrer l'effet d'un traitement chez les mêmes sujets | **Avant-après** (ou **Mesures répétées, chaque réplicat relié**) |
| montrer la taille d'une différence entre deux groupes | **Graphe d’estimation** |
| suivre une grandeur dans le temps ou selon une dose | **Points reliés par une ligne**, **Points seuls** (avec une courbe ajustée) |
| tracer une courbe dose-réponse ou d'étalonnage | **Points seuls** + courbe ajustée, avec X en échelle logarithmique |
| comparer deux facteurs (traitement × sexe, dose × temps) | **Barres groupées**, **Points reliés par des lignes**, **Points groupés** |
| montrer la composition de chaque groupe | **Barres empilées** |
| représenter une matrice de valeurs (expression de gènes, corrélations) | **Carte de chaleur**, **Carte de chaleur des variables** |
| présenter des estimateurs et leurs intervalles (rapports de cotes, de risque, de hasard, effets d'une méta-analyse) | **Forest plot** |
| présenter la survie de groupes | **Courbe de survie (escalier)** avec **Tableau des sujets à risque** |
| décrire la répartition d'un total | **Diagramme circulaire**, **Anneau**, **Matrice de points (10×10)**, ou mieux des barres |
| explorer des variables multiples | **Graphe à bulles**, **Dendrogramme** |

## Bonnes pratiques scientifiques

- **Montrez les données.** Un histogramme à barres avec des barres d'erreur cache le nombre d'observations, leur dispersion et les éventuelles valeurs atypiques : plusieurs distributions très différentes donnent la même barre. Quand les groupes sont petits (une vingtaine de valeurs ou moins), tracez tous les points (**Nuage de points**) ; au-delà, passez à la boîte ou au violon, avec ou sans les points (**Points individuels**).
- **Dites ce que représentent les barres.** SD ou SEM, IC à 95 % ou étendue : écrivez-le dans la légende de la figure, avec le nombre d'observations par groupe. La SD décrit les données, la SEM et l'IC décrivent l'incertitude d'une moyenne. Associez moyenne et SD (ou IC), médiane et intervalle interquartile.
- **Utilisez un axe logarithmique pour les concentrations, les doses et les rapports.** Les données qui varient de façon multiplicative (concentrations, titres, charges virales, rapports de cotes) s'étalent mieux et les erreurs deviennent comparables sur une échelle log. Pour les doses, l'échelle logarithmique de l'axe X est la règle (les valeurs nulles ne peuvent pas y être tracées : donnez au témoin un point séparé, un axe coupé ou une étiquette à part).
- **Faites commencer les barres à zéro.** La hauteur d'une barre représente une quantité : un axe dont l'origine n'est pas zéro exagère les différences. Les points, eux, n'ont pas besoin de zéro.
- **Signalez les axes coupés** et évitez de les utiliser pour dramatiser un écart.
- **Regardez les mêmes sujets ensemble.** Pour des données appariées ou des mesures répétées, reliez les valeurs d'un même sujet (**Avant-après**) plutôt que de comparer deux moyennes.
- **Pour la survie, indiquez le nombre à risque** et les censures : c'est le complément nécessaire d'une courbe de Kaplan-Meier.
- **Ne laissez pas un graphe tenir lieu d'analyse.** Des barres d'erreur qui se recouvrent ou non ne remplacent pas un test ; des étoiles de significativité ne disent rien de la taille de l'effet ni de son importance. Donnez la valeur de P exacte quand c'est possible et un intervalle de confiance de la différence (le **Graphe d’estimation** le montre).
- **Pensez à tous vos lecteurs.** Choisissez une palette adaptée aux daltoniens (**Okabe-Ito**, **Tol Bright**…), doublez la couleur par la forme des symboles ou le motif des barres, vérifiez que la figure reste lisible en noir et blanc.
- **Harmonisez les figures** d'un même article (mêmes axes, mêmes polices, mêmes couleurs par groupe) avec **Harmoniser sur un graphe modèle…**, et utilisez **Format revue** ou réglez manuellement dimensions et typographie pour qu'elles correspondent à la revue visée à la taille d'impression (par exemple 5–7 pt pour *Nature*, 6–8 pt pour *Science*, *Cell* et *PNAS*, 8–12 pt pour *PLOS*).
- **Évitez les camemberts** pour comparer des parts : l'œil lit mal les angles ; un graphe à barres est plus précis.
- **Deux axes Y** à utiliser avec prudence : ils permettent de superposer n'importe quelles courbes, et la corrélation apparente dépend de l'échelle choisie.

## Erreurs fréquentes

- **Le changement de type a effacé mes symboles ou mes lignes.** Le changement de type remet l'affichage des symboles et des lignes à l'état du nouveau type : refaites-le dans **Formater le graphe › Apparence**.
- **Les couleurs que j'avais choisies ont disparu.** Choisir une palette (ou une autre palette dans **Paramètres du graphe**) remet toutes les couleurs en automatique.
- **Mes barres d'erreur ne correspondent pas à ma légende.** Vérifiez le choix **Tracer** : ET, ESM, IC, étendue ou écart interquartile. Avec une table de résumés, la barre est celle que vous avez saisie.
- **Une courbe ou un point manque sur un axe logarithmique.** Les valeurs nulles ou négatives ne se placent pas sur un axe logarithmique.
- **Je ne peux pas régler l'intervalle des graduations.** Décochez d'abord **Étendue et pas des graduations automatiques** dans l'onglet de l'axe de **Formater les axes**.
- **Le graphe horizontal n'obéit pas à l'onglet X.** Les valeurs se règlent dans **Axe Y** même quand les barres sont horizontales.
- **La commande Barres de significativité ne fait rien.** Il faut d'abord une analyse avec comparaisons multiples sur les mêmes données.
- **Mon texte avec `^` ou `_` s'affiche bizarrement.** Les exposants et indices doivent s'écrire avec des accolades : `x^{2}`, `CO_{2}`.
- **L'objet ne bouge pas.** Il est peut-être verrouillé (**Verrouiller / déverrouiller**) ou fait partie d'un groupe verrouillé.
- **Annuler un changement du graphe.** Ctrl+Z défait la dernière opération (format, type, objet déplacé…) ; chaque **Appliquer** est une opération.

## Pour aller plus loin

- Chapitre « Les tables de données » : les types de tables et les formats de saisie, les réplicats et les résumés, **Style des points** pour mettre en valeur des points.
- Chapitre « Layouts, résultats et feuilles de notes » : assembler plusieurs graphes dans une mise en page, aligner les graphes, les feuilles de notes et leurs constantes.
- Chapitre « Importer, exporter, imprimer » : exporter un graphe en PDF, SVG, PNG ou EMF, régler la résolution, copier dans Word ou PowerPoint.
- Chapitres du tutoriel de statistiques : « Principes de statistique » (SD, SEM, intervalle de confiance), « Comparer des groupes » (comparaisons multiples et lettres), « Ajustement de courbes » (courbes ajustées sur un graphe), « Analyse de survie » (courbes de Kaplan-Meier, effectifs à risque), « Comparaison de méthodes et courbes ROC », « Analyses multivariées » (cartes de chaleur, dendrogrammes, graphes à bulles).
